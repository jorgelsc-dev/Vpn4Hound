//! The same rules for the HTTPS inspection, which is another process and the only one that knows the address of a page.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use wsbuilder::{obj, Json};

use super::names::{self, Seen};
use super::{Action, Facts, Policy};
use crate::files::{home, read_json, text, unix_now};
use crate::packet::TCP;
use crate::security::commands;
use crate::tunnel::config;

/// How often the files are looked at, and how often the server gets the news.
const EVERY: Duration = Duration::from_secs(3);
const MAX_NEWS: usize = 50;

struct State {
    policy: Arc<Policy>,
    /// Names of the devices by their address.
    names: Arc<HashMap<IpAddr, String>>,
    modified: Option<SystemTime>,
    looked: Option<Instant>,
    sent: Instant,
    /// Matches for the server, which keeps the counters and the alerts.
    news: Vec<Json>,
}

pub struct Judge(Mutex<State>);

/// Who asks and where the connection goes.
#[derive(Clone, Copy)]
pub struct Asker {
    pub client: IpAddr,
    pub far: Option<IpAddr>,
    pub port: u16,
}

impl Default for Judge {
    fn default() -> Judge {
        let state = State { policy: Arc::default(), names: Arc::default(), modified: None, looked: None, sent: Instant::now(), news: vec![] };
        Judge(Mutex::new(state))
    }
}

impl Judge {
    /// The state, with the files read again if it is time. An invalid policy keeps the one before.
    fn fresh(&self) -> MutexGuard<'_, State> {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if state.looked.is_some_and(|looked| looked.elapsed() < EVERY) {
            return state;
        }
        state.looked = Some(Instant::now());
        let path = home().join("policy.json");
        let modified = path.metadata().and_then(|facts| facts.modified()).ok();
        let now = unix_now();
        if modified != state.modified {
            let policy = if modified.is_some() { read_json(&path).and_then(|document| Policy::compile(&document)) } else { Ok(Policy::default()) };
            match policy {
                Ok(policy) => state.policy = Arc::new(policy),
                Err(error) => eprintln!("policy.json rejected, the previous policy stays active: {error}"),
            }
            state.modified = modified;
        } else if state.policy.changes_with_clock(now) {
            // Others may be using the old one: they finish with it.
            if let Ok(policy) = read_json(&path).and_then(|document| Policy::compile(&document)) {
                state.policy = Arc::new(policy);
            }
        }
        if let Ok(peers) = config::list_peers() {
            let addresses = peers.iter().flat_map(|peer| ["ip", "ip6"].map(|field| (text(peer, field).parse().ok(), text(peer, "name").to_string())));
            state.names = Arc::new(addresses.filter_map(|(ip, name)| Some((ip?, name))).collect());
        }
        state
    }

    /// Whether some rule needs to read every request, so one that cannot be read may not pass.
    pub fn must_read(&self) -> bool {
        self.fresh().policy.rules.iter().any(|rule| rule.has_requests())
    }

    /// Whether a request goes on.
    pub fn allows(&self, asker: Asker, method: &str, url: &str) -> bool {
        let mut state = self.fresh();
        let (policy, devices) = (state.policy.clone(), state.names.clone());
        let peer = devices.get(&asker.client).map_or("", String::as_str);
        let seen: Seen = names::request(method, url);
        let facts = Facts { peer, inbound: false, proto: TCP, ip: asker.far, port: Some(asker.port), seen: Some(&seen), payload: "", is_over: true };
        let outcome = policy.evaluate(&facts);
        let evasion = policy.evasion(&facts, outcome.rule, false).filter(|_| outcome.allowed);
        let is_allowed = outcome.allowed && evasion.is_none();
        let reason = evasion.map_or_else(|| policy.reason(outcome.rule), Arc::from);
        let watched = outcome.watches.iter().map(|at| &policy.rules[*at]).filter(|rule| rule.action == Action::Watch).map(|rule| rule.id.clone());
        let news: Vec<(Arc<str>, bool)> = watched.map(|rule| (rule, false)).chain((!is_allowed).then_some((reason, true))).collect();
        for (rule, is_block) in news {
            let row = obj! {
                "peer" => peer, "rule" => &*rule, "blocked" => is_block, "address" => asker.far.map(|ip| ip.to_string()), "port" => i64::from(asker.port),
                "name" => seen.url.chars().filter(|c| !c.is_control()).take(300).collect::<String>(),
            };
            if state.news.len() < MAX_NEWS && !state.news.contains(&row) {
                state.news.push(row);
            }
        }
        is_allowed
    }

    /// Tells the server what matched, in one request however many there were.
    pub fn tick(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if state.news.is_empty() || state.sent.elapsed() < EVERY {
            return;
        }
        state.sent = Instant::now();
        let rows = std::mem::take(&mut state.news);
        drop(state);
        let _ = commands::send("rule_matches", obj! { "rows" => rows });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::write_json;
    use crate::testkit::Sandbox;

    #[test]
    fn requests_follow_the_policy_of_the_server() {
        let _sandbox = Sandbox::new();
        let document = r#"{"strict": true, "rules": [{"id": "uploads", "action": "drop", "methods": ["PUT"], "url_regex": "^files\\.example/private/"}, {"id": "look", "action": "watch", "domains": ["files.example"]}]}"#;
        let asker = Asker { client: "10.77.0.2".parse().unwrap(), far: "1.1.1.1".parse().ok(), port: 443 };
        write_json(&home().join("policy.json"), &Json::parse(document).unwrap()).unwrap();
        let judge = Judge::default();
        assert!(judge.must_read());
        assert!(judge.allows(asker, "GET", "https://files.example/private/a") && judge.allows(asker, "PUT", "https://files.example/public/a"));
        assert!(!judge.allows(asker, "PUT", "https://FILES.example:443/private/a"));
        assert!(!judge.allows(asker, "POST", "https://cloudflare-dns.com/dns-query"), "behind another name");
        judge.0.lock().unwrap().sent = Instant::now().checked_sub(EVERY).unwrap();
        judge.tick();
        let told = commands::take();
        assert_eq!((told.len(), told[0].get("rows").and_then(Json::as_array).map_or(0, |rows| rows.len())), (1, 4));
        std::fs::write(home().join("policy.json"), "{").unwrap();
        judge.0.lock().unwrap().looked = None;
        assert!(!judge.allows(asker, "PUT", "https://files.example/private/a"), "a broken file keeps the rules");
    }
}
