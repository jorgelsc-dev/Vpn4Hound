# Server QA matrix

"Unit" is `cargo test -p vpn4hound-server`; "E2E" is `server/scripts/run_integration.sh`, which starts the real panel, server, MITM and client in disposable namespaces, with the client on another computer and on the same one. Both run in CI.

| Area | Verified by |
|---|---|
| Handshake, replay, rate limits, revoked and rotated keys | Unit `tunnel`, `common/src/crypto.rs` |
| Policy, simulation, invalid documents | Unit `policy`; E2E |
| Server DNS: private zone, upstreams, malformed answers | Unit `tunnel`; E2E |
| TLS inspection, never-decrypt list, TLS 1.2 passing through, refused certificates, key log | Unit `mitm`; E2E |
| CA rotation and CAs of the Python version | Unit `mitm::ca` |
| Packet capture, queries and quota | Unit `capture`; E2E |
| Panel: token, roles, Origin, routes, browser proxy, cache | Unit `web`; E2E (token, routes) |
| Interfaces of the panel, the proxy and the VPN listener; Host names, one-time codes, sign out, systemd unit; the proxy refusing this computer to others | Unit `web::gate`, `web::codes`, `web::unit`, `web::routes`, `web::proxy`, `tunnel::server`; manual with a Docker client through docker0 |
| Rate limits, quarantine, protected destinations, bans, alert cooldown and responses | Unit `security`; E2E (quarantine with the panel answering, scan alert) |
| Port scans, floods, volume, DNS tunnels, NXDOMAIN, beaconing, failed handshakes | Unit `security::guard` |
| DNS block lists, exceptions, cache settings and flush, enforce | Unit `tunnel::dns`, `tunnel::blocklists`, `tunnel::server`; E2E |
| Analyst: analyst.json, safe searches, replies wrapped in words, context budget, queue and jobs, permissions | Unit `analyst`, `web::routes` (fake model) |
| Analyst models: upload in pieces, resync, finish, choose, delete, HTTPS-only download | Unit `analyst::models`, `web::routes`; manual over HTTP |
| Snapshots, staged changes and their watchdog | Unit `snapshots`, `changes`; E2E |
| Sealed evidence | Unit `evidence`; E2E |
| Routes, rules, forwarding and NAT of the computer as before after stopping | E2E |
| Firewall reload, an inspection that dies, another uplink, a client that changes address | E2E |
| Devices that reach only the Internet, a shared profile, a clock that went back | Unit `tunnel` |
| Packages for each architecture: installation, services, removal | `packaging/test_install.sh` in CI |
| Panel in the tunnel: CA, ML-KEM-only TLS 1.3 and HTTP/3, wrong names and classical clients refused, peers signed in by address, rebinding and Origin | Unit `panel_tls`, `web::tunnel`, `web::routes` |
| The panel follows a server that stops and starts, and its state never waits for the listeners | Unit `web::tunnel`; E2E |
| Changes of peers by several processes at once, and one panel CA | Unit `tunnel::config`, `panel_tls` |
| Panel name, HTTPS record, local zones and DNS-SD catalog | Unit `tunnel::dns` |
| Sniffer: decoders, signatures once per device, honeypot decoys answering and reporting, sniffer.json from the panel | Unit `sniffer`, `web::routes` |
| Views by protocol: traffic by device and destination, DNS questions with their answers, TLS, messages, findings, permissions | Unit `capture::views`, `web::routes` |
| Caches of the browser proxy: rules, what is never kept, variants, forgetting; cached DNS answers shown on request | Unit `web::cache`, `web::proxy`, `tunnel::dns`, `tunnel::server` |
| Map, traffic health and arithmetic of the charts of the viewer | `npm test` in `server/viewer` |

## Not automated

- Reconnection after Wi-Fi changes and suspend, on real hardware.
- MTU across real networks and DNS leaks on the real Internet.
- IPv6 in the end-to-end test.
- The systemd services on a computer that really starts (also `vpn4hound-server enable|start|stop|disable`), and forwarding shared with Docker.
- Thresholds of the detectors against real traffic: games, torrents or polling apps may look like scans or beaconing. Start with the response off.
- Downloading real block lists (their servers must speak TLS 1.3).
- The panel in the tunnel and the honeypot with a real client and browser; mDNS browsing on a real home network.
- Throughput of the whole server. `cargo run --release --example bench` in `cli/` measures only the encryption.
