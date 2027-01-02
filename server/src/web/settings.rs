//! `web.json`: limits of the browser proxy, its way out, the ports of the next launch and the interfaces that may
//! reach the panel (all of them until the operator chooses).

use std::path::PathBuf;

use wsbuilder::{obj, Json};

use crate::capture::DEFAULT_QUOTA_MB;
use crate::files::{home, int, lock_dir, only_fields, read_object, text, write_json};
use crate::web::cache::Plan;
use crate::web::gate::Choice;
use crate::web::proxy::socks_address;
use crate::Res;

/// Bodies in memory never take more than this.
const MEMORY: i64 = 16 << 20;
const NUMBERS: [(&str, i64, i64, i64); 5] = [
    ("request_limit", 200, 10, 500),
    ("body_limit", 64 * 1024, 1024, 256 * 1024),
    ("port", 8765, 1024, 65535),
    ("proxy_port", 8080, 1024, 65535),
    ("packets_quota_mb", DEFAULT_QUOTA_MB, 16, 102_400),
];

pub fn path() -> PathBuf {
    home().join("web.json")
}

/// The saved settings, with every field present and within its limits.
pub fn load() -> Json {
    let saved = read_object(&path());
    let mut result = obj! {
        "socks" => Some(text(&saved, "socks")).filter(|socks| socks_address(socks).is_ok()).unwrap_or(""),
        "interfaces" => Choice::read(saved.get("interfaces")).to_json(),
        "proxy_interfaces" => Choice::read(saved.get("proxy_interfaces")).to_json(),
        "tunnel_panel" => saved.get("tunnel_panel") != Some(&Json::Bool(false)),
        // Off: the panel in the tunnel also speaks HTTP/2 and HTTP/1.1, for browsers that do not use HTTP/3 with it. 0.18
        // had `tunnel_http2`, off by default and written with any other change, so its value says nothing.
        "tunnel_http3_only" => saved.get("tunnel_http3_only") == Some(&Json::Bool(true)),
        "tunnel_key_exchange" => if text(&saved, "tunnel_key_exchange") == "hybrid" { "hybrid" } else { "pq" },
    };
    for (name, default, least, most) in NUMBERS {
        result.set(name, int(&saved, name, default).clamp(least, most));
    }
    let requests = int(&result, "request_limit", 0);
    if requests * int(&result, "body_limit", 0) > MEMORY {
        result.set("body_limit", MEMORY / requests);
    }
    result
}

/// Applies the fields of `changes`. Fields that this version does not know stay in the file.
pub fn edit(changes: &Json) -> Res<()> {
    let known: Vec<&str> = NUMBERS.iter().map(|number| number.0).chain(["socks", "interfaces", "proxy_interfaces", "tunnel_panel", "tunnel_http3_only", "tunnel_key_exchange"]).collect();
    let Json::Object(fields) = changes else { return Err("Send an object.".into()) };
    if !only_fields(changes, &known) {
        return Err(format!("Only these can be changed: {}.", known.join(", ")));
    }
    let _lock = lock_dir(&home())?;
    let mut merged = load();
    for (name, value) in fields {
        match NUMBERS.iter().find(|number| number.0 == name) {
            Some((_, _, least, most)) if !value.as_i64().is_some_and(|value| (*least..=*most).contains(&value)) => {
                return Err(format!("{name} must be between {least} and {most}."));
            }
            None if matches!(name.as_str(), "tunnel_panel" | "tunnel_http3_only") && value.as_bool().is_none() => return Err(format!("{name} must be true or false.")),
            None if name == "tunnel_key_exchange" => drop(crate::panel_tls::policy(value.as_str().unwrap_or("?"))?),
            None if matches!(name.as_str(), "tunnel_panel" | "tunnel_http3_only") => {}
            None if name == "interfaces" || name == "proxy_interfaces" => {
                merged.set(name, Choice::parse(value)?.to_json());
                continue;
            }
            None if value.as_str() != Some("") => drop(socks_address(value.as_str().unwrap_or("?"))?),
            _ => {}
        }
        merged.set(name, value.clone());
    }
    if int(&merged, "request_limit", 0) * int(&merged, "body_limit", 0) > MEMORY {
        return Err("Requests × body limit must not exceed 16 MiB.".into());
    }
    if int(&merged, "port", 0) == int(&merged, "proxy_port", 0) {
        return Err("The panel and the proxy need different ports.".into());
    }
    let mut saved = read_object(&path());
    if let Json::Object(fields) = merged {
        for (name, value) in fields {
            saved.set(&name, value);
        }
    }
    write_json(&path(), &saved)
}

/// Size and rules of the HTTP cache of the browser proxy; the defaults if the file was edited by hand and is wrong.
pub fn http_cache() -> Plan {
    read_object(&path()).get("http_cache").and_then(|document| Plan::compile(document).ok()).unwrap_or_default()
}

pub fn save_http_cache(plan: &Plan) -> Res<()> {
    let _lock = lock_dir(&home())?;
    let mut saved = read_object(&path());
    saved.set("http_cache", plan.to_json());
    write_json(&path(), &saved)
}

/// The interfaces that may reach the panel.
pub fn interfaces(web: &Json) -> Choice {
    Choice::read(web.get("interfaces"))
}

/// The interfaces that may use the browser proxy.
pub fn proxy_interfaces(web: &Json) -> Choice {
    Choice::read(web.get("proxy_interfaces"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    #[test]
    fn only_valid_settings_are_saved() {
        let _sandbox = Sandbox::new();
        for bad in [
            r#"{"x": 1}"#, r#"{"port": 80}"#, r#"{"port": 8080}"#, r#"{"request_limit": 500, "body_limit": 262144}"#, r#"{"socks": "10.0.0.1:1"}"#,
            r#"{"socks": 1}"#, r#"{"tunnel_http3_only": "yes"}"#, r#"{"request_limit": "9"}"#, "[]",
        ] {
            assert!(edit(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert!(!path().exists());
        write_json(&path(), &Json::parse(r#"{"future": 1, "request_limit": 9999, "body_limit": 262144}"#).unwrap()).unwrap();
        assert_eq!((int(&load(), "request_limit", 0), int(&load(), "body_limit", 0)), (500, 33554));
        edit(&obj! { "socks" => "127.0.0.1:1080", "body_limit" => 1024 }).unwrap();
        assert_eq!((text(&load(), "socks"), int(&read_object(&path()), "future", 0)), ("127.0.0.1:1080", 1));
        edit(&obj! { "socks" => "" }).unwrap();
        assert_eq!(text(&load(), "socks"), "");

        assert_eq!(interfaces(&load()), Choice::All, "every interface until one is chosen");
        assert!(edit(&obj! { "interfaces" => "some" }).is_err());
        let plan = Plan { quota_mb: 9, rules: vec![] };
        save_http_cache(&plan).unwrap();
        edit(&Json::parse(r#"{"interfaces": ["eth0", "lo"]}"#).unwrap()).unwrap();
        assert_eq!(interfaces(&load()), Choice::Only(vec!["eth0".into()]), "the loopback is always allowed, never listed");
        edit(&obj! { "interfaces" => "all" }).unwrap();
        assert_eq!(http_cache(), plan, "the other settings leave it alone");
        assert_eq!(interfaces(&load()), Choice::All);
        assert_eq!(proxy_interfaces(&load()), Choice::All);
        edit(&Json::parse(r#"{"proxy_interfaces": []}"#).unwrap()).unwrap();
        assert_eq!(proxy_interfaces(&load()), Choice::Only(vec![]), "only this computer");
    }
}
