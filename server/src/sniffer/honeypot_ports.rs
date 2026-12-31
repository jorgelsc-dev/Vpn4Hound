//! Listener port sets of the honeypot: which services each port speaks, which listeners are enabled by default, and
//! which ports a custom listener may not take. Brought from Sniff4Hound.

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

pub const HTTP_TCP: &[u16] = &[
    80, 81, 82, 280, 591, 593, 631, 777, 800, 801, 808, 880, 888, 898, 981, 2082, 3000, 3001, 3128,
    3333, 5000, 5002, 5601, 5800, 5984, 5985, 7000, 7001, 7080, 7474, 7777, 8000, 8001, 8008, 8010,
    8069, 8080, 8081, 8082, 8088, 8090, 8091, 8098, 8100, 8180, 8181, 8222, 8280, 8500, 8880, 8888,
    8983, 9000, 9001, 9080, 9090, 9091, 9200, 9999, 10000, 10255, 11371, 15672, 50070, 50075,
    50090,
];
pub const HTTPS_TCP: &[u16] = &[
    443, 2083, 2376, 4443, 5001, 5986, 6443, 6984, 7002, 7443, 8443, 8501, 8834, 9043, 9443, 9444,
    10443, 10250, 12443,
];
pub const FTP: &[u16] = &[20, 21, 115, 2121];
pub const FTPS: &[u16] = &[989, 990];
pub const SMTP: &[u16] = &[25, 587, 2525];
pub const SMTPS: &[u16] = &[465];
pub const POP3: &[u16] = &[110];
pub const POP3S: &[u16] = &[995];
pub const IMAP: &[u16] = &[143];
pub const IMAPS: &[u16] = &[993];
pub const TELNET: &[u16] = &[23, 2323];
pub const SSH: &[u16] = &[22, 2222, 8022];
pub const MYSQL: &[u16] = &[3306, 3307];
pub const POSTGRES: &[u16] = &[5432, 5433];
pub const LDAP: &[u16] = &[389, 3268];
pub const LDAPS: &[u16] = &[636, 3269];
pub const REDIS: &[u16] = &[6379, 6380];
pub const MEMCACHED_TCP: &[u16] = &[11211];
pub const VNC: &[u16] = &[5900, 5901, 5902, 5903, 5904, 5905];
pub const RDP: &[u16] = &[3389, 3390];
pub const SMB: &[u16] = &[135, 139, 445];
pub const DNS_TCP: &[u16] = &[53];
pub const DNS_TLS_TCP: &[u16] = &[853];
pub const MONGODB: &[u16] = &[27017, 27018, 27019, 28017];
pub const MQTT: &[u16] = &[1883, 1884];
pub const MQTTS: &[u16] = &[8883];
pub const AMQP: &[u16] = &[5672];
pub const AMQPS: &[u16] = &[5671];
pub const RTSP: &[u16] = &[554];

const AUTH_TCP: &[u16] = &[49, 88, 464, 749];
const FILE_SHARING_TCP: &[u16] = &[111, 512, 513, 514, 515, 548, 873, 2049, 3260];
const DATABASE_TCP: &[u16] = &[1433, 1434, 1521, 1830, 2483, 2484, 3050, 50000];
const SEARCH_BIGDATA_TCP: &[u16] = &[
    7199, 9042, 9160, 9300, 50010, 50030, 50060, 50070, 50075, 50090,
];
const REMOTE_ACCESS_TCP: &[u16] = &[
    106, 199, 902, 1723, 3389, 3390, 4899, 5900, 5901, 5902, 5903, 5904, 5905, 5985, 5986, 6000,
    6001, 6002, 6129, 7070,
];
const MESSAGING_TCP: &[u16] = &[5222, 5269, 5555, 61613, 61614, 61616];
const DEVOPS_TCP: &[u16] = &[
    2181, 2375, 2376, 2379, 2380, 4789, 5000, 5001, 6443, 8009, 8089, 10050, 10051, 10250, 10255,
    11211,
];
const ICS_OT_TCP: &[u16] = &[
    102, 502, 1089, 1091, 1911, 1962, 2000, 2404, 4000, 4840, 9600, 18245, 20000, 20547, 34962,
    34963, 34964, 34980, 44818, 47808, 55000,
];
const LEGACY_TCP: &[u16] = &[
    1, 7, 9, 13, 17, 19, 37, 43, 70, 79, 101, 113, 119, 179, 264, 427, 444, 563, 646, 1080, 9100,
];
const GENERIC_TLS_TCP: &[u16] = &[853, 563, 2484];
const TLS_TCP: &[&[u16]] = &[
    HTTPS_TCP,
    FTPS,
    SMTPS,
    POP3S,
    IMAPS,
    LDAPS,
    MQTTS,
    AMQPS,
    DNS_TLS_TCP,
    GENERIC_TLS_TCP,
];

pub const DNS_UDP: &[u16] = &[53];
const DHCP_UDP: &[u16] = &[67, 68, 546, 547];
const TFTP_UDP: &[u16] = &[69];
pub const NTP_UDP: &[u16] = &[123];
const NETBIOS_UDP: &[u16] = &[137, 138];
pub const SNMP_UDP: &[u16] = &[161, 162];
const IPSEC_UDP: &[u16] = &[500, 4500, 1701];
pub const SYSLOG_UDP: &[u16] = &[514];
const RIP_UDP: &[u16] = &[520];
pub const RADIUS_UDP: &[u16] = &[1645, 1646, 1812, 1813];
const SSDP_UDP: &[u16] = &[1900];
pub const SIP_UDP: &[u16] = &[5060, 5061];
pub const MDNS_UDP: &[u16] = &[5353, 5355];
const MEMCACHED_UDP: &[u16] = &[11211];
const KERBEROS_UDP: &[u16] = &[88, 464];
const RPC_UDP: &[u16] = &[111, 135, 2049];
const VPN_UDP: &[u16] = &[1194, 51820];
const QUIC_UDP: &[u16] = &[443, 8443];
const IPMI_UDP: &[u16] = &[623];
const MSSQL_UDP: &[u16] = &[1434];
const DISCOVERY_UDP: &[u16] = &[177, 3702, 5351, 10080];
const REALTIME_UDP: &[u16] = &[3478, 5004, 5005, 9987, 27015, 27016, 27960];
const COAP_UDP: &[u16] = &[5683, 5684];
const ICS_OT_UDP: &[u16] = &[102, 502, 2222, 44818, 47808];
const OVERLAY_UDP: &[u16] = &[4789, 6081];

const DEFAULT_TCP: &[&[u16]] = &[
    HTTP_TCP,
    HTTPS_TCP,
    FTP,
    FTPS,
    SMTP,
    SMTPS,
    POP3,
    POP3S,
    IMAP,
    IMAPS,
    TELNET,
    SSH,
    MYSQL,
    POSTGRES,
    LDAP,
    LDAPS,
    REDIS,
    MEMCACHED_TCP,
    VNC,
    RDP,
    SMB,
    DNS_TCP,
    MONGODB,
    MQTT,
    MQTTS,
    AMQP,
    AMQPS,
    RTSP,
    AUTH_TCP,
    FILE_SHARING_TCP,
    DATABASE_TCP,
    SEARCH_BIGDATA_TCP,
    REMOTE_ACCESS_TCP,
    MESSAGING_TCP,
    DEVOPS_TCP,
    ICS_OT_TCP,
    LEGACY_TCP,
    GENERIC_TLS_TCP,
];
const DEFAULT_UDP: &[&[u16]] = &[
    DNS_UDP,
    DHCP_UDP,
    TFTP_UDP,
    NTP_UDP,
    NETBIOS_UDP,
    SNMP_UDP,
    IPSEC_UDP,
    SYSLOG_UDP,
    RIP_UDP,
    RADIUS_UDP,
    SSDP_UDP,
    SIP_UDP,
    MDNS_UDP,
    MEMCACHED_UDP,
    KERBEROS_UDP,
    RPC_UDP,
    VPN_UDP,
    QUIC_UDP,
    IPMI_UDP,
    MSSQL_UDP,
    DISCOVERY_UDP,
    REALTIME_UDP,
    COAP_UDP,
    ICS_OT_UDP,
    OVERLAY_UDP,
];

/// Every port up to this one gets a builtin listener (disabled unless it is
/// In the default set).
pub const EXPANDED_LISTENER_PORT_MAX: u16 = 5000;

const DENY_TCP: &[&[u16]] = &[
    SMB,
    FILE_SHARING_TCP,
    AUTH_TCP,
    DEVOPS_TCP,
    DATABASE_TCP,
    SEARCH_BIGDATA_TCP,
    REMOTE_ACCESS_TCP,
    MEMCACHED_TCP,
    REDIS,
    MONGODB,
];
const DENY_UDP: &[&[u16]] = &[
    DHCP_UDP,
    DNS_UDP,
    NTP_UDP,
    SNMP_UDP,
    RPC_UDP,
    RADIUS_UDP,
    SSDP_UDP,
    MEMCACHED_UDP,
    IPMI_UDP,
    MDNS_UDP,
];

pub fn has(set: &[u16], port: u16) -> bool {
    set.contains(&port)
}

fn union(groups: &[&[u16]]) -> BTreeSet<u16> {
    groups.iter().flat_map(|g| g.iter().copied()).collect()
}

/// Ports served over TLS.
pub fn is_tls(port: u16) -> bool {
    TLS_TCP.iter().any(|g| has(g, port))
}

struct Sets {
    default_tcp: BTreeSet<u16>,
    default_udp: BTreeSet<u16>,
    deny_tcp: BTreeSet<u16>,
    deny_udp: BTreeSet<u16>,
}

fn sets() -> &'static Sets {
    static SETS: OnceLock<Sets> = OnceLock::new();
    SETS.get_or_init(|| {
        let mut deny_tcp = union(DENY_TCP);
        let mut deny_udp = union(DENY_UDP);
        deny_tcp.extend(1..1024);
        deny_udp.extend(1..1024);
        Sets {
            default_tcp: union(DEFAULT_TCP),
            default_udp: union(DEFAULT_UDP),
            deny_tcp,
            deny_udp,
        }
    })
}

pub fn default_enabled(proto: &str) -> Option<&'static BTreeSet<u16>> {
    match proto {
        "tcp" => Some(&sets().default_tcp),
        "udp" => Some(&sets().default_udp),
        _ => None,
    }
}

/// The default set plus 1–5000, sorted.
pub fn common_ports(proto: &str) -> Vec<u16> {
    let mut all = default_enabled(proto).cloned().unwrap_or_default();
    if default_enabled(proto).is_some() {
        all.extend(1..=EXPANDED_LISTENER_PORT_MAX);
    }
    all.into_iter().collect()
}

/// Builtins may take their curated ports;
/// anything else stays off privileged and sensitive ports.
pub fn listener_port_allowed(proto: &str, port: i64, source: &str) -> bool {
    let proto = proto.trim().to_lowercase();
    let Ok(port) = u16::try_from(port) else {
        return false;
    };
    if port == 0 {
        return false;
    }
    let (defaults, deny) = match proto.as_str() {
        "tcp" => (&sets().default_tcp, &sets().deny_tcp),
        "udp" => (&sets().default_udp, &sets().deny_udp),
        _ => return false,
    };
    if source == "builtin" && defaults.contains(&port) {
        return true;
    }
    !deny.contains(&port)
}

/// Empty when allowed.
pub fn listener_port_policy_error(proto: &str, port: i64, source: &str) -> String {
    if listener_port_allowed(proto, port, source) {
        return String::new();
    }
    if port < 1024 {
        "privileged ports below 1024 require a curated builtin listener".into()
    } else {
        "port is reserved for sensitive services; use a curated builtin listener or choose a high custom port".into()
    }
}

/// `/etc/services`, first name per port and protocol (what glibc's
/// `getservbyport` answers).
fn services() -> &'static HashMap<(String, u16), String> {
    static SERVICES: OnceLock<HashMap<(String, u16), String>> = OnceLock::new();
    SERVICES.get_or_init(|| {
        std::fs::read_to_string("/etc/services")
            .map(|text| parse_services(&text))
            .unwrap_or_default()
    })
}

fn parse_services(text: &str) -> HashMap<(String, u16), String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut fields = line.split_whitespace();
        let (Some(name), Some(spec)) = (fields.next(), fields.next()) else {
            continue;
        };
        let Some((port, proto)) = spec.split_once('/') else {
            continue;
        };
        if let Ok(port) = port.parse::<u16>() {
            out.entry((proto.to_lowercase(), port))
                .or_insert_with(|| name.to_string());
        }
    }
    out
}

pub fn service_label(proto: &str, port: u16) -> String {
    let proto = proto.trim().to_lowercase();
    let label = if proto == "tcp" {
        [
            (HTTP_TCP, "HTTP web service"),
            (HTTPS_TCP, "HTTPS web service"),
            (SSH, "SSH remote shell"),
            (FTP, "FTP file transfer"),
            (FTPS, "FTP file transfer"),
            (SMTP, "SMTP mail service"),
            (SMTPS, "SMTP mail service"),
            (MYSQL, "MySQL database"),
            (POSTGRES, "PostgreSQL database"),
            (SMB, "SMB file sharing"),
            (RDP, "RDP remote desktop"),
            (ICS_OT_TCP, "Industrial/OT service"),
        ]
        .iter()
        .find(|(set, _)| has(set, port))
        .map(|(_, l)| *l)
    } else if proto == "udp" {
        [
            (DNS_UDP, "DNS service"),
            (DHCP_UDP, "DHCP service"),
            (NTP_UDP, "NTP time service"),
            (SNMP_UDP, "SNMP management"),
            (SSDP_UDP, "Discovery service"),
            (MDNS_UDP, "Discovery service"),
            (NETBIOS_UDP, "Discovery service"),
            (ICS_OT_UDP, "Industrial/OT service"),
        ]
        .iter()
        .find(|(set, _)| has(set, port))
        .map(|(_, l)| *l)
    } else {
        None
    };
    if let Some(label) = label {
        return label.into();
    }
    match services().get(&(proto.clone(), port)) {
        Some(name) => format!("{} service", name.to_uppercase()),
        None => format!("{} service {port}", proto.to_uppercase()),
    }
}

/// What a TCP listener speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TcpService {
    Http,
    Ftp,
    Smtp,
    Pop3,
    Imap,
    Telnet,
    Ssh,
    Mysql,
    Postgres,
    Redis,
    Memcached,
    Vnc,
    Mqtt,
    Amqp,
    Ldap,
    Rtsp,
    DnsTcp,
    Mongodb,
    Smb,
    Rdp,
    Generic,
}

pub fn tcp_service(port: u16) -> TcpService {
    use TcpService::*;
    let table: &[(&[&[u16]], TcpService)] = &[
        (&[HTTP_TCP, HTTPS_TCP], Http),
        (&[FTP, FTPS], Ftp),
        (&[SMTP, SMTPS], Smtp),
        (&[POP3, POP3S], Pop3),
        (&[IMAP, IMAPS], Imap),
        (&[TELNET], Telnet),
        (&[SSH], Ssh),
        (&[MYSQL], Mysql),
        (&[POSTGRES], Postgres),
        (&[REDIS], Redis),
        (&[MEMCACHED_TCP], Memcached),
        (&[VNC], Vnc),
        (&[MQTT, MQTTS], Mqtt),
        (&[AMQP, AMQPS], Amqp),
        (&[LDAP, LDAPS], Ldap),
        (&[RTSP], Rtsp),
        (&[DNS_TCP], DnsTcp),
        (&[MONGODB], Mongodb),
        (&[SMB], Smb),
        (&[RDP], Rdp),
    ];
    table
        .iter()
        .find(|(groups, _)| groups.iter().any(|g| has(g, port)))
        .map_or(Generic, |(_, s)| *s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_port_policy_holds() {
        assert!(listener_port_allowed("tcp", 22, "builtin"));
        assert!(!listener_port_allowed("tcp", 22, "custom"));
        assert!(!listener_port_allowed("tcp", 6379, "custom"));
        assert!(listener_port_allowed("tcp", 40000, "custom"));
        assert!(!listener_port_allowed("tcp", 0, "custom"));
        assert!(!listener_port_allowed("tcp", 70000, "custom"));
        assert!(!listener_port_allowed("sctp", 4000, "custom"));
        // A builtin outside the curated set follows the custom rules.
        assert!(!listener_port_allowed("tcp", 4, "builtin"));
        assert!(listener_port_allowed("udp", 4000, "builtin"));
        assert_eq!(
            listener_port_policy_error("tcp", 80, "custom"),
            "privileged ports below 1024 require a curated builtin listener"
        );
        assert!(listener_port_policy_error("tcp", 6379, "custom").starts_with("port is reserved"));
        assert_eq!(listener_port_policy_error("tcp", 40000, "custom"), "");
        assert_eq!((sets().deny_tcp.len(), sets().deny_udp.len()), (1082, 1032));
        assert_eq!(
            (
                default_enabled("tcp").unwrap().len(),
                default_enabled("udp").unwrap().len()
            ),
            (233, 57)
        );
    }

    #[test]
    fn catalog_and_dispatch() {
        let tcp = common_ports("tcp");
        assert!(tcp.len() > 5000);
        assert!(tcp.windows(2).all(|w| w[0] < w[1]));
        assert!(tcp.contains(&50090) && tcp.contains(&1));
        assert!(default_enabled("tcp").unwrap().contains(&22));
        assert!(!default_enabled("tcp").unwrap().contains(&4));
        assert!(is_tls(443) && is_tls(853) && !is_tls(80));
        assert_eq!(tcp_service(443), TcpService::Http);
        assert_eq!(tcp_service(990), TcpService::Ftp);
        assert_eq!(tcp_service(853), TcpService::Generic);
        assert_eq!(tcp_service(3389), TcpService::Rdp);
        assert_eq!(service_label("tcp", 8080), "HTTP web service");
        assert_eq!(service_label("udp", 5353), "Discovery service");
        assert_eq!(service_label("udp", 1), service_label("udp", 1));
    }

    #[test]
    fn services_file_first_name_wins() {
        let map = parse_services("ftp 21/tcp\nfsp 21/udp fspd\nalt 21/tcp # later\n# x 1/tcp\n");
        assert_eq!(
            map.get(&("tcp".into(), 21)).map(String::as_str),
            Some("ftp")
        );
        assert_eq!(
            map.get(&("udp".into(), 21)).map(String::as_str),
            Some("fsp")
        );
        assert_eq!(map.len(), 2);
    }
}
