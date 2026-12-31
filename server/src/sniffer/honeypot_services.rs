//! What each decoy service of the honeypot says: banners, the few commands each one answers, and the UDP replies.
//! Nothing here touches the disk; [`super::honeypot`] records what a session saw. Brought from Sniff4Hound.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use wsbuilder::timeutil::{http_date, now_unix};
use wsbuilder::tls::TlsStream;

use super::honeypot_ports::{
    self as ports, has, service_label, tcp_service, TcpService, DNS_UDP, MDNS_UDP, NTP_UDP,
    RADIUS_UDP, SIP_UDP, SNMP_UDP, SYSLOG_UDP,
};

pub const READ_TIMEOUT: Duration = Duration::from_secs(6);
pub const MAX_PACKET_SIZE: usize = 4096;
const MAX_HTTP_REQUEST_SIZE: usize = 16384;
const MAX_COMMAND_ROUNDS: usize = 20;
/// Most a session keeps of what the client sent.
const MAX_SESSION_BYTES: usize = 64 * 1024;
/// Placeholder stored when a client sent nothing.
pub const NO_DATA: &[u8] = b"(no data)";

const FAVICON_ICO: &[u8] = &[
    0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x01, 0x01, 0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x30, 0x00,
    0x00, 0x00, 0x16, 0x00, 0x00, 0x00, 0x28, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x13, 0x0B,
    0x00, 0x00, 0x13, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

fn tcp_banner(port: u16) -> Option<&'static [u8]> {
    Some(match port {
        21 | 990 | 2121 => b"220 ProFTPD 1.3.5 Server ready\r\n",
        22 => b"SSH-2.0-OpenSSH_8.2p1 Ubuntu-4ubuntu0.3\r\n",
        23 => b"Debian GNU/Linux 12 ttyS0\r\nlogin: ",
        25 | 587 => b"220 mx01.local ESMTP Postfix\r\n",
        53 => b"DNS service ready\r\n",
        110 | 995 => b"+OK Dovecot ready.\r\n",
        139 => b"\x00\x00\x00\x85\xffSMBr\x00\x00\x00\x00\x18\x01\x28\x00",
        143 | 993 => {
            b"* OK [CAPABILITY IMAP4rev1 LITERAL+ SASL-IR IDLE AUTH=PLAIN] Dovecot ready.\r\n"
        }
        389 => b"LDAP service ready\r\n",
        445 => b"\x00\x00\x00\x90\xffSMBr\x00\x00\x00\x00\x18\x53\xc8",
        554 => b"RTSP/1.0 200 OK\r\nServer: Live555 Streaming Media v2018.08.28\r\n\r\n",
        2049 => b"NFS service ready\r\n",
        3306 => b"\x19\x00\x00\x00\x0a8.0.30-0ubuntu0.20.04.2\x00\x01\x00\x00\x00abcdefgh\x00",
        3389 => b"\x03\x00\x00\x13\x0e\xd0\x00\x00\x124\x00\x02\x00\x08\x00\x02\x00\x00\x00",
        5432 => b"PostgreSQL 13.0\r\n",
        5671 | 5672 => b"AMQP\x00\x00\x09\x01",
        5900 => b"RFB 003.008\n",
        6379 => b"-NOAUTH Authentication required.\r\n",
        8000 | 9443 => b"HTTP/1.1 200 OK\r\nServer: nginx/1.18.0\r\n\r\n",
        8080 => b"HTTP/1.1 200 OK\r\nServer: Apache/2.4.46 (Ubuntu)\r\n\r\n",
        8888 => b"HTTP/1.1 200 OK\r\nServer: Caddy/2.7.0\r\n\r\n",
        9200 => b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n",
        11211 => b"STAT pid 2134\r\nEND\r\n",
        27017 => {
            b"It looks like you are trying to access MongoDB over HTTP on the native driver port.\n"
        }
        _ => return None,
    })
}

/// A client connection, plain or TLS.
pub trait Wire: Read + Write {
    fn set_timeout(&self, timeout: Duration);
}

impl Wire for TcpStream {
    fn set_timeout(&self, timeout: Duration) {
        let _ = self.set_read_timeout(Some(timeout));
    }
}

impl Wire for TlsStream {
    fn set_timeout(&self, timeout: Duration) {
        let _ = self.set_read_timeout(Some(timeout));
    }
}

/// Reads with a per-read timeout and an overall deadline, so a
/// client trickling one byte at a time cannot hold a slot for long.
pub struct Conn<'a, W: Wire> {
    wire: &'a mut W,
    pending: Vec<u8>,
    deadline: Instant,
    closed: bool,
}

impl<'a, W: Wire> Conn<'a, W> {
    pub fn new(wire: &'a mut W, budget: Duration) -> Conn<'a, W> {
        Conn {
            wire,
            pending: Vec::new(),
            deadline: Instant::now() + budget,
            closed: false,
        }
    }

    pub fn send(&mut self, bytes: &[u8]) {
        if self.wire.write_all(bytes).is_err() {
            self.closed = true;
        }
        let _ = self.wire.flush();
    }

    fn fill(&mut self) -> bool {
        if self.closed {
            return false;
        }
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.closed = true;
            return false;
        }
        self.wire.set_timeout(left.min(READ_TIMEOUT));
        let mut buf = [0u8; MAX_PACKET_SIZE];
        match self.wire.read(&mut buf) {
            Ok(0) | Err(_) => {
                self.closed = true;
                false
            }
            Ok(n) => {
                self.pending.extend_from_slice(&buf[..n]);
                true
            }
        }
    }

    /// One read; empty on timeout or close.
    pub fn recv(&mut self) -> Vec<u8> {
        if self.pending.is_empty() && !self.fill() {
            return Vec::new();
        }
        let n = self.pending.len().min(MAX_PACKET_SIZE);
        self.pending.drain(..n).collect()
    }

    /// Up to and including `\n`.
    pub fn recv_line(&mut self) -> Vec<u8> {
        loop {
            if let Some(i) = self.pending.iter().position(|b| *b == b'\n') {
                let end = (i + 1).min(MAX_PACKET_SIZE);
                return self.pending.drain(..end).collect();
            }
            if self.pending.len() >= MAX_PACKET_SIZE {
                return self.pending.drain(..MAX_PACKET_SIZE).collect();
            }
            if !self.fill() {
                return std::mem::take(&mut self.pending);
            }
        }
    }

    /// Until the end of the headers.
    pub fn read_http_request(&mut self) -> Vec<u8> {
        while !contains(&self.pending, b"\r\n\r\n")
            && self.pending.len() < MAX_HTTP_REQUEST_SIZE
            && self.fill()
        {}
        let n = self.pending.len().min(MAX_HTTP_REQUEST_SIZE);
        self.pending.drain(..n).collect()
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn contains_upper(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle))
}

fn line_text(data: &[u8]) -> String {
    String::from_utf8_lossy(data).trim().to_string()
}

fn first_word_upper(data: &[u8]) -> String {
    line_text(data)
        .split(' ')
        .next()
        .unwrap_or("")
        .to_uppercase()
}

/// A DNS question read from a query.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub domain: String,
    pub qtype: u16,
    pub qclass: u16,
    name_offset: usize,
    wire: Vec<u8>,
}

/// What one session left behind.
#[derive(Debug, Default)]
pub struct Session {
    pub data: Vec<u8>,
    pub banner: String,
    pub summary: String,
    pub dns: Vec<Question>,
    pub dns_response_ip: String,
}

impl Session {
    fn new(data: Vec<u8>, banner: &str, summary: &str) -> Session {
        Session {
            data,
            banner: banner.into(),
            summary: summary.into(),
            ..Session::default()
        }
    }
}

fn keep(buffer: &mut Vec<u8>, chunk: &[u8]) {
    let room = MAX_SESSION_BYTES.saturating_sub(buffer.len());
    buffer.extend_from_slice(&chunk[..chunk.len().min(room)]);
}

/// Runs the decoy for `port`; `local_ip` answers DNS questions.
pub fn serve_tcp<W: Wire>(conn: &mut Conn<'_, W>, port: u16, tls: bool, local_ip: &str) -> Session {
    match tcp_service(port) {
        TcpService::Http => http(conn, tls),
        TcpService::Ftp => ftp(conn, port),
        TcpService::Smtp => smtp(conn, port),
        TcpService::Pop3 => pop3(conn, port),
        TcpService::Imap => imap(conn, port),
        TcpService::Telnet => telnet(conn, port),
        TcpService::Ssh => single_exchange(
            conn,
            tcp_banner(port).unwrap_or(b"SSH-2.0-OpenSSH_8.2p1 Ubuntu-4ubuntu0.3\r\n"),
            None,
            "SSH banner",
            "SSH handshake",
        ),
        TcpService::Mysql => mysql(conn),
        TcpService::Postgres => postgres(conn),
        TcpService::Redis => redis(conn, port),
        TcpService::Memcached => memcached(conn),
        TcpService::Vnc => single_exchange(
            conn,
            tcp_banner(port).unwrap_or(b"RFB 003.008\n"),
            Some(b"\x01\x01"),
            "VNC banner",
            "VNC handshake",
        ),
        TcpService::Mqtt => mqtt(conn),
        TcpService::Amqp => single_exchange(
            conn,
            tcp_banner(port).unwrap_or(b"AMQP\x00\x00\x09\x01"),
            Some(b"AMQP\x00\x00\x09\x01"),
            "AMQP banner",
            "AMQP session",
        ),
        TcpService::Ldap => {
            let data = conn.recv();
            if !data.is_empty() {
                conn.send(&ldap_bind_response(&data));
            }
            Session::new(data, "LDAP banner", "LDAP session")
        }
        TcpService::Rtsp => {
            let request = conn.read_http_request();
            if !request.is_empty() {
                conn.send(&rtsp_response(&String::from_utf8_lossy(&request)));
            }
            Session::new(request, "RTSP banner", "RTSP session")
        }
        TcpService::DnsTcp => dns_tcp(conn, local_ip),
        TcpService::Mongodb => single_exchange(
            conn,
            tcp_banner(port).unwrap_or(
                b"It looks like you are trying to access MongoDB over HTTP on the native driver port.\n",
            ),
            None,
            "MongoDB banner",
            "MongoDB session",
        ),
        TcpService::Smb => client_first(
            conn,
            &smb2_negotiate_response(),
            "SMB2 negotiate response",
            "SMB negotiate",
        ),
        TcpService::Rdp => client_first(
            conn,
            &rdp_connection_confirm(),
            "RDP connection confirm",
            "RDP negotiate",
        ),
        TcpService::Generic => generic(conn, port),
    }
}

/// Banner, one read, an optional reply.
fn single_exchange<W: Wire>(
    conn: &mut Conn<'_, W>,
    banner: &[u8],
    reply: Option<&[u8]>,
    banner_text: &str,
    summary: &str,
) -> Session {
    conn.send(banner);
    let data = conn.recv();
    if let (false, Some(reply)) = (data.is_empty(), reply) {
        conn.send(reply);
    }
    Session::new(data, banner_text, summary)
}

/// SMB and RDP speak only after the client does: answering first is a tell.
fn client_first<W: Wire>(
    conn: &mut Conn<'_, W>,
    reply: &[u8],
    banner: &str,
    summary: &str,
) -> Session {
    let request = conn.recv();
    if !request.is_empty() {
        conn.send(reply);
    }
    Session::new(request, banner, summary)
}

pub fn http_response(status: u16, reason: &str, body: &[u8], content_type: &str) -> Vec<u8> {
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nServer: nginx/1.18.0\r\nDate: {}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        http_date(now_unix()),
        body.len()
    );
    let mut out = head.into_bytes();
    out.extend_from_slice(body);
    out
}

fn http<W: Wire>(conn: &mut Conn<'_, W>, tls: bool) -> Session {
    let request = conn.read_http_request();
    let scheme = if tls { "HTTPS" } else { "HTTP" };
    let first = request.split(|b| *b == b'\r').next().unwrap_or(b"");
    let path = String::from_utf8_lossy(first)
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_string();
    let response = if path == "/favicon.ico" {
        http_response(200, "OK", FAVICON_ICO, "image/x-icon")
    } else {
        http_response(
            200,
            "OK",
            b"<html><head><title>It works</title><link rel=\"icon\" type=\"image/x-icon\" href=\"/favicon.ico\"></head><body><h1>It works</h1><p>Default server page.</p></body></html>",
            "text/html; charset=utf-8",
        )
    };
    conn.send(&response);
    let label = format!("{scheme} response");
    Session::new(request, &label, &label)
}

fn ftp<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(b"220 ProFTPD 1.3.5 Server ready\r\n"));
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let line = conn.recv_line();
        if line.is_empty() {
            break;
        }
        keep(&mut seen, &line);
        let reply: &[u8] = match first_word_upper(&line).as_str() {
            "USER" => b"331 Password required\r\n",
            "PASS" => b"230 Login successful\r\n",
            "SYST" => b"215 UNIX Type: L8\r\n",
            "PWD" | "XPWD" => b"257 \"/\" is current directory\r\n",
            "QUIT" => {
                conn.send(b"221 Goodbye\r\n");
                break;
            }
            _ => b"502 Command not implemented\r\n",
        };
        conn.send(reply);
    }
    Session::new(seen, "FTP banner", "FTP session")
}

fn smtp<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(b"220 mx01.local ESMTP Postfix\r\n"));
    let mut seen = Vec::new();
    let mut in_data = false;
    for _ in 0..MAX_COMMAND_ROUNDS * 2 {
        let line = conn.recv_line();
        if line.is_empty() {
            break;
        }
        keep(&mut seen, &line);
        let text = line_text(&line);
        if in_data {
            if text == "." {
                conn.send(b"250 2.0.0 Message queued as A1B2C3D4E5\r\n");
                in_data = false;
            }
            continue;
        }
        let reply: &[u8] = match first_word_upper(&line).as_str() {
            "EHLO" | "HELO" => {
                b"250-mx01.local Hello\r\n250-PIPELINING\r\n250-SIZE 10240000\r\n250-8BITMIME\r\n250 HELP\r\n"
            }
            "MAIL" | "RCPT" | "RSET" | "NOOP" => b"250 2.1.0 Ok\r\n",
            "DATA" => {
                in_data = true;
                b"354 End data with <CR><LF>.<CR><LF>\r\n"
            }
            "STARTTLS" => b"454 4.7.0 TLS not available in this session\r\n",
            "QUIT" => {
                conn.send(b"221 2.0.0 Bye\r\n");
                break;
            }
            _ => b"500 5.5.2 Error: command not recognized\r\n",
        };
        conn.send(reply);
    }
    Session::new(seen, "SMTP banner", "SMTP session")
}

fn pop3<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(b"+OK Dovecot ready.\r\n"));
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let line = conn.recv_line();
        if line.is_empty() {
            break;
        }
        keep(&mut seen, &line);
        let reply: &[u8] = match first_word_upper(&line).as_str() {
            "USER" => b"+OK user accepted\r\n",
            "PASS" => b"+OK mailbox has 2 messages (320 octets)\r\n",
            "STAT" => b"+OK 2 320\r\n",
            "LIST" => b"+OK 2 messages\r\n1 120\r\n2 200\r\n.\r\n",
            "QUIT" => {
                conn.send(b"+OK Goodbye\r\n");
                break;
            }
            _ => b"-ERR Unknown command\r\n",
        };
        conn.send(reply);
    }
    Session::new(seen, "POP3 banner", "POP3 session")
}

fn imap<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(
        b"* OK [CAPABILITY IMAP4rev1 LITERAL+ SASL-IR IDLE AUTH=PLAIN] Dovecot ready.\r\n",
    ));
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let line = conn.recv_line();
        if line.is_empty() {
            break;
        }
        keep(&mut seen, &line);
        let text = line_text(&line);
        let parts: Vec<&str> = text.split_whitespace().collect();
        // The tag is echoed back: keep it to what a tag may contain.
        let tag: String = parts
            .first()
            .unwrap_or(&"A000")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
            .take(32)
            .collect();
        let command = parts.get(1).map(|c| c.to_uppercase()).unwrap_or_default();
        match command.as_str() {
            "CAPABILITY" => {
                conn.send(b"* CAPABILITY IMAP4rev1 AUTH=PLAIN IDLE\r\n");
                conn.send(format!("{tag} OK CAPABILITY completed\r\n").as_bytes());
            }
            "LOGIN" => conn.send(format!("{tag} OK LOGIN completed\r\n").as_bytes()),
            "LOGOUT" => {
                conn.send(b"* BYE Logging out\r\n");
                conn.send(format!("{tag} OK LOGOUT completed\r\n").as_bytes());
                break;
            }
            _ => conn.send(format!("{tag} BAD Command not supported\r\n").as_bytes()),
        }
    }
    Session::new(seen, "IMAP banner", "IMAP session")
}

fn telnet<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(b"Debian GNU/Linux 12 ttyS0\r\nlogin: "));
    let mut seen = Vec::new();
    let user = conn.recv_line();
    if !user.is_empty() {
        keep(&mut seen, &user);
        conn.send(b"Password: ");
        let password = conn.recv_line();
        keep(&mut seen, &password);
    }
    conn.send(b"\r\nLogin incorrect\r\nConnection closed by foreign host.\r\n");
    Session::new(seen, "Telnet banner", "Telnet login")
}

fn mysql<W: Wire>(conn: &mut Conn<'_, W>) -> Session {
    let mut greeting: Vec<u8> = b"\x0a8.0.30-0ubuntu0.20.04.2\x00\x01\x00\x00\x00abcdefgh\x00\xff\xf7\x21\x02\x00\xff\xdf\x15".to_vec();
    greeting.extend_from_slice(&[0u8; 10]);
    greeting.extend_from_slice(b"ijklmnopqrstuvwx\x00mysql_native_password\x00");
    let mut framed = (greeting.len() as u32).to_le_bytes()[..3].to_vec();
    framed.push(0);
    framed.extend_from_slice(&greeting);
    conn.send(&framed);
    let data = conn.recv();
    if !data.is_empty() {
        let denied = b"\xff\x15\x04#28000Access denied";
        let mut reply = (denied.len() as u32).to_le_bytes()[..3].to_vec();
        reply.push(2);
        reply.extend_from_slice(denied);
        conn.send(&reply);
    }
    Session::new(data, "MySQL banner", "MySQL handshake")
}

fn postgres_error() -> Vec<u8> {
    let payload = b"SERROR\x00C28000\x00Mpassword authentication failed\x00\x00";
    let mut out = vec![b'E'];
    out.extend_from_slice(&((payload.len() + 4) as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(b"Z\x00\x00\x00\x05I");
    out
}

fn postgres<W: Wire>(conn: &mut Conn<'_, W>) -> Session {
    let mut data = conn.recv();
    if !data.is_empty() {
        // SSLRequest: refuse TLS, then read the real startup message.
        if data.len() >= 8 && data[..4] == [0, 0, 0, 8] && &data[4..8] == b"\x04\xd2\x16/" {
            conn.send(b"N");
            let more = conn.recv();
            data.extend_from_slice(&more);
        }
        conn.send(&postgres_error());
    }
    Session::new(data, "PostgreSQL banner", "Postgres handshake")
}

fn redis<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    conn.send(tcp_banner(port).unwrap_or(b"-NOAUTH Authentication required.\r\n"));
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let chunk = conn.recv();
        if chunk.is_empty() {
            break;
        }
        keep(&mut seen, &chunk);
        if contains_upper(&chunk, b"PING") {
            conn.send(b"+PONG\r\n");
        } else if contains_upper(&chunk, b"INFO") {
            let body = b"# Server\r\nredis_version:7.0.11\r\nrole:master";
            let mut reply = format!("${}\r\n", body.len()).into_bytes();
            reply.extend_from_slice(body);
            reply.extend_from_slice(b"\r\n");
            conn.send(&reply);
        } else if contains_upper(&chunk, b"SET") {
            conn.send(b"+OK\r\n");
        } else if contains_upper(&chunk, b"GET") {
            conn.send(b"$-1\r\n");
        } else if contains_upper(&chunk, b"QUIT") {
            conn.send(b"+OK\r\n");
            break;
        } else {
            conn.send(b"-ERR unknown command\r\n");
        }
    }
    Session::new(seen, "Redis banner", "Redis session")
}

fn memcached<W: Wire>(conn: &mut Conn<'_, W>) -> Session {
    conn.send(b"STAT pid 2134\r\nEND\r\n");
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let line = conn.recv_line();
        if line.is_empty() {
            break;
        }
        keep(&mut seen, &line);
        let text = line_text(&line);
        let command = text.split_whitespace().next().unwrap_or("").to_lowercase();
        let reply: &[u8] = match command.as_str() {
            "version" => b"VERSION 1.6.9\r\n",
            "stats" => b"STAT version 1.6.9\r\nSTAT uptime 86400\r\nEND\r\n",
            "get" => b"END\r\n",
            "set" | "add" | "replace" => b"STORED\r\n",
            "quit" => break,
            _ => b"ERROR\r\n",
        };
        conn.send(reply);
    }
    Session::new(seen, "Memcached banner", "Memcached session")
}

fn mqtt<W: Wire>(conn: &mut Conn<'_, W>) -> Session {
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let packet = conn.recv();
        if packet.is_empty() {
            break;
        }
        keep(&mut seen, &packet);
        match packet[0] >> 4 {
            1 => conn.send(b"\x20\x02\x00\x00"),
            8 => conn.send(b"\x90\x03\x00\x01\x00"),
            14 => break,
            _ => conn.send(b"\xd0\x00"),
        }
    }
    Session::new(seen, "MQTT banner", "MQTT session")
}

fn dns_tcp<W: Wire>(conn: &mut Conn<'_, W>, local_ip: &str) -> Session {
    let packet = conn.recv();
    let mut session = Session::new(packet.clone(), "DNS query", "DNS query");
    if packet.len() < 2 {
        return session;
    }
    let length = u16::from_be_bytes([packet[0], packet[1]]) as usize;
    let mut query = packet[2..].to_vec();
    while query.len() < length {
        let more = conn.recv();
        if more.is_empty() {
            break;
        }
        query.extend_from_slice(&more);
    }
    query.truncate(length);
    let (body, questions) = dns_response(&query, local_ip);
    let mut framed = (body.len() as u16).to_be_bytes().to_vec();
    framed.extend_from_slice(&body);
    conn.send(&framed);
    if !questions.is_empty() {
        session.dns = questions;
        session.dns_response_ip = local_ip.into();
    }
    session
}

fn generic<W: Wire>(conn: &mut Conn<'_, W>, port: u16) -> Session {
    let banner = match tcp_banner(port) {
        Some(b) => b.to_vec(),
        None => {
            let label = service_label("tcp", port).replace(['\r', '\n'], " ");
            format!("220 {} ready\r\n", label.trim()).into_bytes()
        }
    };
    conn.send(&banner);
    let mut seen = Vec::new();
    for _ in 0..MAX_COMMAND_ROUNDS {
        let chunk = conn.recv();
        if chunk.is_empty() {
            break;
        }
        keep(&mut seen, &chunk);
    }
    let text = String::from_utf8_lossy(&banner).to_string();
    Session::new(seen, &text, "Generic TCP session")
}

/// The name and where the question goes on.
fn dns_name(packet: &[u8], start: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let (mut idx, mut next, mut jumped, mut jumps) = (start, start, false, 0);
    loop {
        let length = *packet.get(idx)? as usize;
        if length == 0 {
            if !jumped {
                next = idx + 1;
            }
            break;
        }
        if length & 0xC0 == 0xC0 {
            let low = *packet.get(idx + 1)? as usize;
            let pointer = ((length & 0x3F) << 8) | low;
            if pointer >= packet.len() {
                return None;
            }
            if !jumped {
                next = idx + 2;
            }
            idx = pointer;
            jumped = true;
            jumps += 1;
            if jumps > 20 {
                return None;
            }
            continue;
        }
        if length > 63 {
            return None;
        }
        let label = packet.get(idx + 1..idx + 1 + length)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        idx += 1 + length;
    }
    let name = if labels.is_empty() {
        ".".to_string()
    } else {
        labels.join(".")
    };
    Some((name, next))
}

pub fn dns_questions(query: &[u8]) -> Vec<Question> {
    if query.len() < 12 {
        return Vec::new();
    }
    let count = u16::from_be_bytes([query[4], query[5]]);
    let mut idx = 12;
    let mut out = Vec::new();
    for _ in 0..count {
        if idx >= query.len() {
            break;
        }
        let Some((domain, end)) = dns_name(query, idx) else {
            break;
        };
        if end + 4 > query.len() {
            break;
        }
        out.push(Question {
            domain,
            qtype: u16::from_be_bytes([query[end], query[end + 1]]),
            qclass: u16::from_be_bytes([query[end + 2], query[end + 3]]),
            name_offset: idx,
            wire: query[idx..end + 4].to_vec(),
        });
        idx = end + 4;
    }
    out
}

/// Every question answered with `ip` (A).
pub fn dns_response(query: &[u8], ip: &str) -> (Vec<u8>, Vec<Question>) {
    if query.len() < 12 {
        return (
            b"\x00\x00\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00".to_vec(),
            Vec::new(),
        );
    }
    let questions = dns_questions(query);
    let mut out = query[..2].to_vec();
    if questions.is_empty() {
        out.extend_from_slice(b"\x81\x82\x00\x00\x00\x00\x00\x00\x00\x00");
        return (out, questions);
    }
    let address: std::net::Ipv4Addr = ip.parse().unwrap_or(std::net::Ipv4Addr::LOCALHOST);
    let count = (questions.len() as u16).to_be_bytes();
    out.extend_from_slice(b"\x81\x80");
    out.extend_from_slice(&count);
    out.extend_from_slice(&count);
    out.extend_from_slice(&[0, 0, 0, 0]);
    for q in &questions {
        out.extend_from_slice(&q.wire);
    }
    for q in &questions {
        out.extend_from_slice(&(0xC000 | (q.name_offset as u16 & 0x3FFF)).to_be_bytes());
        out.extend_from_slice(b"\x00\x01\x00\x01");
        out.extend_from_slice(&60u32.to_be_bytes());
        out.extend_from_slice(b"\x00\x04");
        out.extend_from_slice(&address.octets());
    }
    (out, questions)
}

pub fn ntp_response(request: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 48];
    out[..4].copy_from_slice(&[0x24, 1, 6, 0xEC]);
    let seconds = (now_unix() as u64 + 2_208_988_800) as u32;
    let mut stamp = seconds.to_be_bytes().to_vec();
    stamp.extend_from_slice(&[0, 0, 0, 0]);
    if request.len() >= 48 {
        out[24..32].copy_from_slice(&request[40..48]);
    }
    out[32..40].copy_from_slice(&stamp);
    out[40..48].copy_from_slice(&stamp);
    out
}

/// Keeps an echoed header to one line.
fn header_value(value: &str) -> String {
    value
        .chars()
        .filter(|c| *c != '\r' && *c != '\n')
        .take(512)
        .collect()
}

pub fn sip_response(request: &[u8], peer: SocketAddr) -> Vec<u8> {
    let text = String::from_utf8_lossy(request);
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in text.split("\r\n").skip(1) {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_lowercase(), v.trim().to_string()));
        }
    }
    let get = |key: &str, default: String| {
        headers
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| header_value(v))
            .unwrap_or(default)
    };
    let via = get(
        "via",
        format!(
            "SIP/2.0/UDP {}:{};branch=z9hG4bK-524287",
            peer.ip(),
            peer.port()
        ),
    );
    format!(
        "SIP/2.0 200 OK\r\nVia: {via}\r\nFrom: {}\r\nTo: {};tag=as5f3a2c1\r\nCall-ID: {}\r\nCSeq: {}\r\nServer: Asterisk PBX 18.9.0\r\nContent-Length: 0\r\n\r\n",
        get("from", "<sip:scanner@example.net>".into()),
        get("to", "<sip:service@example.net>".into()),
        get("call-id", "call-000001".into()),
        get("cseq", "1 OPTIONS".into()),
    )
    .into_bytes()
}

pub fn rtsp_response(request: &str) -> Vec<u8> {
    let cseq = request
        .split("\r\n")
        .find(|l| l.to_lowercase().starts_with("cseq:"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| header_value(v.trim()))
        .unwrap_or_else(|| "1".into());
    format!(
        "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nServer: Live555 Streaming Media v2018.08.28\r\nPublic: OPTIONS, DESCRIBE, SETUP, TEARDOWN, PLAY, PAUSE\r\nContent-Length: 0\r\n\r\n"
    )
    .into_bytes()
}

pub fn ldap_bind_response(request: &[u8]) -> Vec<u8> {
    let id = if request.len() >= 5 && request[0] == 0x30 && request[2] == 0x02 && request[3] == 0x01
    {
        request[4]
    } else {
        1
    };
    vec![
        0x30, 0x0C, 0x02, 0x01, id, 0x61, 0x07, 0x0A, 0x01, 0x31, 0x04, 0x00, 0x04, 0x00,
    ]
}

/// SMB2 2.0.2, NetBIOS framed.
pub fn smb2_negotiate_response() -> Vec<u8> {
    let mut m = b"\xfeSMB".to_vec();
    m.extend_from_slice(&64u16.to_le_bytes());
    m.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    m.extend_from_slice(&0u16.to_le_bytes());
    m.extend_from_slice(&1u16.to_le_bytes());
    m.extend_from_slice(&1u32.to_le_bytes());
    m.extend_from_slice(&[0u8; 4 + 8 + 4 + 4 + 8 + 16]);
    let filetime = ((now_unix() + 11_644_473_600.0) * 10_000_000.0) as u64;
    m.extend_from_slice(&65u16.to_le_bytes());
    m.extend_from_slice(&1u16.to_le_bytes());
    m.extend_from_slice(&0x0202u16.to_le_bytes());
    m.extend_from_slice(&[0, 0]);
    m.extend_from_slice(&[
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10,
    ]);
    m.extend_from_slice(&[0, 0, 0, 0]);
    for _ in 0..3 {
        m.extend_from_slice(&0x0001_0000u32.to_le_bytes());
    }
    m.extend_from_slice(&filetime.to_le_bytes());
    m.extend_from_slice(&[0u8; 8]);
    m.extend_from_slice(&128u16.to_le_bytes());
    m.extend_from_slice(&0u16.to_le_bytes());
    m.extend_from_slice(&[0, 0, 0, 0]);
    let mut out = (m.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(&m);
    out
}

pub fn rdp_connection_confirm() -> Vec<u8> {
    let mut body = vec![0xd0, 0, 0, 0, 0, 0];
    body.extend_from_slice(&[0x02, 0x00]);
    body.extend_from_slice(&8u16.to_le_bytes());
    body.extend_from_slice(&0u32.to_le_bytes());
    let mut x224 = vec![body.len() as u8];
    x224.extend_from_slice(&body);
    let mut out = vec![0x03, 0x00];
    out.extend_from_slice(&((4 + x224.len()) as u16).to_be_bytes());
    out.extend_from_slice(&x224);
    out
}

/// The reply of a UDP decoy, if it has one.
pub fn udp_response(port: u16, data: &[u8], peer: SocketAddr, local_ip: &str) -> Option<Vec<u8>> {
    if port == 68 {
        return None;
    }
    if has(DNS_UDP, port) {
        return Some(dns_response(data, local_ip).0);
    }
    if has(NTP_UDP, port) {
        return Some(ntp_response(data));
    }
    if has(SIP_UDP, port) {
        return Some(sip_response(data, peer));
    }
    if has(SNMP_UDP, port) {
        return Some(
            b"\x30\x29\x02\x01\x01\x04\x06public\xa2\x1c\x02\x04\x00\x00\x00\x01\x02\x01\x00\x02\x01\x00\x30\x0e\x30\x0c\x06\x08+\x06\x01\x02\x01\x01\x01\x00\x05\x00".to_vec(),
        );
    }
    if has(SYSLOG_UDP, port) {
        return Some(b"<13>syslog accepted".to_vec());
    }
    if has(RADIUS_UDP, port) {
        // Only 1812 and 1813 have a banner.
        return udp_banner(port).map(<[u8]>::to_vec);
    }
    if has(MDNS_UDP, port) {
        return Some(b"\x00\x00\x84\x00\x00\x00\x00\x01\x00\x00\x00\x00".to_vec());
    }
    udp_banner(port).map(<[u8]>::to_vec)
}

fn udp_banner(port: u16) -> Option<&'static [u8]> {
    Some(match port {
        53 => b"\x00\x00\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00",
        67 => b"DHCP Service",
        68 => b"DHCP Client",
        69 => b"TFTP Server",
        123 => b"NTPv4 Server",
        137 => b"NetBIOS Name Service",
        138 => b"NetBIOS Datagram Service",
        161 => b"public\nSNMPv1 Server",
        500 => b"ISAKMP Response",
        514 => b"<13>syslog accepted",
        520 => b"RIP Response",
        1812 => b"RADIUS Access-Reject",
        1813 => b"RADIUS Accounting-Response",
        4500 => b"IKEv2 Response",
        1900 => b"HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nSERVER: UPnP/1.0 Portable SDK\r\n\r\n",
        5060 => b"SIP/2.0 200 OK\r\nServer: Asterisk PBX 18.9.0\r\n\r\n",
        5353 => b"\x00\x00\x84\x00\x00\x00\x00\x01\x00\x00\x00\x00",
        11211 => b"STAT version 1.6.9\r\nEND\r\n",
        _ => return None,
    })
}

/// Whether TLS wraps this TCP port.
pub fn tls_port(port: u16) -> bool {
    ports::is_tls(port)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn dns_query(name: &str) -> Vec<u8> {
        let mut q = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in name.split('.') {
            q.push(label.len() as u8);
            q.extend_from_slice(label.as_bytes());
        }
        q.extend_from_slice(&[0, 0, 1, 0, 1]);
        q
    }

    #[test]
    fn dns_answers_every_question() {
        let query = dns_query("example.com");
        let (reply, questions) = dns_response(&query, "10.0.0.5");
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0].domain, "example.com");
        assert_eq!(questions[0].qtype, 1);
        assert_eq!(&reply[..2], &[0x12, 0x34]);
        assert_eq!(&reply[2..4], b"\x81\x80");
        assert_eq!(&reply[reply.len() - 4..], &[10, 0, 0, 5]);
        assert_eq!(&reply[reply.len() - 16..reply.len() - 14], &[0xC0, 12]);
        // No question: a format error with the same id.
        let (empty, none) = dns_response(&[9, 9, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], "1.2.3.4");
        assert!(none.is_empty());
        assert_eq!(&empty[..4], &[9, 9, 0x81, 0x82]);
        // A pointer loop is cut, not followed forever.
        let mut looped = vec![0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0xC0, 12];
        looped.extend_from_slice(&[0, 1, 0, 1]);
        assert!(dns_questions(&looped).is_empty());
    }

    #[test]
    fn fixed_replies_are_stable() {
        assert_eq!(rdp_connection_confirm().len(), 19);
        assert_eq!(&rdp_connection_confirm()[..4], &[3, 0, 0, 19]);
        let smb = smb2_negotiate_response();
        assert_eq!(
            u32::from_be_bytes([smb[0], smb[1], smb[2], smb[3]]) as usize,
            smb.len() - 4
        );
        assert_eq!(&smb[4..8], b"\xfeSMB");
        assert_eq!(smb.len(), 4 + 64 + 64);
        assert_eq!(ldap_bind_response(&[0x30, 5, 2, 1, 7])[4], 7);
        assert_eq!(ntp_response(&[0u8; 48]).len(), 48);
        let sip = String::from_utf8(sip_response(
            b"OPTIONS sip:x SIP/2.0\r\nCall-ID: abc\r\nCSeq: 2 OPTIONS\r\n\r\n",
            "1.2.3.4:5060".parse().unwrap(),
        ))
        .unwrap();
        assert!(sip.contains("Call-ID: abc\r\n") && sip.contains("CSeq: 2 OPTIONS\r\n"));
        assert!(sip.contains("Via: SIP/2.0/UDP 1.2.3.4:5060;branch"));
        assert!(rtsp_response("OPTIONS * RTSP/1.0\r\nCSeq: 5\r\n\r\n")
            .starts_with(b"RTSP/1.0 200 OK\r\nCSeq: 5\r\n"));
        assert_eq!(
            udp_response(68, b"x", "1.2.3.4:68".parse().unwrap(), "1.1.1.1"),
            None
        );
        assert_eq!(
            udp_response(1645, b"x", "1.2.3.4:1".parse().unwrap(), "1.1.1.1"),
            None
        );
        assert_eq!(
            udp_response(1812, b"x", "1.2.3.4:1".parse().unwrap(), "1.1.1.1").unwrap(),
            b"RADIUS Access-Reject"
        );
    }

    /// Runs `serve_tcp` for `port` against a scripted client.
    fn exchange(port: u16, script: &'static [u8]) -> (Session, Vec<u8>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let client = std::thread::spawn(move || {
            let mut s = TcpStream::connect(addr).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            s.write_all(script).unwrap();
            let mut out = Vec::new();
            let _ = s.read_to_end(&mut out);
            out
        });
        let (mut server, _) = listener.accept().unwrap();
        let session = {
            let mut conn = Conn::new(&mut server, Duration::from_secs(1));
            serve_tcp(&mut conn, port, false, "127.0.0.1")
        };
        drop(server);
        (session, client.join().unwrap())
    }

    #[test]
    fn ftp_and_http_sessions() {
        let (session, reply) = exchange(21, b"USER anonymous\r\nPASS x\r\nQUIT\r\n");
        assert_eq!(session.summary, "FTP session");
        assert_eq!(session.data, b"USER anonymous\r\nPASS x\r\nQUIT\r\n");
        let reply = String::from_utf8_lossy(&reply);
        assert!(reply.starts_with("220 ProFTPD"));
        assert!(reply.contains("331 Password required") && reply.ends_with("221 Goodbye\r\n"));
        let (session, reply) = exchange(8080, b"GET /favicon.ico HTTP/1.1\r\nHost: x\r\n\r\n");
        assert_eq!(session.banner, "HTTP response");
        assert!(reply.starts_with(b"HTTP/1.1 200 OK\r\nServer: nginx/1.18.0\r\n"));
        assert!(String::from_utf8_lossy(&reply).contains("Content-Type: image/x-icon"));
    }

    #[test]
    fn dns_over_tcp_and_imap_tag() {
        let query = dns_query("a.test");
        let mut framed = (query.len() as u16).to_be_bytes().to_vec();
        framed.extend_from_slice(&query);
        let framed: &'static [u8] = Box::leak(framed.into_boxed_slice());
        let (session, reply) = exchange(53, framed);
        assert_eq!(session.dns.len(), 1);
        assert_eq!(session.dns[0].domain, "a.test");
        assert_eq!(&reply[reply.len() - 4..], &[127, 0, 0, 1]);
        let (_, reply) = exchange(143, b"a1\r\x0b CAPABILITY\r\nb2 LOGOUT\r\n");
        let reply = String::from_utf8_lossy(&reply);
        assert!(reply.contains("a1 OK CAPABILITY completed\r\n"));
        assert!(reply.ends_with("b2 OK LOGOUT completed\r\n"));
    }

    #[test]
    fn deadline_ends_a_trickle() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let client = std::thread::spawn(move || {
            let mut s = TcpStream::connect(addr).unwrap();
            for _ in 0..30 {
                if s.write_all(b"x").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        let (mut server, _) = listener.accept().unwrap();
        let started = Instant::now();
        let mut conn = Conn::new(&mut server, Duration::from_millis(300));
        let line = conn.recv_line();
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(!line.is_empty() && line.len() < 30);
        drop(server);
        let _ = client.join();
    }
}
