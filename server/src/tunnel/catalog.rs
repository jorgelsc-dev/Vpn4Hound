//! Catalog of the private network: printers, screens, shares and other services that announce themselves by mDNS on
//! the networks of the server. The resolver answers them by unicast DNS-SD under `home.arpa`, so devices of the VPN
//! find them as if they were at home. Only what the services announce is kept; nothing is sent to them.

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wsbuilder::mdns::{discover_mdns_services, MDNSService};

use crate::tunnel::dns::{Advertised, Resolver};

/// The kinds of service that are looked for.
pub const TYPES: [&str; 20] = [
    "_ipp._tcp", "_ipps._tcp", "_printer._tcp", "_pdl-datastream._tcp", "_uscan._tcp", "_scanner._tcp", "_airplay._tcp", "_raop._tcp",
    "_googlecast._tcp", "_spotify-connect._tcp", "_smb._tcp", "_afpovertcp._tcp", "_nfs._tcp", "_webdav._tcp", "_http._tcp", "_https._tcp",
    "_ssh._tcp", "_rfb._tcp", "_hap._tcp", "_daap._tcp",
];
const LISTEN: f64 = 1.5;
const ROUND: Duration = Duration::from_secs(120);

fn advertised(service: MDNSService) -> Option<Advertised> {
    let addresses: Vec<IpAddr> = service.addresses.iter().filter_map(|ip| ip.parse::<IpAddr>().ok()).filter(|ip| !ip.is_loopback()).collect();
    if addresses.is_empty() || service.port == 0 {
        return None;
    }
    let instance = service.instance_name().to_string();
    let kind = service.service_type.trim_end_matches('.').trim_end_matches(".local").to_string();
    let txt = service
        .properties
        .iter()
        .map(|(key, value)| match value {
            Some(value) => [key.as_slice(), b"=", value].concat(),
            None => key.clone(),
        })
        .collect();
    Some(Advertised { instance, kind, host: service.hostname, port: service.port, addresses, txt })
}

/// One pass over every kind of service.
pub fn browse() -> Vec<Advertised> {
    let mut found: Vec<Advertised> = Vec::new();
    for kind in TYPES {
        let Ok(services) = discover_mdns_services(&format!("{kind}.local."), LISTEN, None, "v4") else { continue };
        for service in services.into_iter().filter_map(advertised) {
            if !found.iter().any(|known| known.instance == service.instance && known.kind == service.kind) {
                found.push(service);
            }
        }
    }
    found.sort_by(|a, b| (&a.kind, &a.instance).cmp(&(&b.kind, &b.instance)));
    found
}

/// Keeps the catalog of `resolver` current until `stop` is set.
pub fn follow(resolver: Arc<Resolver>, stop: Arc<AtomicBool>) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("dns-catalog".into())
        .spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                resolver.set_catalog(browse());
                let next = Instant::now() + ROUND;
                while Instant::now() < next && !stop.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        })
        .expect("spawn the catalog")
}
