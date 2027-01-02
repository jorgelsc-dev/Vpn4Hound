//! What the panel and the command line do with `policy.json`: change a rule, try one, and not cut off who changes it.

use std::net::IpAddr;

use wsbuilder::{obj, Json};

use super::names::{self, Kind, Seen};
use super::{protocol, regex, Facts, Policy, TCP, UDP};
use crate::changes;
use crate::files::{home, items, lock_dir, only_fields, text};
use crate::Res;

const FILE: &str = "policy.json";

pub fn document() -> Json {
    changes::document(FILE, obj! { "default" => "allow", "rules" => Json::array() })
}

/// Changes `policy.json` if the result is valid, and returns its version.
pub fn change(edit: impl FnOnce(&mut Json) -> Res<()>) -> Res<String> {
    let _lock = lock_dir(&home())?;
    let mut document = document();
    Policy::compile(&document).map_err(|error| format!("policy.json has an error; correct it first. {error}"))?;
    edit(&mut document)?;
    let version = Policy::compile(&document)?.version;
    changes::replace(FILE, &document)?;
    Ok(version)
}

/// Adds a rule, or puts it in the place of a deleted one.
pub fn add(document: &mut Json, rule: Json) -> Res<()> {
    let id = text(&rule, "id").to_string();
    let mut rules = items(document, "rules").to_vec();
    if rules.iter().any(|known| text(known, "id") == id && text(known, "state") != "deleted") {
        return Err(format!("There is a rule {id:?} already."));
    }
    rules.retain(|known| text(known, "id") != id);
    rules.push(rule);
    document.set("rules", rules);
    Ok(())
}

/// Sets the state of a rule: `active`, `disabled` or `deleted`.
pub fn set_state(document: &mut Json, id: &str, state: &str) -> Res<()> {
    let mut rules = items(document, "rules").to_vec();
    let rule = rules.iter_mut().find(|rule| text(rule, "id") == id && text(rule, "state") != "deleted").ok_or_else(|| format!("There is no rule {id:?}."))?;
    rule.set("state", state);
    document.set("rules", rules);
    Ok(())
}

/// What the rules would do with a connection that somebody describes.
pub fn explain(document: &Json, query: &Json) -> Res<Json> {
    if !only_fields(query, &["peer", "direction", "protocol", "address", "port", "name", "url", "method", "payload"]) {
        return Err("A test has peer, direction, protocol, address, port, name, url, method and payload.".into());
    }
    let policy = Policy::compile(document)?;
    let proto = match text(query, "protocol") {
        "" => TCP,
        name => protocol(name).ok_or("protocol must be tcp, udp, icmp or icmpv6.")?,
    };
    let ip: Option<IpAddr> = match text(query, "address") {
        "" => None,
        address => Some(address.parse().map_err(|_| "address must be an IP address; write the site in name.")?),
    };
    let port = match query.get("port") {
        None | Some(Json::Null) => None,
        Some(value) => Some(value.as_i64().and_then(|port| u16::try_from(port).ok()).ok_or("port must be between 0 and 65535.")?),
    };
    let (url, method, name) = (text(query, "url"), text(query, "method"), text(query, "name"));
    let seen = if !url.is_empty() || !method.is_empty() {
        names::request(if method.is_empty() { "GET" } else { method }, if url.is_empty() { name } else { url })
    } else {
        let kind = match (proto, port) {
            _ if name.is_empty() => Kind::Other,
            (UDP, Some(53)) => Kind::Dns,
            (UDP, _) => Kind::Quic,
            _ => Kind::Tls,
        };
        Seen { kind, name: names::host(name), ..Seen::default() }
    };
    let has_ports = matches!(proto, TCP | UDP);
    let port = port.or(has_ports.then_some(443));
    let inbound = text(query, "direction") == "in";
    let facts = Facts { peer: text(query, "peer"), inbound, proto, ip, port: port.filter(|_| has_ports), seen: Some(&seen), payload: text(query, "payload"), is_over: true };
    Ok(policy.explain(&facts))
}

/// Which of some texts a regular expression finds.
pub fn try_regex(pattern: &str, samples: &[Json]) -> Json {
    match regex(pattern) {
        Ok(regex) => obj! { "valid" => true, "matches" => samples.iter().take(100).map(|sample| Json::Bool(regex.is_match(super::clip(sample.as_str().unwrap_or(""), 2048)))).collect::<Vec<_>>() },
        Err(error) => obj! { "valid" => false, "error" => error },
    }
}

/// Whether a device still opens the panel, which is `name` at `servers`, with other rules.
pub fn keeps_panel(policy: &Policy, peer: &str, servers: &[IpAddr], name: &str) -> bool {
    let opens = |proto: u8, ip: IpAddr| {
        let seen = Seen { kind: if proto == TCP { Kind::Tls } else { Kind::Quic }, name: Some(name.into()), ..Seen::default() };
        policy.evaluate(&Facts { peer, inbound: false, proto, ip: Some(ip), port: Some(443), seen: Some(&seen), payload: "", is_over: true }).allowed
    };
    servers.is_empty() || servers.iter().any(|ip| opens(TCP, *ip) || opens(UDP, *ip))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::Sandbox;

    fn json(text: &str) -> Json {
        Json::parse(text).unwrap()
    }

    #[test]
    fn rules_are_changed_one_by_one() {
        let _sandbox = Sandbox::new();
        let rule = || json(r#"{"id": "ads", "action": "reject", "domains": ["ads.example"]}"#);
        change(|document| add(document, rule())).unwrap();
        assert!(change(|document| add(document, rule())).is_err(), "it is there already");
        assert!(change(|document| add(document, json(r#"{"id": "bad", "action": "reject", "domain_regex": "("}"#))).is_err());
        assert_eq!(items(&document(), "rules").len(), 1, "an invalid rule changes nothing");
        let test = |query: &str| explain(&document(), &json(query)).map(|answer| text(&answer, "rule").to_string());
        assert_eq!(test(r#"{"peer": "x", "name": "www.ads.example"}"#).unwrap(), "ads");
        assert_eq!(test(r#"{"peer": "x", "url": "http://ads.example/a", "port": 80}"#).unwrap(), "ads");
        assert!(test(r#"{"address": "ads.example"}"#).is_err() && test(r#"{"port": 70000}"#).is_err());
        change(|document| set_state(document, "ads", "disabled")).unwrap();
        assert_eq!(test(r#"{"name": "ads.example"}"#).unwrap(), "default");
        change(|document| set_state(document, "ads", "deleted")).unwrap();
        assert!(change(|document| set_state(document, "ads", "active")).is_err());
        change(|document| add(document, rule())).unwrap();
        assert_eq!(items(&document(), "rules").len(), 1);
    }

    #[test]
    fn the_panel_stays_open_for_who_changes_the_rules() {
        let servers = ["10.77.0.1".parse().unwrap()];
        let keeps = |text: &str| keeps_panel(&Policy::compile(&json(text)).unwrap(), "laptop", &servers, "vpn.internal");
        assert!(keeps("{}") && keeps(r#"{"default": "drop", "rules": [{"id": "a", "action": "allow", "domains": ["vpn.internal"]}]}"#));
        assert!(!keeps(r#"{"default": "drop"}"#) && !keeps(r#"{"rules": [{"id": "a", "action": "drop", "peers": ["laptop"]}]}"#));
        assert!(keeps(r#"{"rules": [{"id": "a", "action": "drop", "proto": ["udp"]}]}"#), "one way is enough");
    }

    #[test]
    fn expressions_can_be_tried() {
        let found = try_regex(r"^ads\.", &[Json::from("ads.example"), Json::from("x.example")]);
        assert_eq!(found.dump(), r#"{"valid":true,"matches":[true,false]}"#);
        assert!(!text(&try_regex("(", &[]), "error").is_empty());
    }
}
