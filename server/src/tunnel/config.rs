//! Server identity and peers, as private JSON files in the configuration directory.

use std::collections::HashSet;
use std::fs::{self, File};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};
use std::path::PathBuf;

use vpn4hound_common::contracts::unix_time;
use vpn4hound_common::crypto;
use vpn4hound_common::net::{is_interface_name, is_usable, split_endpoint, Cidr};
use vpn4hound_common::profile;
use wsbuilder::{obj, Json};

use crate::web::gate::Choice;
use crate::files::{create_private_dir, flag, home, int, items, lock_dir, only_fields, read_json, remove_if_exists, text, write_json, write_private};
use crate::Res;

pub const DEFAULT_LISTEN: &str = "0.0.0.0:51821";
pub const DEFAULT_SUBNET: &str = "10.77.0.0/24";

pub fn server_path() -> PathBuf {
    home().join("server.json")
}

pub fn load() -> Res<Json> {
    if !server_path().exists() {
        return Err(format!("There is no server in {} yet. Create it with: vpn4hound-server init", home().display()));
    }
    read_json(&server_path())
}

/// Held by every change of the server and its peers, from reading to writing: the panel and the commands run at the
/// same time, and one of them must not write back a peer that the other has just revoked.
fn lock() -> Res<File> {
    if !server_path().exists() {
        load()?; // says how to create it, without leaving a directory behind
    }
    lock_dir(&home())
}

pub fn validate_peer_name(name: &str) -> Res<&str> {
    let valid = (1..=64).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    valid.then_some(name).ok_or_else(|| "Invalid peer name: use 1-64 letters, numbers, - or _.".into())
}

/// Where the profile of a peer lives. A link must never turn it into a read or write somewhere else.
fn peer_path(name: &str) -> Res<PathBuf> {
    let folder = home().join("peers");
    let path = folder.join(format!("{}.json", validate_peer_name(name)?));
    if folder.is_symlink() || path.is_symlink() {
        return Err("Peer configuration does not allow symbolic links.".into());
    }
    Ok(path)
}

/// Host and port of the UDP listener; unlike a peer's endpoint it may be the unspecified address.
pub fn split_listen(text: &str) -> Option<(&str, u16)> {
    match text.strip_prefix("0.0.0.0:") {
        Some(port) if port.bytes().all(|b| b.is_ascii_digit()) => Some(("0.0.0.0", port.parse().ok().filter(|port| *port != 0)?)),
        Some(_) => None,
        None => split_endpoint(text),
    }
}

pub fn validate_endpoint(endpoint: &str) -> Res<&str> {
    let valid = split_endpoint(endpoint).is_some_and(|(host, _)| host != "::");
    valid.then_some(endpoint).ok_or_else(|| {
        "Use server IP/domain:UDP-port or [IPv6]:UDP-port, e.g. 192.168.1.50:51821 or [2001:db8::1]:51821. \
         No http:// or unspecified address."
            .into()
    })
}

/// The n-th address of a network.
pub fn nth(network: &Cidr, n: u32) -> IpAddr {
    match network.network() {
        IpAddr::V4(ip) => Ipv4Addr::from(u32::from(ip) + n).into(),
        IpAddr::V6(ip) => Ipv6Addr::from(u128::from(ip) + u128::from(n)).into(),
    }
}

/// A network written without host bits.
pub fn network(text: &str) -> Option<Cidr> {
    Cidr::parse(text).filter(|net| net.ip == net.network())
}

/// What happens to the profiles of existing peers, whose keys a new server identity orphans.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OldPeers {
    /// Moved with the old `server.json` to a private `backup-<time>/`.
    Backup,
    Discard,
}

pub struct Init<'a> {
    pub listen: &'a str,
    pub subnet: &'a str,
    pub subnet6: Option<&'a str>,
    pub force: bool,
    pub old_peers: Option<OldPeers>,
}

impl Default for Init<'_> {
    fn default() -> Self {
        Init { listen: DEFAULT_LISTEN, subnet: DEFAULT_SUBNET, subnet6: None, force: false, old_peers: None }
    }
}

/// Creates the server identity. Everything is validated before a key exists or a file changes.
pub fn init_server(options: &Init) -> Res<Json> {
    let path = server_path();
    if split_listen(options.listen).is_none() {
        validate_endpoint(options.listen)?;
    }
    let net = network(options.subnet).filter(|net| net.is_ipv4()).ok_or("Subnet must be IPv4 CIDR without host bits, e.g. 10.77.0.0/24.")?;
    if !(8..=30).contains(&net.prefix) {
        return Err("Subnet must be between /8 and /30 to fit the server and clients.".into());
    }
    let net6 = match options.subnet6 {
        None => None,
        Some(text) => Some(
            network(text)
                .filter(|net| !net.is_ipv4() && (64..=126).contains(&net.prefix))
                .ok_or("subnet6 must be an IPv6 CIDR between /64 and /126 without host bits, e.g. fd00:77::/64.")?,
        ),
    };
    let _lock = lock_dir(&home())?;
    if path.exists() && !options.force {
        return Err(format!("{} already exists (use --force to replace)", path.display()));
    }
    let peers = home().join("peers");
    if peers.is_symlink() {
        return Err("Peer configuration does not allow symbolic links.".into());
    }
    let profiles = fs::read_dir(&peers).map_or(0, |entries| entries.count()); // includes leftovers of a killed write
    if profiles > 0 && options.old_peers.is_none() {
        return Err(format!(
            "{profiles} existing peer file(s) contain private keys that the new server identity will not accept. Re-run init with \
             --backup (move them and the old server.json to a private backup directory) or --discard-peers (delete them)."
        ));
    }
    let (private, public) = crypto::generate_keypair();
    let mut config = obj! {
        "listen" => options.listen, "subnet" => net.to_string(), "server_ip" => nth(&net, 1).to_string(), "iface" => "vpn4h0",
        "mtu" => 1380, "private_key" => private, "public_key" => public, "peers" => Json::array(),
    };
    if let Some(net6) = net6 {
        config.set("subnet6", net6.to_string());
        config.set("server_ip6", nth(&net6, 1).to_string());
    }
    let mut backup = None;
    if profiles > 0 && options.old_peers == Some(OldPeers::Backup) {
        let folder = home().join(format!("backup-{}", stamp(crate::files::unix_now())));
        let explain = |e: std::io::Error| format!("Cannot back up the old identity: {e}");
        create_private_dir(&folder).map_err(explain)?;
        if path.exists() {
            // A copy: the old configuration stays until the new one is in place.
            write_private(&folder.join("server.json"), &fs::read(&path).map_err(explain)?).map_err(explain)?;
        }
        fs::rename(&peers, folder.join("peers")).map_err(explain)?;
        backup = Some(folder);
    }
    if let Err(error) = write_json(&path, &config) {
        if let Some(folder) = backup {
            let _ = fs::rename(folder.join("peers"), &peers);
            let _ = fs::remove_dir_all(folder);
        }
        return Err(error);
    }
    if options.old_peers == Some(OldPeers::Discard) {
        let _ = fs::remove_dir_all(&peers);
    }
    Ok(config)
}

/// `20261231T235959`, in UTC.
pub fn stamp(time: f64) -> String {
    wsbuilder::timeutil::iso_utc(time).chars().filter(|c| !matches!(c, '-' | ':')).take(15).collect()
}

pub fn find_peer<'a>(server: &'a Json, name: &str) -> Option<&'a Json> {
    items(server, "peers").iter().find(|peer| text(peer, "name") == name)
}

/// Public fields only.
pub fn list_peers() -> Res<Vec<Json>> {
    let server = load()?;
    Ok(items(&server, "peers")
        .iter()
        .map(|peer| {
            let mut row = obj! { "name" => text(peer, "name"), "ip" => text(peer, "ip") };
            if !text(peer, "ip6").is_empty() {
                row.set("ip6", text(peer, "ip6"));
            }
            if !text(peer, "panel").is_empty() {
                row.set("panel", text(peer, "panel"));
            }
            if flag(peer, "revoked") {
                row.set("revoked", true);
            }
            row
        })
        .collect())
}

fn load_profile(path: &std::path::Path) -> Res<Json> {
    let client = read_json(path)?;
    profile::validate(&client).map(|_| client)
}

/// The profile of a registered peer, checked against the server it must connect to.
pub fn export_peer(name: &str) -> Res<String> {
    let path = peer_path(name)?;
    let server = load()?;
    let peer = find_peer(&server, name).ok_or_else(|| format!("Peer {name:?} is not registered. See vpn4hound-server list-peers."))?;
    let mut client = load_profile(&path)?;
    let parsed = profile::validate(&client)?;
    let public = crypto::b64(&crypto::public_key(&parsed.private_key));
    let ip6 = parsed.address6.map(|address| address.ip.to_string()).unwrap_or_default();
    if crypto::b64(&parsed.server_public_key) != text(&server, "public_key")
        || public != text(peer, "public_key")
        || parsed.address.ip.to_string() != text(peer, "ip")
        || ip6 != text(peer, "ip6")
    {
        return Err("Peer file does not match this VPN server.".into());
    }
    client.set("full_tunnel", true);
    if client.get("dns").is_none() {
        // The private DNS may be newer than the profile.
        if let Some(dns) = default_dns(&server) {
            client.set("dns", dns);
        }
    }
    if client.get("panel").is_some() {
        // So may be the name of the panel. Profiles without one are of clients that do not know the field.
        if let Some(panel) = panel_for_profiles() {
            client.set("panel", panel);
        }
    }
    Ok(client.dump_indent(2) + "\n")
}

/// The DNS of a profile that does not choose its own: the one of the operator, or the private DNS when it is on, which
/// answers the panel, the devices and the catalog.
fn default_dns(server: &Json) -> Option<Json> {
    if let Some(dns) = server.get("client_dns").filter(|dns| dns.truthy()) {
        return Some(dns.clone());
    }
    let own = [text(server, "server_ip"), text(server, "server_ip6")];
    let own = || own.iter().filter(|ip| !ip.is_empty()).map(|ip| Json::from(*ip)).collect::<Vec<_>>();
    crate::tunnel::dns::Zone::load().is_ok_and(|zone| zone.enabled).then(|| own().into())
}

/// Registers a device and writes its profile, the only place its private key is kept.
pub fn add_peer(name: &str, endpoint: &str) -> Res<Json> {
    let path = peer_path(name)?;
    validate_endpoint(endpoint)?;
    let _lock = lock()?;
    let mut server = load()?;
    if find_peer(&server, name).is_some() {
        return Err(format!("Peer {name:?} already exists."));
    }
    let free = |subnet: &str, own: &str, field: &str| -> Res<Option<(IpAddr, u8)>> {
        let Some(net) = network(subnet) else { return Ok(None) };
        let used: HashSet<IpAddr> = items(&server, "peers").iter().map(|peer| text(peer, field)).chain([own]).filter_map(|ip| ip.parse().ok()).collect();
        let last = net.bounds().1;
        let ip = (1..).map(|n| nth(&net, n)).take_while(|ip| *ip < last).find(|ip| !used.contains(ip));
        ip.map(|ip| Some((ip, net.prefix))).ok_or_else(|| "The VPN subnet has no free address left.".into())
    };
    let (ip, prefix) = free(text(&server, "subnet"), text(&server, "server_ip"), "ip")?.ok_or("Invalid server subnet.")?;
    let v6 = free(text(&server, "subnet6"), text(&server, "server_ip6"), "ip6")?;
    let (private, public) = crypto::generate_keypair();
    let device = crypto::device_id_of_public(&crypto::unb64(&public)?);
    let issued = unix_time();
    let mut client = obj! {
        "server" => endpoint, "server_public_key" => text(&server, "public_key"), "private_key" => private,
        "address" => format!("{ip}/{prefix}"), "mtu" => int(&server, "mtu", 1380), "full_tunnel" => true, "iface" => "vpn4h1",
        "device_id" => device.as_str(), "credential_version" => 1, "issued_at" => issued, "expires_at" => 0,
    };
    let mut peer = obj! {
        "name" => name, "public_key" => public, "ip" => ip.to_string(), "device_id" => device, "credential_version" => 1,
        "issued_at" => issued, "expires_at" => 0, "revoked" => false,
    };
    if let Some((ip6, prefix6)) = v6 {
        client.set("address6", format!("{ip6}/{prefix6}"));
        peer.set("ip6", ip6.to_string());
    }
    if let Some(dns) = default_dns(&server) {
        client.set("dns", dns);
    }
    if let Some(panel) = panel_for_profiles() {
        client.set("panel", panel);
    }
    profile::validate(&client)?;
    edit_peers(&mut server, |peers| peers.push(peer));
    // Profile first: a crash in between leaves an unregistered, harmless file that the next add replaces.
    write_json(&path, &client)?;
    write_json(&server_path(), &server).inspect_err(|_| drop(remove_if_exists(&path)))?;
    Ok(client)
}

/// What a profile says about the panel in the tunnel; `None` when the operator turned it off (`"panel": ""` in
/// `dns.json`) or its authority cannot be created.
pub fn panel_for_profiles() -> Option<Json> {
    let zone = crate::tunnel::dns::Zone::load().ok()?;
    let name = zone.panel_name()?.to_string();
    let domain = zone.zones().first().cloned().unwrap_or_else(|| "home.arpa".into());
    match crate::panel_tls::ca_pem() {
        Ok(ca) => Some(obj! { "name" => name, "domain" => domain, "ca" => ca }),
        Err(error) => {
            eprintln!("The profile has no panel: {error}");
            None
        }
    }
}

/// Changes the address of the server or the DNS in the profile of a peer; its keys stay the same.
pub fn edit_profile(name: &str, endpoint: Option<&str>, dns: Option<&Json>) -> Res<()> {
    let _lock = lock()?;
    let mut client = Json::parse(&export_peer(name)?).map_err(|_| "Invalid peer file.")?;
    if let Some(endpoint) = endpoint {
        client.set("server", validate_endpoint(endpoint)?);
    }
    if let Some(dns) = dns {
        client.set("dns", dns.clone());
    }
    profile::validate(&client)?;
    write_json(&peer_path(name)?, &client)
}

/// Applies the fields of `changes` to `server.json`. The server must be stopped, except for `isolate` and
/// `interfaces`, which a running server reads again.
pub fn edit_server(changes: &Json) -> Res<()> {
    let known = ["listen", "subnet", "iface", "mtu", "client_dns", "isolate", "interfaces"];
    let Json::Object(fields) = changes else { return Err("Send an object.".into()) };
    if !only_fields(changes, &known) {
        return Err(format!("Only these can be changed: {}.", known.join(", ")));
    }
    let _lock = lock()?;
    let mut server = load()?;
    let old_subnet = text(&server, "subnet").to_string();
    for (name, value) in fields {
        // The interfaces that may reach the listener: "all" or names.
        let value = if name == "interfaces" { Choice::parse(value)?.to_json() } else { value.clone() };
        server.set(name, value);
    }
    let listen = text(&server, "listen");
    if split_listen(listen).is_none() {
        validate_endpoint(listen)?;
    }
    let net = network(text(&server, "subnet")).filter(|net| net.is_ipv4() && (8..=30).contains(&net.prefix));
    let net = net.ok_or("Subnet must be an IPv4 CIDR between /8 and /30 without host bits, e.g. 10.77.0.0/24.")?;
    if text(&server, "subnet") != old_subnet && !items(&server, "peers").is_empty() {
        return Err("Remove the peers before changing the subnet.".into());
    }
    if !is_interface_name(text(&server, "iface")) {
        return Err("Invalid interface name: use 1-15 letters, numbers, dots, - or _.".into());
    }
    if !server.get("mtu").and_then(Json::as_i64).is_some_and(|mtu| (576..=9000).contains(&mtu)) {
        return Err("MTU must be an integer between 576 and 9000.".into());
    }
    if !matches!(server.get("isolate"), None | Some(Json::Bool(_))) {
        return Err("isolate must be true or false.".into());
    }
    if let Some(dns) = server.get("client_dns") {
        let is_usable = |item: &Json| item.as_str().and_then(|text| text.parse().ok()).is_some_and(is_usable);
        if !dns.as_array().is_some_and(|list| list.len() <= 4 && list.iter().all(is_usable)) {
            return Err("DNS must be a list of up to four IP addresses that are reachable through the tunnel.".into());
        }
    }
    server.set("server_ip", nth(&net, 1).to_string());
    write_json(&server_path(), &server)
}

/// Whether devices reach only the Internet. A running server applies it in seconds.
pub fn isolate(is_on: bool) -> Res<()> {
    edit_server(&obj! { "isolate" => is_on })
}

fn edit_peers(server: &mut Json, change: impl FnOnce(&mut Vec<Json>)) {
    let mut peers = items(server, "peers").to_vec();
    change(&mut peers);
    server.set("peers", Json::Array(peers));
}

/// Applies `change` to one registered peer and returns the new server configuration, for a caller that holds the lock.
fn edit_peer(name: &str, change: impl FnOnce(&mut Json)) -> Res<Json> {
    let mut server = load()?;
    find_peer(&server, name).ok_or_else(|| format!("Peer {name:?} is not registered."))?;
    edit_peers(&mut server, |peers| {
        if let Some(peer) = peers.iter_mut().find(|peer| text(peer, "name") == name) {
            change(peer);
        }
    });
    Ok(server)
}

/// Removes the registration first, which is what authorizes; repeating it cleans up a leftover profile.
pub fn remove_peer(name: &str) -> Res<()> {
    let path = peer_path(name)?;
    let _lock = lock()?;
    let original = load()?;
    let mut server = original.clone();
    edit_peers(&mut server, |peers| peers.retain(|peer| text(peer, "name") != name));
    write_json(&server_path(), &server)?;
    remove_if_exists(&path).map_err(|e| {
        let _ = write_json(&server_path(), &original);
        format!("Cannot delete {}: {e}", path.display())
    })
}

/// Lets a peer use the panel in the tunnel without signing in, with `role`, or takes that away with `off`. Its profile
/// gets the current name and authority of the panel, so the device can open it.
pub fn set_panel_access(name: &str, role: &str) -> Res<()> {
    const ROLES: [&str; 4] = ["admin", "operator", "analyst", "auditor"];
    if role != "off" && !ROLES.contains(&role) {
        return Err(format!("The panel access must be off or a role: {}.", ROLES.join(", ")));
    }
    let _lock = lock()?;
    let server = edit_peer(name, |peer| {
        if role == "off" {
            if let Json::Object(fields) = peer {
                fields.retain(|(field, _)| field != "panel");
            }
        } else {
            peer.set("panel", role);
        }
    })?;
    refresh_panel(name)?;
    write_json(&server_path(), &server)
}

/// Writes the current panel block into the profile of a peer. The caller holds the lock.
fn refresh_panel(name: &str) -> Res<()> {
    let mut client = Json::parse(&export_peer(name)?).map_err(|_| "Invalid peer file.")?;
    match panel_for_profiles() {
        Some(panel) => drop(client.set("panel", panel)),
        None => {
            if let Json::Object(fields) = &mut client {
                fields.retain(|(field, _)| field != "panel");
            }
        }
    }
    profile::validate(&client)?;
    write_json(&peer_path(name)?, &client)
}

/// Disables a credential but keeps its record and profile.
pub fn revoke_peer(name: &str, reason: &str) -> Res<()> {
    if !(1..=200).contains(&reason.chars().count()) {
        return Err("Revocation reason must contain 1-200 characters.".into());
    }
    let _lock = lock()?;
    let server = edit_peer(name, |peer| {
        peer.set("revoked", true);
        peer.set("revocation_reason", reason);
    })?;
    write_json(&server_path(), &server)
}

/// Issues a new key; the previous one keeps working for `grace` seconds.
pub fn rotate_peer(name: &str, grace: i64) -> Res<Json> {
    if !(60..=86400).contains(&grace) {
        return Err("Rotation grace must be between 60 and 86400 seconds.".into());
    }
    let path = peer_path(name)?;
    let _lock = lock()?;
    let old = load_profile(&path)?;
    let now = unix_time();
    let (private, public) = crypto::generate_keypair();
    let device = crypto::device_id_of_public(&crypto::unb64(&public)?);
    let mut client = old.clone();
    let server = edit_peer(name, |peer| {
        let version = int(peer, "credential_version", 1) + 1;
        let mut previous = items(peer, "previous_public_keys").to_vec();
        previous.push(text(peer, "public_key").into());
        previous.drain(..previous.len().saturating_sub(2));
        for target in [&mut *peer, &mut client] {
            target.set("device_id", device.as_str());
            target.set("credential_version", version);
            target.set("issued_at", now);
            target.set("revoked", false);
            target.set("revocation_reason", "");
        }
        peer.set("public_key", public.as_str());
        peer.set("previous_public_keys", Json::Array(previous));
        peer.set("previous_expires_at", now + grace);
        client.set("private_key", private.as_str());
    })?;
    write_json(&path, &client)?;
    write_json(&server_path(), &server).inspect_err(|_| drop(write_json(&path, &old)))?;
    Ok(client)
}

/// A guess of the address clients can use, without sending any packet.
pub fn endpoint_suggestion(server: &Json) -> Json {
    let (host, port) = split_listen(text(server, "listen")).unwrap_or(("0.0.0.0", 51821));
    let (mut host, mut source) = (host.to_string(), "listen");
    if host == "0.0.0.0" || host == "::" {
        source = "lan";
        // Connecting a UDP socket only asks the kernel which local address it would use.
        let local = UdpSocket::bind("0.0.0.0:0").and_then(|probe| probe.connect("192.0.2.1:9").and_then(|()| probe.local_addr()));
        host = local.map(|address| address.ip()).ok().filter(|ip| !ip.is_loopback() && !ip.is_unspecified()).map_or(String::new(), |ip| ip.to_string());
    }
    obj! { "suggestedHost" => host, "suggestedPort" => i64::from(port), "addressSource" => source }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{mode, Sandbox};

    fn server_with_peer() -> (Sandbox, Vec<u8>, Vec<u8>) {
        let sandbox = Sandbox::new();
        init_server(&Init::default()).unwrap();
        add_peer("phone", "vpn.example.com:51821").unwrap();
        let read = |name: &str| fs::read(sandbox.home().join(name)).unwrap();
        let files = (read("server.json"), read("peers/phone.json"));
        (sandbox, files.0, files.1)
    }

    #[test]
    fn changes_at_the_same_time_are_all_kept() {
        let _sandbox = Sandbox::new();
        init_server(&Init::default()).unwrap();
        for name in ["lost", "old"] {
            add_peer(name, "vpn.example.com:1").unwrap();
        }
        std::thread::scope(|scope| {
            for n in 0..12 {
                scope.spawn(move || add_peer(&format!("p{n}"), "vpn.example.com:1").unwrap());
            }
            scope.spawn(|| revoke_peer("lost", "stolen").unwrap());
            scope.spawn(|| remove_peer("old").unwrap());
            scope.spawn(|| isolate(true).unwrap());
        });
        let server = load().unwrap();
        let addresses: HashSet<&str> = items(&server, "peers").iter().map(|peer| text(peer, "ip")).collect();
        assert_eq!((addresses.len(), find_peer(&server, "old").is_none(), flag(&server, "isolate")), (13, true, true));
        let listed = list_peers().unwrap();
        let revoked: Vec<&str> = listed.iter().filter(|peer| flag(peer, "revoked")).map(|peer| text(peer, "name")).collect();
        assert_eq!(revoked, ["lost"]);
    }

    #[test]
    fn a_profile_learns_the_private_dns_when_it_is_downloaded() {
        let (_sandbox, ..) = server_with_peer();
        let dns = || Json::parse(&export_peer("phone").unwrap()).unwrap().get("dns").map(Json::dump);
        assert_eq!(dns().unwrap(), r#"["10.77.0.1"]"#, "it is on by default");
        // A profile made when it was off.
        let path = home().join("peers/phone.json");
        let old = Json::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Json::Object(fields) = old else { panic!("a profile is an object") };
        write_json(&path, &Json::Object(fields.into_iter().filter(|(name, _)| name != "dns").collect())).unwrap();
        assert_eq!(dns().unwrap(), r#"["10.77.0.1"]"#);
        write_json(&home().join("dns.json"), &obj! { "enabled" => false }).unwrap();
        assert_eq!(dns(), None);
        write_json(&home().join("dns.json"), &obj! { "panel" => "other.internal" }).unwrap();
        let profile = Json::parse(&export_peer("phone").unwrap()).unwrap();
        assert_eq!(text(profile.get("panel").unwrap(), "name"), "other.internal", "so is a new name of the panel");
        edit_profile("phone", None, Some(&Json::parse(r#"["9.9.9.9"]"#).unwrap())).unwrap();
        assert_eq!(dns().unwrap(), r#"["9.9.9.9"]"#, "a choice of the operator stays");
    }

    fn force(old_peers: Option<OldPeers>) -> Init<'static> {
        Init { force: true, old_peers, ..Default::default() }
    }

    #[test]
    fn init_validates_before_writing() {
        let _sandbox = Sandbox::new();
        for (listen, subnet) in [
            ("not-an-endpoint", DEFAULT_SUBNET), ("0.0.0.0:0", DEFAULT_SUBNET), ("0.0.0.0:70000", DEFAULT_SUBNET), (DEFAULT_LISTEN, "fd00::/64"),
            (DEFAULT_LISTEN, "10.77.0.1/24"), (DEFAULT_LISTEN, "10.77.0.0/31"), (DEFAULT_LISTEN, "0.0.0.0/0"),
        ] {
            assert!(init_server(&Init { listen, subnet, ..Default::default() }).is_err(), "{listen} {subnet}");
            assert!(!server_path().exists());
        }
        let server = init_server(&Init { listen: "[::]:51821", subnet6: Some("fd00:77::/64"), ..Default::default() }).unwrap();
        assert_eq!((text(&server, "listen"), text(&server, "server_ip6")), ("[::]:51821", "fd00:77::1"));
        assert!(validate_endpoint("[::]:51821").is_err() && validate_endpoint("2001:db8::10:51821").is_err());
        assert!(init_server(&Init::default()).unwrap_err().contains("already exists"));
        let client = add_peer("phone", "[2001:db8::1]:51821").unwrap();
        assert_eq!((text(&client, "address"), text(&client, "address6")), ("10.77.0.2/24", "fd00:77::2/64"));
        assert_eq!(list_peers().unwrap()[0].dump(), r#"{"name":"phone","ip":"10.77.0.2","ip6":"fd00:77::2"}"#);
        export_peer("phone").unwrap();
    }

    #[test]
    fn replacing_the_identity_needs_a_decision_about_old_peers() {
        let (sandbox, server, profile) = server_with_peer();
        assert!(init_server(&force(None)).unwrap_err().contains("--backup"));
        assert_eq!(fs::read(server_path()).unwrap(), server);
        init_server(&force(Some(OldPeers::Backup))).unwrap();
        let backup = fs::read_dir(sandbox.home()).unwrap().map(|e| e.unwrap().path()).find(|p| p.to_string_lossy().contains("backup-")).unwrap();
        assert_eq!(mode(&backup), 0o700);
        assert_eq!((fs::read(backup.join("server.json")).unwrap(), fs::read(backup.join("peers/phone.json")).unwrap()), (server, profile));
        assert!(!sandbox.home().join("peers").exists() && list_peers().unwrap().is_empty());
        add_peer("phone", "vpn.example.com:51821").unwrap();
        fs::write(sandbox.home().join("peers/.phone.json.crashed"), "{}").unwrap();
        init_server(&force(Some(OldPeers::Discard))).unwrap();
        assert!(!sandbox.home().join("peers").exists());
    }

    #[test]
    fn peers_are_private_unique_and_exportable() {
        let (sandbox, _, _) = server_with_peer();
        let path = sandbox.home().join("peers/phone.json");
        assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
        assert!(add_peer("phone", "vpn.example.com:51821").unwrap_err().contains("already exists"));
        assert!(add_peer("x", "http://vpn").is_err() && add_peer("../x", "h:1").is_err());
        let exported = Json::parse(&export_peer("phone").unwrap()).unwrap();
        assert_eq!(text(&exported, "address"), "10.77.0.2/24");
        assert!(export_peer("nobody").unwrap_err().contains("not registered"));
        let mut other = exported;
        other.set("address", "10.77.0.9/24");
        write_json(&path, &other).unwrap();
        assert!(export_peer("phone").unwrap_err().contains("does not match"));
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(server_path(), &path).unwrap();
        assert!(export_peer("phone").unwrap_err().contains("symbolic"));
    }

    #[test]
    fn settings_are_validated_and_keep_the_keys() {
        let (_sandbox, _, _) = server_with_peer();
        let before = load().unwrap();
        for bad in [
            r#"{"private_key": "x"}"#, r#"{"listen": "x"}"#, r#"{"subnet": "10.78.0.0/24"}"#, r#"{"iface": "a/b"}"#, r#"{"mtu": 100}"#, r#"{"mtu": "1380"}"#,
            r#"{"client_dns": ["127.0.0.1"]}"#, r#"{"client_dns": "1.1.1.1"}"#, r#"{"subnet": 1}"#, "[]",
        ] {
            assert!(edit_server(&Json::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert_eq!(load().unwrap(), before);
        edit_server(&obj! { "mtu" => 1300, "listen" => "0.0.0.0:5000", "client_dns" => vec![Json::from("9.9.9.9")] }).unwrap();
        let after = load().unwrap();
        assert_eq!((int(&after, "mtu", 0), text(&after, "private_key")), (1300, text(&before, "private_key")));
        edit_profile("phone", Some("other.example:1"), Some(&Json::parse(r#"["1.1.1.1"]"#).unwrap())).unwrap();
        let profile = Json::parse(&export_peer("phone").unwrap()).unwrap();
        assert_eq!((text(&profile, "server"), items(&profile, "dns").len()), ("other.example:1", 1));
        assert!(edit_profile("phone", None, Some(&Json::parse(r#"["127.0.0.1"]"#).unwrap())).is_err() && edit_profile("x", None, None).is_err());
        remove_peer("phone").unwrap();
        edit_server(&obj! { "subnet" => "10.78.0.0/16" }).unwrap();
        assert_eq!(text(&load().unwrap(), "server_ip"), "10.78.0.1");
    }

    #[test]
    fn a_failed_write_leaves_nothing_half_done() {
        let (sandbox, server, _) = server_with_peer();
        let profile = sandbox.home().join("peers/laptop.json");
        fs::create_dir_all(profile.join("in-the-way")).unwrap(); // the rename onto it fails
        assert!(add_peer("laptop", "vpn.example.com:51821").is_err());
        assert_eq!(fs::read(server_path()).unwrap(), server);
        let path = sandbox.home().join("peers/phone.json");
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap(); // cannot be unlinked
        assert!(remove_peer("phone").is_err());
        assert_eq!(list_peers().unwrap().len(), 1); // still registered
        fs::remove_dir(&path).unwrap();
        fs::write(&path, "{}").unwrap();
        remove_peer("phone").unwrap();
        remove_peer("phone").unwrap();
        assert!(!path.exists() && list_peers().unwrap().is_empty());
    }

    #[test]
    fn revoke_and_rotate() {
        let (_sandbox, _, _) = server_with_peer();
        let before = find_peer(&load().unwrap(), "phone").unwrap().clone();
        revoke_peer("phone", "lost device").unwrap();
        let server = load().unwrap();
        let peer = find_peer(&server, "phone").unwrap();
        assert_eq!((peer.get("revoked"), text(peer, "revocation_reason")), (Some(&Json::Bool(true)), "lost device"));
        assert!(revoke_peer("nobody", "x").is_err() && revoke_peer("phone", "").is_err() && rotate_peer("phone", 5).is_err());
        rotate_peer("phone", 60).unwrap();
        let server = load().unwrap();
        let peer = find_peer(&server, "phone").unwrap();
        assert_ne!(text(peer, "public_key"), text(&before, "public_key"));
        assert_eq!(items(peer, "previous_public_keys"), [Json::from(text(&before, "public_key"))]);
        assert_eq!((int(peer, "credential_version", 0), peer.get("revoked")), (2, Some(&Json::Bool(false))));
        export_peer("phone").unwrap();
    }

    #[test]
    fn a_full_subnet_is_reported() {
        let _sandbox = Sandbox::new();
        init_server(&Init { subnet: "10.9.0.0/30", ..Default::default() }).unwrap();
        add_peer("one", "h:1").unwrap();
        assert!(add_peer("two", "h:1").unwrap_err().contains("no free address"));
    }

    #[test]
    fn endpoint_hint_uses_the_listener() {
        let hint = endpoint_suggestion(&obj! { "listen" => "192.0.2.7:4000" });
        assert_eq!((text(&hint, "suggestedHost"), int(&hint, "suggestedPort", 0)), ("192.0.2.7", 4000));
        assert_eq!(text(&endpoint_suggestion(&Json::object()), "addressSource"), "lan");
    }
}
