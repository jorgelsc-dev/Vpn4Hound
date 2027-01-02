//! Who may use the panel: roles, sessions that can be revoked, limits on wrong credentials and an audit trail.
//!
//! The token printed at the start belongs to the administrator, who can invite others with a role. Root can also
//! make one-time codes with `vpn4hound-server code` (see `codes`), which open an administrator session without the
//! token. Sessions live in memory, so stopping the panel ends them all.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use wsbuilder::crypto::{constant_time_eq, hex, sha1, sha256};
use wsbuilder::http::Request;
use wsbuilder::timeutil::iso_utc;
use wsbuilder::{obj, Json};

use crate::events::{append, logs_dir, tail};
use crate::files::{num, only_fields, text, token, unix_now};
use crate::web::codes;
use crate::{snapshots, Res};

const SESSION_TTL: f64 = 12.0 * 3600.0;
const IDLE_TTL: f64 = 2.0 * 3600.0;
const INVITE_TTL: f64 = 600.0;
/// More wrong credentials than this in a minute are answered with 429.
const MAX_FAILURES: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Permission {
    Telemetry,
    Evidence,
    Services,
    Config,
    Secrets,
    Destructive,
    Audit,
    Sessions,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    Admin,
    Operator,
    Analyst,
    Auditor,
}

impl Role {
    const ALL: [Role; 4] = [Role::Admin, Role::Analyst, Role::Auditor, Role::Operator];

    pub fn name(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Operator => "operator",
            Role::Analyst => "analyst",
            Role::Auditor => "auditor",
        }
    }

    pub fn parse(name: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|role| role.name() == name)
    }

    pub fn may(self, permission: Permission) -> bool {
        use Permission::{Audit, Evidence, Services, Telemetry};
        match self {
            Role::Admin => true,
            Role::Operator => matches!(permission, Telemetry | Evidence | Services),
            Role::Analyst => matches!(permission, Telemetry | Evidence),
            Role::Auditor => matches!(permission, Telemetry | Audit),
        }
    }
}

/// What a request needs. Unknown routes fall in the strictest class of their method.
pub fn needed(method: &str, path: &str) -> Permission {
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    if method == "GET" {
        return match parts[..] {
            ["api", "manage", "peers", .., "download"] => Permission::Secrets,
            ["api", "packets" | "requests" | "mitm-requests" | "flows" | "keylog" | "views", ..] | ["api", "manage", "evidence" | "export" | "alerts", ..]
            | ["api", "manage", "analyst", "jobs", ..] => Permission::Evidence,
            ["api", "manage", "audit" | "snapshots"] => Permission::Audit,
            ["api", "manage", "sessions"] => Permission::Sessions,
            _ => Permission::Telemetry,
        };
    }
    match parts[..] {
        ["api", "auth", "logout"] => Permission::Telemetry, // anyone may end their own session
        ["api", "manage", "sessions", ..] => Permission::Sessions,
        ["api", "manage", "policy", "simulate" | "test" | "regex" | "blocked"] | ["api", "manage", "analyst", "ask"] | ["api", "manage", "dns", "cache"] => Permission::Evidence, // only reads
        ["api", "manage", "analyst", "load" | "unload"] => Permission::Services,
        ["api", "manage", "services", ..] | ["api", "fetch"] | ["api", "manage", "evidence"] => Permission::Services,
        // Answers to an incident: the operator may release, quarantine or flush without changing the rules.
        ["api", "manage", "security", "release" | "quarantine" | "throttle" | "unban"] | ["api", "manage", "dns", "flush" | "forget"]
        | ["api", "manage", "http-cache", "forget"] => Permission::Services,
        ["api", "manage", "snapshots", ..] | ["api", "manage", "evidence", "delete"] | ["api", "manage", "update" | "init" | "ca"] | ["api", "clear"]
        | ["api", "manage", "peers", _, "remove"] | ["api", "manage", "analyst", "models", "delete"] => Permission::Destructive,
        _ => Permission::Config,
    }
}

/// Requests that leave a line in the audit log.
pub fn is_audited(method: &str, path: &str) -> bool {
    let reads_traffic = ["/api/manage/export", "/api/keylog/", "/api/manage/evidence/", "/api/manage/analyst/ask"].iter().any(|start| path.starts_with(start));
    // Each piece of an uploaded model is not a change: its end (upload/finish) is recorded.
    let is_piece = path == "/api/manage/analyst/upload";
    reads_traffic || !is_piece && !matches!(needed(method, path), Permission::Telemetry | Permission::Evidence)
}

// -------------------------------------------------------------------- MFA

fn base32(text: &str) -> Option<Vec<u8>> {
    let (mut bits, mut count, mut out) = (0u64, 0, Vec::new());
    for letter in text.bytes().filter(|byte| !matches!(byte, b' ' | b'=')) {
        let value = match letter.to_ascii_uppercase() {
            letter @ b'A'..=b'Z' => letter - b'A',
            digit @ b'2'..=b'7' => digit - b'2' + 26,
            _ => return None,
        };
        bits = bits << 5 | u64::from(value);
        count += 5;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    (!out.is_empty()).then_some(out)
}

fn hmac_sha1(key: &[u8], data: &[u8]) -> [u8; 20] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..20].copy_from_slice(&sha1(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner = sha1(&[&block.map(|byte| byte ^ 0x36)[..], data].concat());
    sha1(&[&block.map(|byte| byte ^ 0x5c)[..], &inner].concat())
}

/// The six digits of RFC 6238 for a time.
fn totp(key: &[u8], time: u64) -> String {
    let digest = hmac_sha1(key, &(time / 30).to_be_bytes());
    let at = usize::from(digest[19] & 15);
    let number = u32::from_be_bytes([digest[at], digest[at + 1], digest[at + 2], digest[at + 3]]) & 0x7fff_ffff;
    format!("{:06}", number % 1_000_000)
}

// --------------------------------------------------------------- Sessions

struct Login {
    role: Role,
    created: f64,
    seen: f64,
    /// How it began: token, invite or code.
    via: String,
}

#[derive(Default)]
struct State {
    sessions: HashMap<String, Login>,
    invites: HashMap<String, (Role, f64)>,
    failures: VecDeque<f64>,
    /// Step of the last code used, so that none works twice.
    last_code: u64,
}

/// Who makes a request.
#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub id: String,
    pub role: Role,
    /// Identified by the cookie of a browser, which other sites could try to use.
    pub by_cookie: bool,
}

pub struct Access {
    pub token: String,
    pub cookie: String,
    mfa: Option<Vec<u8>>,
    state: Mutex<State>,
}

fn public_id(id: &str) -> String {
    hex(&sha256(id.as_bytes())[..8])
}

fn is_equal(a: &str, b: &str) -> bool {
    constant_time_eq(a.as_bytes(), b.as_bytes())
}

fn audit_path() -> PathBuf {
    logs_dir().join("audit.ndjson")
}

impl Access {
    /// `mfa` is the optional base32 secret of an authenticator application.
    pub fn new(token: String, port: u16, mfa: Option<&str>) -> Res<Access> {
        let mfa = mfa.filter(|secret| !secret.is_empty()).map(|secret| base32(secret).ok_or("VPN4HOUND_MFA_SECRET must be base32.")).transpose()?;
        // Cookies ignore the port, so its name has it.
        Ok(Access { token, cookie: format!("vpn4hound_{port}"), mfa, state: Mutex::default() })
    }

    /// Whether the token also needs the code of an authenticator.
    pub fn has_mfa(&self) -> bool {
        self.mfa.is_some()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn is_code_valid(&self, state: &mut State, code: &str, now: f64) -> bool {
        let Some(key) = &self.mfa else { return true };
        let step = now as u64 / 30;
        let found = (step - 1..=step + 1).find(|step| is_equal(&totp(key, step * 30), code));
        let is_new = found.is_some_and(|step| step > state.last_code);
        if is_new {
            state.last_code = found.unwrap_or(0);
        }
        is_new
    }

    /// Changes the token of the administrator, a one-time invitation or a one-time code of root for a new session.
    pub fn redeem(&self, credential: &str, code: &str) -> Option<String> {
        let now = unix_now();
        let mut state = self.state();
        let (role, via) = if is_equal(credential, &self.token) {
            (self.is_code_valid(&mut state, code, now).then_some(Role::Admin)?, "token")
        } else if let Some((role, end)) = state.invites.remove(credential) {
            ((end > now).then_some(role)?, "invite")
        } else if codes::take(credential) {
            // Made by root on this computer, which is a stronger proof than the authenticator.
            (Role::Admin, "code")
        } else {
            return None;
        };
        let id = token(32);
        state.sessions.insert(id.clone(), Login { role, created: now, seen: now, via: via.into() });
        Some(id)
    }

    /// Ends the session of this browser. False for scripts, which have none.
    pub fn end(&self, request: &Request) -> bool {
        request.cookie(&self.cookie).is_some_and(|id| self.state().sessions.remove(&id).is_some())
    }

    pub fn authenticate(&self, request: &Request) -> Option<Session> {
        // Scripts use the token of the administrator directly.
        if request.header("authorization").and_then(|value| value.strip_prefix("Bearer ")).is_some_and(|token| is_equal(token, &self.token)) {
            return Some(Session { id: "bootstrap".into(), role: Role::Admin, by_cookie: false });
        }
        let id = request.cookie(&self.cookie)?;
        let now = unix_now();
        let mut state = self.state();
        state.sessions.retain(|_, login| now - login.created < SESSION_TTL && now - login.seen < IDLE_TTL);
        let login = state.sessions.get_mut(&id)?;
        login.seen = now;
        Some(Session { id: public_id(&id), role: login.role, by_cookie: true })
    }

    /// Notes a wrong credential. True when there have been too many.
    pub fn is_throttled(&self) -> bool {
        let now = unix_now();
        let mut state = self.state();
        state.failures.push_back(now);
        while state.failures.front().is_some_and(|time| *time < now - 60.0) {
            state.failures.pop_front();
        }
        state.failures.len() > MAX_FAILURES
    }

    pub fn invite(&self, data: &Json) -> Res<Json> {
        let role = Role::parse(text(data, "role")).filter(|_| only_fields(data, &["role"]));
        let role = role.ok_or_else(|| format!("Choose a role: {}.", Role::ALL.map(Role::name).join(", ")))?;
        let (token, now) = (token(32), unix_now());
        let mut state = self.state();
        state.invites.retain(|_, (_, end)| *end > now);
        state.invites.insert(token.clone(), (role, now + INVITE_TTL));
        Ok(obj! { "ok" => true, "role" => role.name(), "path" => format!("/?token={token}"), "expiresIn" => INVITE_TTL })
    }

    pub fn list(&self, current: &str) -> Json {
        let state = self.state();
        let mut rows: Vec<Json> = Vec::new();
        for (id, login) in &state.sessions {
            let id = public_id(id);
            rows.push(obj! {
                "id" => id.as_str(), "role" => login.role.name(), "created" => login.created, "seen" => login.seen, "current" => id == current,
                "via" => login.via.as_str(),
            });
        }
        rows.sort_by(|a, b| num(b, "created").total_cmp(&num(a, "created")));
        obj! { "sessions" => rows }
    }

    /// Ends one session, or with `others` all but the current one and the pending invitations.
    pub fn revoke(&self, data: &Json, current: &str) -> Res<Json> {
        let target = text(data, "id");
        if !only_fields(data, &["id", "confirm"]) || text(data, "confirm") != "revoke" || target.is_empty() {
            return Err("Confirm with {\"id\": \"<session id>|others\", \"confirm\": \"revoke\"}.".into());
        }
        let mut state = self.state();
        let before = state.sessions.len();
        state.sessions.retain(|id, _| if target == "others" { public_id(id) == current } else { public_id(id) != target });
        if target == "others" {
            state.invites.clear();
        }
        Ok(obj! { "ok" => true, "revoked" => (before - state.sessions.len()) as i64 })
    }

    /// Sessions for the updated version of this program.
    pub fn export(&self) -> Json {
        let row = |(id, login): (&String, &Login)| {
            (id.clone(), obj! { "role" => login.role.name(), "created" => login.created, "seen" => login.seen, "via" => login.via.as_str() })
        };
        Json::Object(self.state().sessions.iter().take(200).map(row).collect())
    }

    pub fn import(&self, sessions: &Json) {
        let Json::Object(rows) = sessions else { return };
        for (id, row) in rows {
            if let Some(role) = Role::parse(text(row, "role")) {
                let login = Login { role, created: num(row, "created"), seen: num(row, "seen"), via: text(row, "via").to_string() };
                self.state().sessions.insert(id.clone(), login);
            }
        }
    }
}

/// Adds a line to the audit log: never queries, bodies, tokens or cookies.
pub fn audit(session: Option<&Session>, action: &str, target: &str, status: u16, reason: &str) {
    let row = obj! {
        "ts" => iso_utc(unix_now()), "actor" => session.map(|session| session.id.as_str()), "role" => session.map(|session| session.role.name()),
        "action" => action, "target" => target, "result" => i64::from(status), "reason" => reason, "configVersion" => snapshots::current_version(),
    };
    if let Err(error) = append(&audit_path(), &row.dump()) {
        eprintln!("The audit log was not written: {error}");
    }
}

pub fn read_audit(limit: usize) -> Json {
    let text = tail(&audit_path(), 1 << 20).unwrap_or_default();
    let mut rows: Vec<Json> = text.lines().filter_map(|line| Json::parse(line).ok()).collect();
    let rows = rows.split_off(rows.len().saturating_sub(limit.clamp(1, 1000)));
    obj! { "events" => rows }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::items;

    fn access(mfa: Option<&str>) -> Access {
        Access::new("t".repeat(64), 1, mfa).unwrap()
    }

    fn with_cookie(id: &str) -> Request {
        Request::new("GET", "/").with_header("Cookie", &format!("other=1; vpn4hound_1={id}"))
    }

    #[test]
    fn codes_follow_the_standard_and_work_once() {
        // RFC 6238, appendix B.
        let key = b"12345678901234567890";
        for (time, code) in [(59, "287082"), (1_111_111_109, "081804"), (20_000_000_000, "353130")] {
            assert_eq!(totp(key, time), code);
        }
        let secret = "GEZD GNBV GY3T QOJQ gezdgnbvgy3tqojq";
        assert_eq!(base32(secret).unwrap(), key);
        let access = access(Some(secret));
        assert!(access.redeem(&access.token, "").is_none() && access.redeem(&access.token, "000000x").is_none());
        let code = totp(key, unix_now() as u64);
        assert!(access.redeem(&access.token, &code).is_some() && access.redeem(&access.token, &code).is_none());
        let invite = access.invite(&obj! { "role" => "analyst" }).unwrap();
        assert!(access.redeem(text(&invite, "path").trim_start_matches("/?token="), "").is_some(), "invitations need no code");
        assert!(Access::new(String::new(), 1, Some("not base32!")).is_err());
    }

    #[test]
    fn invitations_and_sessions_end() {
        let access = access(None);
        let admin = access.redeem(&access.token, "").unwrap();
        let me = access.authenticate(&with_cookie(&admin)).unwrap();
        assert_eq!((me.role, me.by_cookie), (Role::Admin, true));
        let invite = access.invite(&obj! { "role" => "auditor" }).unwrap();
        let path = text(&invite, "path").trim_start_matches("/?token=").to_string();
        let guest = access.redeem(&path, "").unwrap();
        assert!(access.redeem(&path, "").is_none(), "one use");
        assert_eq!(access.authenticate(&with_cookie(&guest)).unwrap().role, Role::Auditor);
        let late = access.invite(&obj! { "role" => "auditor" }).unwrap();
        access.state().invites.values_mut().for_each(|invite| invite.1 = 0.0);
        assert!(access.redeem(text(&late, "path").trim_start_matches("/?token="), "").is_none());
        assert!(access.invite(&obj! { "role" => "root" }).is_err());

        let copy = Access::new(access.token.clone(), 1, None).unwrap();
        copy.import(&access.export());
        assert_eq!(items(&copy.list(&me.id), "sessions").len(), 2);
        assert!(copy.revoke(&obj! { "id" => "others" }, &me.id).is_err());
        copy.revoke(&obj! { "id" => "others", "confirm" => "revoke" }, &me.id).unwrap();
        assert!(copy.authenticate(&with_cookie(&guest)).is_none() && copy.authenticate(&with_cookie(&admin)).is_some());
        assert!(copy.end(&with_cookie(&admin)) && !copy.end(&with_cookie(&admin)), "a session ends once");
        assert!(copy.authenticate(&with_cookie(&admin)).is_none());
        let admin = copy.redeem(&copy.token, "").unwrap();
        copy.state().sessions.get_mut(&admin).unwrap().seen -= IDLE_TTL;
        assert!(copy.authenticate(&with_cookie(&admin)).is_none());
        let bearer = |token: &str| copy.authenticate(&Request::new("GET", "/").with_header("Authorization", &format!("Bearer {token}")));
        assert!(bearer(&copy.token).is_some() && bearer("x").is_none() && bearer("").is_none());
        assert_eq!((0..=MAX_FAILURES).filter(|_| copy.is_throttled()).count(), 1);
    }

    #[test]
    fn root_codes_open_one_administrator_session() {
        let _sandbox = crate::testkit::Sandbox::new();
        let access = access(Some("GEZDGNBVGY3TQOJQ"));
        let code = codes::create(1).unwrap();
        let id = access.redeem(&code, "").expect("no password and no authenticator");
        assert!(access.redeem(&code, "").is_none(), "one use");
        let me = access.authenticate(&with_cookie(&id)).unwrap();
        assert_eq!(me.role, Role::Admin);
        assert_eq!(text(&items(&access.list(&me.id), "sessions")[0], "via"), "code");
        assert!(access.end(&with_cookie(&id)) && access.authenticate(&with_cookie(&id)).is_none(), "signing out ends it for good");
    }

    #[test]
    fn routes_need_the_right_permission() {
        use Permission::*;
        for (method, path, expected) in [
            ("GET", "/api/status", Telemetry), ("GET", "/api/packets", Evidence), ("GET", "/api/flows/3", Evidence), ("GET", "/api/keylog/flow/1", Evidence),
            ("GET", "/api/manage/evidence/x.pcap", Evidence), ("GET", "/api/manage/export", Evidence), ("GET", "/api/manage/peers/phone/download", Secrets),
            ("GET", "/api/manage/audit", Audit), ("GET", "/api/manage/sessions", Sessions), ("POST", "/api/manage/sessions/revoke", Sessions),
            ("POST", "/api/manage/services/vpn/stop", Services), ("POST", "/api/fetch", Services), ("POST", "/api/manage/evidence", Services),
            ("POST", "/api/manage/evidence/delete", Destructive), ("POST", "/api/manage/update", Destructive), ("POST", "/api/manage/init", Destructive),
            ("POST", "/api/manage/peers/phone/remove", Destructive), ("POST", "/api/manage/peers/phone/edit", Config), ("POST", "/api/manage/server", Config),
            ("POST", "/api/manage/policy/simulate", Evidence), ("POST", "/api/manage/policy/blocked", Evidence), ("POST", "/api/manage/policy", Config), ("POST", "/api/auth/logout", Telemetry), ("POST", "/api/clear", Destructive), ("POST", "/anything", Config), ("DELETE", "/api/packets", Config),
        ] {
            assert_eq!(needed(method, path), expected, "{method} {path}");
        }
        assert!(is_audited("GET", "/api/manage/export") && is_audited("POST", "/api/manage/web") && !is_audited("GET", "/api/packets"));
        assert!(!Role::Operator.may(Config) && !Role::Auditor.may(Evidence) && Role::Analyst.may(Evidence));
    }
}
