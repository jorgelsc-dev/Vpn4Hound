//! Bounded HTTP(S) downloads over wsbuilder's client (TLS 1.3, system roots), honouring
//! `https_proxy`/`no_proxy` for HTTPS origins.

use std::io::{self, Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use wsbuilder::client::{tcp_connect, ClientStream, Connector};
use wsbuilder::tls::{self, TlsClientConfig};
use wsbuilder::{Headers, HttpClient, Url};

const MAX_REDIRECTS: usize = 3;

pub struct Request<'a> {
    pub url: &'a str,
    pub accept: &'a str,
    /// Largest accepted body, in bytes.
    pub limit: usize,
    pub timeout: Duration,
    /// Called for the first URL and every redirect target; an error stops the download.
    pub allow: &'a dyn Fn(&str) -> Result<(), String>,
}

fn env(name: &str) -> Option<String> {
    [name.to_string(), name.to_uppercase()].iter().find_map(|n| std::env::var(n).ok()).filter(|v| !v.is_empty())
}

fn bypasses_proxy(host: &str, no_proxy: &str) -> bool {
    no_proxy.split(',').map(|item| item.trim().trim_start_matches('.')).filter(|item| !item.is_empty()).any(|item| {
        item == "*" || host.eq_ignore_ascii_case(item) || host.to_ascii_lowercase().ends_with(&format!(".{}", item.to_ascii_lowercase()))
    })
}

fn proxy_for(host: &str) -> Option<String> {
    env("https_proxy").filter(|_| !bypasses_proxy(host, &env("no_proxy").unwrap_or_default()))
}

/// Opens a TCP stream to `host:port` through an HTTP proxy (`http://[user:password@]host:port`).
fn tunnel(proxy: &str, host: &str, port: u16, timeout: Duration) -> io::Result<std::net::TcpStream> {
    let invalid = |text: &str| io::Error::new(io::ErrorKind::InvalidInput, text.to_string());
    let address = proxy.strip_prefix("http://").ok_or_else(|| invalid("only http:// proxies are supported"))?;
    let address = address.trim_end_matches('/');
    let (credentials, address) = address.rsplit_once('@').map_or((None, address), |(c, a)| (Some(c), a));
    let (proxy_host, proxy_port) = address.rsplit_once(':').ok_or_else(|| invalid("the proxy needs a port"))?;
    let proxy_port = proxy_port.parse().map_err(|_| invalid("invalid proxy port"))?;
    let mut stream = tcp_connect(proxy_host, proxy_port, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    let mut head = format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n");
    if let Some(credentials) = credentials {
        head += &format!("Proxy-Authorization: Basic {}\r\n", wsbuilder::crypto::base64_encode(credentials.as_bytes()));
    }
    stream.write_all((head + "\r\n").as_bytes())?;
    let (mut reply, mut byte) = (Vec::new(), [0u8]);
    while !reply.ends_with(b"\r\n\r\n") {
        if reply.len() > 16384 || stream.read(&mut byte)? == 0 {
            return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "the proxy closed the connection"));
        }
        reply.push(byte[0]);
    }
    let status = String::from_utf8_lossy(&reply).split_whitespace().nth(1).unwrap_or("").to_string();
    if status != "200" {
        return Err(io::Error::new(io::ErrorKind::ConnectionRefused, format!("the proxy refused the connection ({status})")));
    }
    Ok(stream)
}

fn https_connector() -> Connector {
    Arc::new(|host: &str, port: u16, name: &str, timeout: Duration| {
        let tcp = match proxy_for(host) {
            Some(proxy) => tunnel(&proxy, host, port, timeout)?,
            None => tcp_connect(host, port, timeout)?,
        };
        tcp.set_read_timeout(Some(timeout))?;
        tcp.set_write_timeout(Some(timeout))?;
        Ok(Box::new(tls::connect(tcp, name, TlsClientConfig::default())?) as Box<dyn ClientStream>)
    })
}

/// Absolute URL of a `Location` header.
fn resolve(base: &str, location: &str) -> String {
    let scheme_end = base.find("://").map_or(0, |at| at + 3);
    let origin_end = base[scheme_end..].find(['/', '?', '#']).map_or(base.len(), |at| scheme_end + at);
    if location.contains("://") {
        location.to_string()
    } else if let Some(rest) = location.strip_prefix("//") {
        format!("{}{rest}", &base[..scheme_end])
    } else if location.starts_with('/') {
        format!("{}{location}", &base[..origin_end])
    } else {
        let path = base[origin_end..].split(['?', '#']).next().unwrap_or("");
        format!("{}{}/{location}", &base[..origin_end], path.rsplit_once('/').map_or("", |(dir, _)| dir))
    }
}

pub fn get(request: &Request) -> Result<Vec<u8>, String> {
    let deadline = Instant::now() + request.timeout;
    let mut url = request.url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        (request.allow)(&url)?;
        let without_fragment = url.split('#').next().unwrap_or("").to_string();
        let start = without_fragment.find("://").map(|at| at + 3).ok_or("invalid URL")?;
        let split = without_fragment[start..].find(['/', '?']).map_or(without_fragment.len(), |at| start + at);
        let (origin, target) = without_fragment.split_at(split);
        let target = if target.starts_with('/') { target.to_string() } else { format!("/{target}") };
        Url::parse(origin).map_err(|e| e.to_string())?;
        let mut client = HttpClient::new(origin).map_err(|e| e.to_string())?;
        if origin.starts_with("https://") {
            client = client.with_connector(https_connector());
        }
        client.user_agent = "vpn4hound-updater".into();
        client.max_response_bytes = request.limit;
        let mut headers = Headers::new();
        headers.set("Accept", request.accept);
        let left = deadline.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        let response = client.request("GET", &target, &headers, b"", left).map_err(|e| e.to_string())?;
        match response.status {
            200 => return Ok(response.body),
            301 | 302 | 303 | 307 | 308 => {
                url = resolve(&url, response.headers.get("location").ok_or("redirect without a location")?);
            }
            status => return Err(format!("HTTP {status}")),
        }
    }
    Err("too many redirects".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirect_targets_are_resolved() {
        let base = "https://a.example/x/y?z";
        for (location, expected) in [
            ("https://b.example/", "https://b.example/"),
            ("//b.example/q", "https://b.example/q"),
            ("/root", "https://a.example/root"),
            ("next", "https://a.example/x/next"),
        ] {
            assert_eq!(resolve(base, location), expected);
        }
        assert_eq!(resolve("https://a.example", "next"), "https://a.example/next");
    }

    #[test]
    fn no_proxy_lists() {
        assert!(bypasses_proxy("api.github.com", "localhost, .github.com"));
        assert!(bypasses_proxy("github.com", "github.com") && bypasses_proxy("x", "*"));
        assert!(!bypasses_proxy("notgithub.com", "github.com") && !bypasses_proxy("x", ""));
    }
}
