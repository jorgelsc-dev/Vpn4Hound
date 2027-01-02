//! The peer profile: the JSON a server issues and a client connects with.

use std::net::IpAddr;

use wsbuilder::Json;

use crate::contracts::unix_time;
use crate::crypto::{self, Key};
use crate::net::{is_interface_name, is_usable, split_endpoint, Cidr};

pub const REQUIRED: [&str; 6] = ["server", "server_public_key", "private_key", "address", "mtu", "iface"];
const OPTIONAL: [&str; 10] = [
    "dns", "full_tunnel", "address6", "device_id", "credential_version", "issued_at", "expires_at", "revoked", "revocation_reason", "panel",
];
/// The name of the panel in the tunnel, unless the operator chooses another. `.internal` is reserved for private networks.
pub const PANEL_NAME: &str = "vpn.internal";
/// What it was called before: profiles made then still say it.
const OLD_PANEL_NAMES: [&str; 2] = ["panel.home.arpa", "panel.vpn4hound.internal"];
pub const INVALID: &str = "Invalid peer JSON. Download a client profile from the server; never use server.json.";

/// A validated profile. No `Debug`: it holds the client's private key.
#[derive(Clone)]
pub struct Profile {
    pub server: String,
    pub host: String,
    pub port: u16,
    pub server_public_key: Key,
    pub private_key: Key,
    pub address: Cidr,
    pub address6: Option<Cidr>,
    pub mtu: u32,
    pub iface: String,
    pub dns: Vec<IpAddr>,
    pub device_id: String,
    pub credential_version: i64,
    /// The panel of the server inside the tunnel, when the server offers it.
    pub panel: Option<Panel>,
}

/// Where the panel of the server answers in the tunnel, and the authority that signs its certificate.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    /// `vpn.internal` unless the operator chose another name.
    pub name: String,
    /// Search domain of the private network, for its catalog of services (`home.arpa`).
    pub domain: String,
    /// The public certificate of the private authority, in PEM.
    pub ca: String,
}

fn is_name(name: &str) -> bool {
    let label = |label: &str| (1..=63).contains(&label.len()) && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (1..=253).contains(&name.len()) && name.split('.').all(label)
}

fn panel(value: &Json) -> Option<Panel> {
    let Json::Object(fields) = value else { return None };
    if fields.iter().any(|(name, _)| !matches!(name.as_str(), "name" | "domain" | "ca")) {
        return None;
    }
    let text = |name: &str| value.get(name).and_then(Json::as_str);
    let (name, domain, ca) = (text("name")?.to_ascii_lowercase(), text("domain").unwrap_or("home.arpa").to_ascii_lowercase(), text("ca")?);
    let certificate = wsbuilder::x509::Certificate::from_pem(ca).ok()?;
    if !is_name(&name) || !is_name(&domain) || certificate.is_ca != Some(true) || ca.len() > 16 * 1024 {
        return None;
    }
    let name = if OLD_PANEL_NAMES.contains(&name.as_str()) { PANEL_NAME.to_string() } else { name };
    Some(Panel { name, domain, ca: certificate.to_pem() })
}

fn integer(client: &Json, name: &str, default: i64, min: i64) -> Option<i64> {
    match client.get(name) {
        None => Some(default),
        Some(&Json::Int(value)) if value >= min => Some(value),
        Some(_) => None,
    }
}

pub fn validate(client: &Json) -> Result<Profile, String> {
    parse(client).ok_or_else(|| INVALID.to_string())
}

fn parse(client: &Json) -> Option<Profile> {
    let Json::Object(fields) = client else { return None };
    let known = |name: &str| REQUIRED.contains(&name) || OPTIONAL.contains(&name);
    if REQUIRED.iter().any(|name| client.get(name).is_none()) || fields.iter().any(|(name, _)| !known(name)) {
        return None;
    }
    let text = |name: &str| client.get(name).and_then(Json::as_str);
    let server = text("server")?;
    let (host, port) = split_endpoint(server)?;
    let iface = text("iface").filter(|name| is_interface_name(name))?;
    // Same /8-/30 range the server allows for its subnet; the host must be assignable inside it.
    let address = Cidr::parse(text("address")?)?;
    let (first, last) = address.bounds();
    if !address.is_ipv4() || !(8..=30).contains(&address.prefix) || address.ip == first || address.ip == last || !is_usable(address.ip) {
        return None;
    }
    let address6 = match client.get("address6") {
        None => None,
        Some(value) => {
            let address = Cidr::parse(value.as_str()?)?;
            if address.is_ipv4() || !(64..=126).contains(&address.prefix) || !is_usable(address.ip) {
                return None;
            }
            Some(address)
        }
    };
    // 9000 is the server's own limit; each packet gains DATA_OVERHEAD bytes, far below the UDP maximum.
    let Some(&Json::Int(mtu @ 576..=9000)) = client.get("mtu") else { return None };
    if client.get("full_tunnel").is_some_and(|value| value.as_bool().is_none()) {
        return None;
    }
    let private_key = crypto::unb64(text("private_key")?).ok()?;
    let server_public_key = crypto::unb64(text("server_public_key")?).ok()?;
    let device_id = crypto::device_id(&private_key);
    if client.get("device_id").is_some_and(|value| value.as_str() != Some(&device_id)) {
        return None;
    }
    let credential_version = integer(client, "credential_version", 1, 1)?;
    let issued = integer(client, "issued_at", 0, 0)?;
    let expires = integer(client, "expires_at", 0, 0)?;
    let now = unix_time();
    if issued > now + 120 || expires != 0 && (expires <= now || expires <= issued) {
        return None;
    }
    if !matches!(client.get("revoked"), None | Some(Json::Bool(false))) {
        return None;
    }
    if client.get("revocation_reason").is_some_and(|value| value.as_str().is_none()) {
        return None;
    }
    let single;
    let dns = match client.get("dns") {
        None => &[][..],
        Some(Json::Array(items)) => items,
        Some(value) => {
            single = [value.clone()];
            &single
        }
    };
    // At most 4 resolvers, as the server allows; they must be reachable through the tunnel.
    let dns: Vec<IpAddr> = dns.iter().map(|item| item.as_str()?.parse().ok().filter(|ip| is_usable(*ip))).collect::<Option<_>>()?;
    if dns.len() > 4 {
        return None;
    }
    let panel = match client.get("panel") {
        None => None,
        Some(value) => Some(panel(value)?),
    };
    Some(Profile {
        server: server.to_string(),
        host: host.to_string(),
        port,
        server_public_key,
        private_key,
        address,
        address6,
        mtu: mtu as u32,
        iface: iface.to_string(),
        dns,
        device_id,
        credential_version,
        panel,
    })
}
