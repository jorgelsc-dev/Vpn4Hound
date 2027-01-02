//! Session state machine: authenticating -> connected -> reconnecting -> degraded -> stopped.
//!
//! Rekeys happen while connected and never change the state. Routes stay in place in every state,
//! so traffic is never released to the plain Internet while the tunnel is down.

use std::collections::HashSet;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use vpn4hound_common::contracts::{self, Inbox};
use vpn4hound_common::crypto::{self, Initiator, Session};
use wsbuilder::{obj, Json};

use crate::attribution::Worker;
use crate::config::Profile;
use crate::telemetry::{debug, log, say};

const REKEY: f64 = 120.0;
const KEEPALIVE: f64 = 25.0;
const HEALTH: f64 = 60.0;
const CONTROL_TIMEOUT: f64 = 5.0;
/// Without any answer to the data sent: when to try a new handshake, how often, and when the session is lost.
const ANSWER: f64 = 10.0;
const ANSWER_RETRY: f64 = 5.0;
const ANSWER_LOST: f64 = 25.0;
/// Between looks at the network path.
const FOLLOW: f64 = 1.0;
/// Between attempts of a device that the server refused.
const REFUSED_RETRY: f64 = 60.0;
/// Failed attempts after which the server may be somewhere else.
const LOST_SERVER: usize = 3;
/// Seconds between handshake attempts while there is no session.
const BACKOFF: [f64; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
const MAX_REPORTED_FLOWS: usize = 4096;

/// The outside world as the state machine sees it.
pub trait Link {
    /// Seconds of a monotonic clock.
    fn now(&self) -> f64;
    fn send(&mut self, datagram: &[u8]) -> io::Result<()>;
    fn write_tun(&mut self, packet: &[u8]) -> io::Result<()>;
    /// Time for a handshake, higher than any earlier one.
    fn stamp(&mut self) -> u64;
    /// Adapts to a new address of this computer and, if the server is `lost`, to a new one of the server.
    /// True if the path changed.
    fn follow(&mut self, lost: bool) -> bool;
    /// Path MTU to the server, when the kernel knows it.
    fn path_mtu(&self) -> Option<i64>;
    /// Rare and important: a state change.
    fn on_state(&mut self, status: &str, details: Json);
    fn on_health(&mut self, health: Json);
}

macro_rules! metrics {
    ($($name:ident),*) => {
        /// Plain integer counters: the only telemetry work done per packet.
        #[derive(Default, Debug)]
        pub struct Metrics { $(pub $name: u64),* }
        impl Metrics {
            fn json(&self) -> Json {
                let mut out = Json::object();
                $(out.set(stringify!($name), self.$name);)*
                out
            }
        }
    };
}
metrics!(handshakes, rekeys, reconnects, tx_packets, tx_bytes, rx_packets, rx_bytes, drop_tun_full, drop_too_big,
         drop_decrypt, drop_control, control_fallbacks, send_errors, path_changes);

pub struct Client<L: Link> {
    pub link: L,
    pub metrics: Metrics,
    profile: Profile,
    protocol: u8,
    dead: f64,
    session: Option<Session>,
    pending: Option<Initiator>,
    online: Arc<AtomicBool>,
    control_seq: i64,
    control_deadline: Option<f64>,
    control_inbox: Inbox,
    attribution: Worker,
    reported_flows: HashSet<String>,
    last_rx: Option<f64>,
    last_tx: f64,
    /// First data sent since anything last came from the server.
    unanswered: Option<f64>,
    last_follow: f64,
    /// Why the server does not want this device.
    refusal: Option<String>,
    last_handshake: Option<f64>,
    next_handshake: f64,
    last_health: f64,
    last_mtu_warning: f64,
    handshake_size_warned: bool,
    state: &'static str,
    reason: String,
    attempt: usize,
}

fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// Uniform in 0.9..1.1, so clients of a restarted server do not retry in step.
fn jitter() -> f64 {
    0.9 + 0.2 * f64::from(u32::from_ne_bytes(crypto::random())) / f64::from(u32::MAX)
}

impl<L: Link> Client<L> {
    /// `dead`: seconds without data from the server before the session is considered lost.
    pub fn new(profile: Profile, protocol: u8, dead: f64, link: L) -> Client<L> {
        Client {
            link,
            metrics: Metrics::default(),
            profile,
            protocol,
            dead,
            session: None,
            pending: None,
            online: Arc::default(),
            control_seq: 0,
            control_deadline: None,
            control_inbox: Inbox::default(),
            attribution: Worker::default(),
            reported_flows: HashSet::new(),
            last_rx: None,
            last_tx: f64::NEG_INFINITY,
            unanswered: None,
            last_follow: f64::NEG_INFINITY,
            refusal: None,
            last_handshake: None,
            next_handshake: f64::NEG_INFINITY,
            last_health: f64::NEG_INFINITY,
            last_mtu_warning: f64::NEG_INFINITY,
            handshake_size_warned: false,
            state: "disconnected",
            reason: String::new(),
            attempt: 0,
        }
    }

    /// Shared flag: true while there is a session.
    pub fn online(&self) -> Arc<AtomicBool> {
        self.online.clone()
    }

    fn set_session(&mut self, session: Option<Session>) {
        self.online.store(session.is_some(), Ordering::Relaxed);
        self.session = session;
    }

    fn details(&self) -> Json {
        let retry = match self.session {
            Some(_) => Json::Null,
            None => Json::from(tenths((self.next_handshake - self.link.now()).max(0.0))),
        };
        obj! { "attempt" => self.attempt, "reason" => self.reason.as_str(), "nextRetry" => retry }
    }

    /// Idempotent: repeated events emit nothing.
    fn set_state(&mut self, state: &'static str, reason: &str) {
        if self.state != state || self.reason != reason {
            match state {
                "reconnecting" => say(format_args!("Connection lost: {reason}. Reconnecting…")),
                "degraded" if self.state != state && self.refusal.is_none() => say(format_args!("The VPN is not connected: {reason}.")),
                _ => {}
            }
            self.state = state;
            self.reason = reason.to_string();
            let details = self.details();
            self.link.on_state(state, details);
        }
    }

    pub fn authenticating(&mut self) {
        self.set_state("authenticating", "");
    }

    pub fn stopped(&mut self) {
        self.set_state("stopped", "");
    }

    fn start_handshake(&mut self) {
        let now = self.link.now();
        // A newer attempt voids responses to older ones.
        let mut attempt = Initiator::new(self.profile.private_key, self.profile.server_public_key);
        self.last_handshake = Some(now);
        if self.session.is_some() {
            self.metrics.rekeys += 1;
            self.next_handshake = now + REKEY;
        } else {
            self.metrics.handshakes += 1;
            self.attempt += 1;
            let delay = if self.refusal.is_some() { REFUSED_RETRY } else { BACKOFF[self.attempt.min(BACKOFF.len()) - 1] };
            self.next_handshake = now + delay * jitter();
            if self.attempt > BACKOFF.len() && self.refusal.is_none() {
                self.set_state("degraded", "no handshake response after 5 attempts; retrying every 16 s");
            }
        }
        let message = attempt.create_at(self.link.stamp());
        self.pending = Some(attempt);
        let message = match message {
            Ok(message) => message,
            Err(error) => return self.set_state(self.state, error.0), // the server key is a low-order point
        };
        if let Err(error) = self.transmit(&message) {
            // Network gone (Wi-Fi change, suspend): count it and keep the routes.
            debug(format_args!("handshake send failed: {error}"));
            if error.raw_os_error() == Some(libc::EMSGSIZE) && !self.handshake_size_warned {
                self.handshake_size_warned = true;
                say(format_args!(
                    "The {}-byte post-quantum handshake does not fit the network path to the server \
                     (it needs a path MTU of at least {} bytes over IPv4, {} over IPv6).",
                    crypto::INIT_LEN, crypto::INIT_LEN + 28, crypto::INIT_LEN + 48
                ));
            }
            if self.session.is_none() && self.state != "degraded" {
                self.set_state(self.state, &error.to_string());
            }
        }
    }

    /// Sends a datagram, again if the network changed under it.
    fn transmit(&mut self, datagram: &[u8]) -> io::Result<()> {
        let error = match self.link.send(datagram) {
            Err(error) if error.raw_os_error() != Some(libc::EMSGSIZE) => error,
            other => return other,
        };
        // A closed port was reported for an earlier datagram, and this one did not leave.
        let is_worth_it = error.kind() == io::ErrorKind::ConnectionRefused || self.follow();
        self.closed_port(&error);
        if is_worth_it { self.link.send(datagram) } else { Err(error) }
    }

    /// The computer of the server answered that nothing listens there: it may be restarting.
    pub fn closed_port(&mut self, error: &io::Error) {
        if error.kind() == io::ErrorKind::ConnectionRefused && self.session.is_some() {
            let since = self.link.now() - ANSWER + 1.0;
            self.unanswered = Some(self.unanswered.map_or(since, |earlier| earlier.min(since)));
        }
    }

    /// Looks for changes in the path to the server. The session survives them: the server answers to the
    /// address of the last authentic datagram.
    fn follow(&mut self) -> bool {
        self.last_follow = self.link.now();
        let is_lost = self.session.is_none() && self.attempt >= LOST_SERVER && self.refusal.is_none();
        if !self.link.follow(is_lost) {
            return false;
        }
        self.metrics.path_changes += 1;
        if self.session.is_some() {
            self.last_tx = f64::NEG_INFINITY; // a keepalive tells the server at once
        } else {
            self.attempt = 0;
            self.next_handshake = self.last_follow;
        }
        true
    }

    /// Something authentic arrived.
    fn heard(&mut self) {
        self.last_rx = Some(self.link.now());
        self.unanswered = None;
    }

    fn refused(&mut self, reason: &str) {
        let reason = match reason {
            "credential_revoked" => "it was revoked".to_string(),
            "credential_expired" => "its credential expired".to_string(),
            "device_removed" => "it was removed from the server".to_string(),
            other => other.chars().filter(|c| !c.is_control()).take(200).collect(),
        };
        let reason = format!("the server refused this device: {reason}");
        say(format_args!("Disconnected: {reason}."));
        self.set_session(None);
        self.unanswered = None;
        self.attempt = BACKOFF.len();
        self.next_handshake = self.link.now() + REFUSED_RETRY;
        self.refusal = Some(reason.clone());
        self.set_state("degraded", &reason);
    }

    fn send_control(&mut self, kind: &str, body: &Json) {
        let Some(session) = self.session.as_mut().filter(|_| self.protocol >= 2) else { return };
        let frame = contracts::encode(kind, body, self.control_seq)
            .and_then(|payload| session.encrypt_kind(&payload, crypto::MSG_CTRL).map_err(|e| e.0));
        match frame {
            Ok(frame) => {
                self.control_seq += 1;
                if let Err(error) = self.link.send(&frame) {
                    debug(format_args!("{kind} send failed: {error}"));
                }
            }
            Err(error) => debug(format_args!("{kind} not sent: {error}")),
        }
    }

    fn on_response(&mut self, data: &[u8]) {
        let Some(pending) = &self.pending else { return };
        let session = match pending.consume(data) {
            Ok(session) => session,
            Err(error) => return debug(format_args!("handshake rejected: {error}")),
        };
        self.pending = None;
        self.set_session(Some(session));
        self.heard();
        self.refusal = None;
        let now = self.link.now();
        self.next_handshake = now + REKEY;
        self.control_seq = 0;
        self.control_inbox = Inbox::default();
        self.control_deadline = None;
        if self.state != "connected" {
            say(match &self.profile.panel {
                Some(panel) => format!("VPN connected. Panel of the server: https://{}/", panel.name),
                None => "VPN connected".into(),
            });
        }
        self.attempt = 0;
        self.set_state("connected", "");
        if self.protocol >= 2 {
            let hello = obj! {
                "device_id" => self.profile.device_id.as_str(),
                "credential_version" => self.profile.credential_version,
                "versions" => Json::Array(vec![1.into(), 2.into()]),
                "capabilities" => Json::Array(vec!["control.v1".into(), "health".into()]),
            };
            self.send_control("ClientHello", &hello);
            self.control_deadline = Some(now + CONTROL_TIMEOUT);
        }
    }

    pub fn on_udp(&mut self, data: &[u8]) {
        match data.first() {
            Some(&crypto::MSG_RESP) => self.on_response(data),
            Some(&crypto::MSG_CTRL) => {
                let Some(session) = &mut self.session else { return };
                let envelope = session.decrypt_frame(data).ok().and_then(|(_, payload)| contracts::decode(&payload).ok());
                match envelope.filter(|envelope| self.control_inbox.accept(envelope)) {
                    Some(envelope) => {
                        self.heard();
                        if envelope.kind == "ServerHello" && envelope.body.get("version") == Some(&Json::Int(2)) {
                            self.control_deadline = None;
                        } else if envelope.kind == "Error" {
                            let reason = envelope.body.get("reason").and_then(Json::as_str).unwrap_or("no reason given");
                            self.refused(reason);
                        }
                    }
                    None => self.metrics.drop_control += 1,
                }
            }
            Some(&crypto::MSG_DATA) => {
                let Some(session) = &mut self.session else { return };
                let Ok(packet) = session.decrypt(data) else {
                    self.metrics.drop_decrypt += 1;
                    return;
                };
                self.heard();
                if packet.is_empty() {
                    return; // keepalive
                }
                match self.link.write_tun(&packet) {
                    Ok(()) => {
                        self.metrics.rx_packets += 1;
                        self.metrics.rx_bytes += packet.len() as u64;
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => self.metrics.drop_tun_full += 1,
                    Err(error) => debug(format_args!("TUN write failed: {error}")),
                }
            }
            _ => {}
        }
    }

    /// A packet from local applications. Errors other than an oversized packet are returned.
    pub fn on_tun(&mut self, packet: &[u8]) -> io::Result<()> {
        let Some(session) = &mut self.session else { return Ok(()) };
        let frame = session.encrypt(packet).map_err(io::Error::other)?;
        if let Err(error) = self.transmit(&frame) {
            if error.raw_os_error() != Some(libc::EMSGSIZE) {
                self.metrics.send_errors += 1;
                return Err(error);
            }
            self.metrics.drop_too_big += 1;
            self.warn_too_big(packet.len());
            return Ok(());
        }
        self.attribution.submit(packet);
        self.metrics.tx_packets += 1;
        self.metrics.tx_bytes += packet.len() as u64;
        self.last_tx = self.link.now();
        self.unanswered.get_or_insert(self.last_tx);
        Ok(())
    }

    fn warn_too_big(&mut self, size: usize) {
        let now = self.link.now();
        if now - self.last_mtu_warning < 60.0 {
            return; // one packet per segment would flood the log
        }
        self.last_mtu_warning = now;
        let hint = self.link.path_mtu().map_or(String::new(), |mtu| {
            format!(" (the path to the server allows a tunnel MTU of about {})", mtu - crypto::DATA_OVERHEAD as i64)
        });
        say(format_args!(
            "Dropped a {size}-byte packet: it does not fit the network path to the server{hint}. Lower \"mtu\" in the peer profile."
        ));
    }

    fn drain_attribution(&mut self) {
        if self.protocol < 2 || self.session.is_none() {
            return;
        }
        for _ in 0..16 {
            let Ok(found) = self.attribution.results.try_recv() else { return };
            if self.reported_flows.contains(&found.flow_id) {
                continue;
            }
            if self.reported_flows.len() >= MAX_REPORTED_FLOWS {
                self.reported_flows.clear();
            }
            self.reported_flows.insert(found.flow_id);
            self.send_control("FlowStats", &found.metadata);
        }
    }

    fn health(&self) -> Json {
        let now = self.link.now();
        let age = |since: Option<f64>| since.map_or(Json::Null, |since| Json::from(tenths(now - since)));
        let mut health = obj! { "status" => self.state };
        if let Json::Object(details) = self.details() {
            for (name, value) in details {
                health.set(&name, value);
            }
        }
        let mut metrics = self.metrics.json();
        metrics.set("drop_attribution", self.attribution.dropped.load(Ordering::Relaxed));
        health.set("lastRxAge", age(self.last_rx)).set("sinceHandshake", age(self.last_handshake)).set("metrics", metrics);
        health
    }

    /// Timers; call it at least twice per second.
    pub fn tick(&mut self) {
        let now = self.link.now();
        if now - self.last_follow >= FOLLOW && self.follow() {
            log("The network path changed; the VPN follows it");
        }
        let waiting = self.unanswered.map_or(0.0, |since| now - since);
        let is_silent = self.last_rx.is_some_and(|last| now - last > self.dead);
        if self.session.is_some() && (waiting > ANSWER_LOST || is_silent) {
            self.set_session(None);
            self.unanswered = None;
            self.attempt = 0;
            self.next_handshake = now;
            self.metrics.reconnects += 1;
            let reason = if is_silent { format!("no data from the server for {} s", self.dead) } else { "the server does not answer".into() };
            self.set_state("reconnecting", &reason);
        } else if waiting >= ANSWER && self.last_handshake.is_none_or(|last| now - last >= ANSWER_RETRY) {
            self.next_handshake = now; // it may have restarted and forgotten the session
        }
        if now - self.last_tx > KEEPALIVE {
            if let Some(Ok(frame)) = self.session.as_mut().map(|session| session.encrypt(b"")) {
                let _ = self.transmit(&frame); // link loss is detected by `dead`
                self.last_tx = now;
            }
        }
        if self.control_deadline.is_some_and(|deadline| now >= deadline) {
            self.protocol = 1;
            self.control_deadline = None;
            self.metrics.control_fallbacks += 1;
        }
        self.drain_attribution();
        if now >= self.next_handshake {
            self.start_handshake();
        }
        if now - self.last_health >= HEALTH {
            self.last_health = now;
            let health = self.health();
            self.link.on_health(health);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use crate::telemetry::tests::captured;
    use std::collections::HashMap;

    struct Fake {
        now: f64,
        sent: Vec<Vec<u8>>,
        tun: Vec<Vec<u8>>,
        send_error: Option<i32>,
        tun_full: bool,
        states: Vec<(String, Json)>,
        health: Vec<Json>,
        /// Whether the next look finds another path, and whether the server was lost in the last one.
        moved: bool,
        lost: bool,
        stamp: u64,
    }

    impl Link for Fake {
        fn now(&self) -> f64 {
            self.now
        }
        fn send(&mut self, datagram: &[u8]) -> io::Result<()> {
            self.sent.push(datagram.to_vec());
            self.send_error.map_or(Ok(()), |code| Err(io::Error::from_raw_os_error(code)))
        }
        fn write_tun(&mut self, packet: &[u8]) -> io::Result<()> {
            if self.tun_full {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            self.tun.push(packet.to_vec());
            Ok(())
        }
        fn stamp(&mut self) -> u64 {
            self.stamp += 1;
            self.stamp
        }
        fn follow(&mut self, lost: bool) -> bool {
            self.lost = lost;
            std::mem::take(&mut self.moved)
        }
        fn path_mtu(&self) -> Option<i64> {
            Some(1400)
        }
        fn on_state(&mut self, status: &str, details: Json) {
            self.states.push((status.to_string(), details));
        }
        fn on_health(&mut self, health: Json) {
            self.health.push(health);
        }
    }

    struct Lab {
        client: Client<Fake>,
        server: crypto::Key,
        peers: HashMap<crypto::Key, u64>,
    }

    impl Lab {
        fn new() -> Lab {
            let server = crypto::random();
            let mut profile = config::validate(&config::tests::sample()).unwrap();
            profile.server_public_key = crypto::public_key(&server);
            let peers = HashMap::from([(crypto::public_key(&profile.private_key), 0)]);
            let link = Fake { now: 1000.0, sent: vec![], tun: vec![], send_error: None, tun_full: false, states: vec![], health: vec![], moved: false, lost: false, stamp: 0 };
            let mut client = Client::new(profile, 2, 180.0, link);
            client.authenticating();
            Lab { client, server, peers }
        }

        fn answer(&self) -> crypto::Accepted {
            let init = self.client.link.sent.iter().rev().find(|m| m[0] == crypto::MSG_INIT).unwrap();
            crypto::respond(&self.server, init, &self.peers).unwrap()
        }

        fn connect(&mut self) -> Session {
            self.client.tick();
            let accepted = self.answer();
            self.client.on_udp(&accepted.reply);
            accepted.session
        }

        fn states(&self) -> Vec<&str> {
            self.client.link.states.iter().map(|(status, _)| status.as_str()).collect()
        }
    }

    #[test]
    fn backoff_grows_then_degrades_and_a_connection_resets_it() {
        let mut lab = Lab::new();
        for expected in [1.0, 2.0, 4.0, 8.0, 16.0, 16.0] {
            lab.client.tick();
            let delay = lab.client.next_handshake - lab.client.link.now;
            assert!((expected * 0.9..=expected * 1.1).contains(&delay), "{delay}");
            lab.client.link.now = lab.client.next_handshake;
        }
        assert_eq!(lab.states(), ["authenticating", "degraded"]);
        let accepted = lab.answer();
        lab.client.on_udp(&accepted.reply);
        assert_eq!((lab.client.state, lab.client.attempt), ("connected", 0));
        assert!(lab.client.online().load(Ordering::Relaxed));
        // A rekey is silent.
        lab.client.link.now += REKEY;
        lab.client.tick();
        assert_eq!((lab.client.metrics.rekeys, lab.client.state), (1, "connected"));
        let accepted = lab.answer();
        lab.client.on_udp(&accepted.reply);
        assert_eq!(lab.states(), ["authenticating", "degraded", "connected"]);
    }

    #[test]
    fn a_late_response_to_an_older_attempt_is_ignored() {
        let mut lab = Lab::new();
        lab.client.tick();
        let old = lab.answer();
        lab.client.link.now += 2.0;
        lab.client.tick();
        lab.client.on_udp(&old.reply);
        assert!(lab.client.session.is_none());
    }

    #[test]
    fn a_restarted_server_is_noticed_from_the_traffic() {
        let mut lab = Lab::new();
        lab.connect();
        let wait = |lab: &mut Lab, seconds: f64| {
            lab.client.link.now += seconds;
            lab.client.tick();
        };
        wait(&mut lab, 60.0); // idle: nothing is expected
        assert_eq!((lab.client.metrics.rekeys, lab.client.state), (0, "connected"));
        lab.client.on_tun(&[0x45; 40]).unwrap();
        wait(&mut lab, 9.0);
        assert_eq!(lab.client.metrics.rekeys, 0);
        wait(&mut lab, 1.0);
        wait(&mut lab, 1.0);
        assert_eq!(lab.client.metrics.rekeys, 1);
        lab.connect();
        wait(&mut lab, 9.0);
        assert_eq!((lab.client.metrics.rekeys, lab.states()), (1, vec!["authenticating", "connected"]));
        // Nobody answers: the session is lost, long before the silence that ends an idle one.
        lab.client.on_tun(&[0x45; 40]).unwrap();
        for _ in 0..26 {
            wait(&mut lab, 1.0);
        }
        assert_eq!((lab.client.metrics.rekeys, lab.client.state), (5, "reconnecting"));
    }

    #[test]
    fn a_closed_port_speeds_up_the_reconnection() {
        let mut lab = Lab::new();
        lab.connect();
        lab.client.link.now += 30.0;
        lab.client.closed_port(&io::ErrorKind::ConnectionRefused.into());
        lab.client.tick();
        lab.client.link.now += 1.0;
        lab.client.tick();
        assert_eq!(lab.client.metrics.rekeys, 1);
    }

    #[test]
    fn another_network_keeps_the_session_and_tells_the_server() {
        let mut lab = Lab::new();
        let mut server = lab.connect();
        lab.client.link.now += 5.0;
        lab.client.tick();
        (lab.client.link.moved, lab.client.link.sent) = (true, vec![]);
        lab.client.link.now += 5.0;
        lab.client.tick();
        assert_eq!(server.decrypt(&lab.client.link.sent[0]).unwrap(), b""); // the server learns the address from it
        assert_eq!((lab.client.state, lab.client.metrics.path_changes), ("connected", 1));
        // Without a session, a path that came back is tried at once, and a server that is lost is looked for.
        lab.client.link.now += 200.0;
        lab.client.tick();
        assert!(!lab.client.link.lost);
        for _ in 0..40 {
            lab.client.link.now += 1.0;
            lab.client.tick();
        }
        assert!(lab.client.link.lost && lab.client.attempt > 3);
        lab.client.link.moved = true;
        lab.client.link.now += 1.0;
        lab.client.tick();
        assert!(lab.client.attempt == 1 && lab.client.last_handshake == Some(lab.client.link.now));
    }

    #[test]
    fn a_refused_device_says_why_and_slows_down() {
        let mut lab = Lab::new();
        let mut server = lab.connect();
        let body = obj! { "reason" => "credential_revoked" };
        let refusal = server.encrypt_kind(&contracts::encode("Error", &body, 0).unwrap(), crypto::MSG_CTRL).unwrap();
        lab.client.on_udp(&refusal);
        assert_eq!((lab.client.state, lab.client.reason.as_str()), ("degraded", "the server refused this device: it was revoked"));
        assert!(!lab.client.online().load(Ordering::Relaxed));
        let handshakes = lab.client.metrics.handshakes;
        for _ in 0..130 {
            lab.client.link.now += 1.0;
            lab.client.tick();
        }
        assert!((1..=2).contains(&(lab.client.metrics.handshakes - handshakes)) && lab.client.reason.contains("revoked"));
        let accepted = lab.answer();
        lab.client.on_udp(&accepted.reply);
        assert_eq!((lab.client.state, lab.client.reason.as_str()), ("connected", ""));
    }

    #[test]
    fn link_loss_reconnects() {
        let mut lab = Lab::new();
        lab.connect();
        lab.client.link.now += 181.0;
        lab.client.tick();
        assert_eq!(lab.client.state, "reconnecting");
        assert!(!lab.client.online().load(Ordering::Relaxed) && lab.client.metrics.reconnects == 1);
        assert!(lab.client.on_tun(&[0x45; 40]).is_ok() && lab.client.metrics.tx_packets == 0);
        let accepted = lab.answer();
        lab.client.on_udp(&accepted.reply);
        assert_eq!(lab.states(), ["authenticating", "connected", "reconnecting", "connected"]);
    }

    #[test]
    fn a_dead_network_during_the_handshake_is_reported_once() {
        let mut lab = Lab::new();
        lab.client.link.send_error = Some(libc::ENETUNREACH);
        lab.client.tick();
        lab.client.link.now += 5.0;
        lab.client.tick();
        assert_eq!(lab.states(), ["authenticating", "authenticating"]);
        assert!(lab.client.reason.contains("unreachable"));
    }

    #[test]
    fn garbage_and_replays_are_dropped() {
        let mut lab = Lab::new();
        let mut server = lab.connect();
        let packet = [&[0x45][..], &[0; 27]].concat();
        let good = server.encrypt(&packet).unwrap();
        let mut forged = good.clone();
        forged[12] ^= 1;
        for datagram in [&b""[..], b"\0", &[0xff; 64], &[3], &[3; 41], &good[..good.len() - 1], &forged, &[2; 92], &[4; 50]] {
            lab.client.on_udp(datagram);
        }
        lab.client.on_udp(&good);
        lab.client.on_udp(&good);
        assert_eq!((lab.client.link.tun.clone(), lab.client.state), (vec![packet], "connected"));
        assert_eq!((lab.client.metrics.drop_decrypt, lab.client.metrics.drop_control, lab.client.metrics.rx_packets), (5, 1, 1));
        lab.client.link.tun_full = true;
        lab.client.on_udp(&server.encrypt(&[0x45; 28]).unwrap());
        assert_eq!(lab.client.metrics.drop_tun_full, 1);
    }

    #[test]
    fn oversized_packets_warn_once_and_other_errors_surface() {
        let mut lab = Lab::new();
        lab.connect();
        captured();
        lab.client.link.send_error = Some(libc::EMSGSIZE);
        lab.client.on_tun(&[0x45; 1380]).unwrap();
        lab.client.on_tun(&[0x45; 1380]).unwrap();
        let lines = captured();
        assert!(lines.len() == 1 && lines[0].contains("tunnel MTU of about 1343"), "{lines:?}");
        assert_eq!(lab.client.metrics.drop_too_big, 2);
        lab.client.link.send_error = Some(libc::ENETDOWN);
        assert!(lab.client.on_tun(&[0x45; 100]).is_err() && lab.client.metrics.send_errors == 1);
    }

    #[test]
    fn a_handshake_that_does_not_fit_the_path_warns_with_the_needed_size() {
        let mut lab = Lab::new();
        captured();
        lab.client.link.send_error = Some(libc::EMSGSIZE);
        lab.client.tick();
        lab.client.link.now += 5.0;
        lab.client.tick();
        let lines = captured();
        assert!(lines.len() == 1 && lines[0].contains("1321 bytes over IPv4"), "{lines:?}");
    }

    #[test]
    fn the_control_plane_is_negotiated_and_falls_back() {
        let mut lab = Lab::new();
        let mut server = lab.connect();
        let (kind, payload) = server.decrypt_frame(lab.client.link.sent.last().unwrap()).unwrap();
        let hello = contracts::decode(&payload).unwrap();
        assert_eq!((kind, hello.kind.as_str()), (crypto::MSG_CTRL, "ClientHello"));
        assert_eq!(hello.body.get("device_id").unwrap().as_str(), Some(lab.client.profile.device_id.as_str()));
        let reply = contracts::encode("ServerHello", &obj! { "version" => 2 }, 0).unwrap();
        lab.client.on_udp(&server.encrypt_kind(&reply, crypto::MSG_CTRL).unwrap());
        lab.client.link.now += 6.0;
        lab.client.tick();
        assert_eq!((lab.client.protocol, lab.client.metrics.control_fallbacks), (2, 0));
        lab.client.on_udp(&server.encrypt_kind(&reply, crypto::MSG_CTRL).unwrap()); // duplicate envelope
        assert_eq!(lab.client.metrics.drop_control, 1);

        let mut silent = Lab::new();
        silent.connect();
        silent.client.link.now += 6.0;
        silent.client.tick();
        assert_eq!((silent.client.protocol, silent.client.metrics.control_fallbacks), (1, 1));
    }

    #[test]
    fn health_is_periodic_and_carries_no_secrets() {
        let mut lab = Lab::new();
        lab.connect();
        for _ in 0..130 {
            lab.client.link.now += 0.5;
            lab.client.tick();
        }
        assert_eq!(lab.client.link.health.len(), 2);
        let last = lab.client.link.health.last().unwrap();
        assert_eq!(last.get("lastRxAge"), Some(&Json::Float(60.0)));
        assert_eq!(last.get("metrics").unwrap().get("handshakes"), Some(&Json::Int(1)));
        assert!(!last.dump().contains(&crypto::b64(&lab.client.profile.private_key)));
        lab.client.stopped();
        assert_eq!(lab.states().last(), Some(&"stopped"));
    }
}
