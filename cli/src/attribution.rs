//! Best-effort attribution of local flows to processes, kept outside the packet hot path.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::Read;
use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use vpn4hound_common::contracts::unix_time;
use wsbuilder::crypto::hex;
use wsbuilder::hash::Sha256;
use wsbuilder::{obj, Json};

const TTL: Duration = Duration::from_secs(2);
const MAX_CACHE: usize = 1024;
const MAX_HASHED_EXECUTABLE: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Flow {
    pub src: Ipv4Addr,
    pub dst: Ipv4Addr,
    pub protocol: &'static str,
    pub src_port: u16,
    pub dst_port: u16,
}

impl Flow {
    /// First fragment or unfragmented TCP/UDP over IPv4.
    pub fn parse(packet: &[u8]) -> Option<Flow> {
        if packet.len() < 20 || packet[0] >> 4 != 4 {
            return None;
        }
        let word = |at: usize| u16::from_be_bytes([packet[at], packet[at + 1]]);
        let header = usize::from(packet[0] & 0x0f) * 4;
        let total = usize::from(word(2));
        if header < 20 || total < header || total > packet.len() || word(6) & 0x1fff != 0 || packet.len() < header + 4 {
            return None;
        }
        let protocol = match packet[9] {
            6 => "tcp",
            17 => "udp",
            _ => return None,
        };
        let address = |at: usize| Ipv4Addr::new(packet[at], packet[at + 1], packet[at + 2], packet[at + 3]);
        Some(Flow { src: address(12), dst: address(16), protocol, src_port: word(header), dst_port: word(header + 2) })
    }

    /// Stable identifier; the hashed text is part of the format older servers have stored.
    pub fn id(&self) -> String {
        let text = format!(
            "Flow(src='{}', dst='{}', protocol='{}', src_port={}, dst_port={})",
            self.src, self.dst, self.protocol, self.src_port, self.dst_port
        );
        hex(&Sha256::digest(text.as_bytes()))[..24].to_string()
    }
}

fn proc_endpoint(value: &str) -> Option<(Ipv4Addr, u16)> {
    let (address, port) = value.split_once(':')?;
    let address = u32::from_str_radix(address, 16).ok()?;
    Some((Ipv4Addr::from(address.to_ne_bytes()), u16::from_str_radix(port, 16).ok()?))
}

fn socket_inodes(flow: &Flow) -> HashSet<String> {
    let (source, target) = ((flow.src, flow.src_port), (flow.dst, flow.dst_port));
    let mut inodes = HashSet::new();
    for table in ["/proc/net/tcp", "/proc/net/udp"] {
        for line in fs::read_to_string(table).unwrap_or_default().lines().skip(1) {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() < 12 {
                continue;
            }
            let ends = (proc_endpoint(fields[1]), proc_endpoint(fields[2]));
            if ends == (Some(source), Some(target)) || ends == (Some(target), Some(source)) {
                inodes.insert(format!("socket:[{}]", fields[9]));
            }
        }
    }
    inodes
}

fn link(path: impl AsRef<Path>) -> Option<String> {
    Some(fs::read_link(path).ok()?.to_string_lossy().into_owned())
}

fn base_name(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or("");
    if name.is_empty() { "unknown".into() } else { name.into() }
}

fn executable_digest(path: &str) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_HASHED_EXECUTABLE {
        return None;
    }
    let (mut hasher, mut buffer) = (Sha256::new(), vec![0u8; 1 << 16]);
    let mut file = file.take(MAX_HASHED_EXECUTABLE);
    loop {
        match file.read(&mut buffer).ok()? {
            0 => return Some(hex(&hasher.finalize())),
            size => hasher.update(&buffer[..size]),
        }
    }
}

fn describe(process: &Path, pid: i64) -> Option<Json> {
    let executable = link(process.join("exe"))?;
    let status = fs::read_to_string(process.join("status")).ok()?;
    let uid: Option<i64> = status.lines().find_map(|l| l.strip_prefix("Uid:")?.split_whitespace().next()?.parse().ok());
    let stat = fs::read_to_string(process.join("stat")).ok()?;
    let parent: Option<i64> = stat.rsplit_once(')').and_then(|(_, rest)| rest.split_whitespace().nth(1)?.parse().ok());
    let parent_name = parent.filter(|p| *p != 0).and_then(|p| link(format!("/proc/{p}/exe"))).map(|exe| base_name(&exe));
    Some(obj! {
        "process" => base_name(&executable),
        "pid" => pid,
        "uid" => uid.map_or(Json::Null, Json::from),
        "parent_pid" => parent.map_or(Json::Null, Json::from),
        "parent_process" => parent_name.unwrap_or_else(|| "unknown".into()),
        "namespace" => link(process.join("ns/net"))?,
        "executable_sha256" => executable_digest(&executable).map_or(Json::Null, Json::from),
        "executable" => executable,
    })
}

fn process_for(inodes: &HashSet<String>) -> Json {
    let mut matches = Vec::new();
    if !inodes.is_empty() {
        for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|name| name.parse::<i64>().ok()) else { continue };
            let owns = fs::read_dir(entry.path().join("fd"))
                .is_ok_and(|fds| fds.flatten().any(|fd| link(fd.path()).is_some_and(|target| inodes.contains(&target))));
            if owns {
                matches.extend(describe(&entry.path(), pid));
            }
        }
    }
    match matches.len() {
        0 => obj! { "process" => "unknown", "confidence" => 0.0 },
        1 => {
            let mut only = matches.remove(0);
            only.set("confidence", 1.0);
            only
        }
        _ => obj! { "process" => "shared", "processes" => Json::Array(matches), "confidence" => 0.5 },
    }
}

fn lookup(flow: &Flow) -> Json {
    let mut result = obj! {
        "flow_id" => flow.id(), "src" => flow.src.to_string(), "dst" => flow.dst.to_string(),
        "protocol" => flow.protocol, "src_port" => flow.src_port, "dst_port" => flow.dst_port,
    };
    if let Json::Object(fields) = process_for(&socket_inodes(flow)) {
        for (name, value) in fields {
            result.set(&name, value);
        }
    }
    result.set("expires_at", unix_time() + TTL.as_secs() as i64);
    result
}

/// One attributed flow, ready to be sent to the server.
pub struct Attributed {
    pub flow_id: String,
    pub metadata: Json,
}

/// Bounded producer/consumer: `submit` never waits for /proc. The thread ends when this is dropped.
pub struct Worker {
    flows: SyncSender<Flow>,
    pub results: Receiver<Attributed>,
    pub dropped: Arc<AtomicU64>,
}

impl Default for Worker {
    fn default() -> Self {
        let (flows, pending) = sync_channel::<Flow>(256);
        let (results, attributed) = sync_channel(256);
        let dropped = Arc::new(AtomicU64::new(0));
        let lost = dropped.clone();
        std::thread::spawn(move || {
            let mut seen: HashMap<Flow, Instant> = HashMap::new();
            let mut order = VecDeque::new();
            for flow in pending {
                if seen.get(&flow).is_some_and(|until| *until > Instant::now()) {
                    continue; // already reported and still fresh
                }
                let metadata = lookup(&flow);
                if seen.insert(flow, Instant::now() + TTL).is_none() {
                    order.push_back(flow);
                    if order.len() > MAX_CACHE {
                        seen.remove(&order.pop_front().unwrap());
                    }
                }
                if results.try_send(Attributed { flow_id: flow.id(), metadata }).is_err() {
                    lost.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
        Worker { flows, results: attributed, dropped }
    }
}

impl Worker {
    pub fn submit(&self, packet: &[u8]) {
        if let Some(flow) = Flow::parse(packet) {
            let _ = self.flows.try_send(flow); // advisory: under load the packet matters, not its owner
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::UdpSocket;

    pub fn packet(flow: &Flow) -> Vec<u8> {
        let mut packet = vec![0u8; 28];
        packet[0] = 0x45;
        packet[3] = 28;
        packet[9] = if flow.protocol == "tcp" { 6 } else { 17 };
        packet[12..16].copy_from_slice(&flow.src.octets());
        packet[16..20].copy_from_slice(&flow.dst.octets());
        packet[20..22].copy_from_slice(&flow.src_port.to_be_bytes());
        packet[22..24].copy_from_slice(&flow.dst_port.to_be_bytes());
        packet
    }

    #[test]
    fn flows_are_parsed_and_identified_like_the_python_client() {
        let flow = Flow {
            src: Ipv4Addr::new(10, 0, 0, 2), dst: Ipv4Addr::new(1, 1, 1, 1), protocol: "tcp", src_port: 1234, dst_port: 443,
        };
        let good = packet(&flow);
        assert_eq!(Flow::parse(&good), Some(flow));
        // sha256("Flow(src='10.0.0.2', dst='1.1.1.1', protocol='tcp', src_port=1234, dst_port=443)")[:24]
        assert_eq!(flow.id(), "8dfa3850bbd0a3a8ac48a766");
        for (position, value) in [(0, 0x65), (0, 0x44), (3, 200), (7, 1), (9, 1)] {
            let mut bad = good.clone();
            bad[position] = value;
            assert_eq!(Flow::parse(&bad), None, "{position}");
        }
        assert_eq!(Flow::parse(&good[..10]), None);
    }

    #[test]
    fn a_real_socket_is_attributed_to_this_process() {
        let (a, b) = (UdpSocket::bind("127.0.0.1:0").unwrap(), UdpSocket::bind("127.0.0.1:0").unwrap());
        a.connect(b.local_addr().unwrap()).unwrap();
        let flow = Flow {
            src: Ipv4Addr::LOCALHOST, dst: Ipv4Addr::LOCALHOST, protocol: "udp",
            src_port: a.local_addr().unwrap().port(), dst_port: b.local_addr().unwrap().port(),
        };
        let worker = Worker::default();
        worker.submit(&packet(&flow));
        let found = worker.results.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(found.flow_id, flow.id());
        assert_eq!(found.metadata.get("pid"), Some(&Json::from(std::process::id())), "{}", found.metadata.dump());
    }

    #[test]
    fn an_unknown_owner_is_explicit() {
        let result = process_for(&HashSet::new());
        assert_eq!(result.get("process").unwrap().as_str(), Some("unknown"));
    }
}
