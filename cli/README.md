# vpn4hound-cli

Independent Linux client for [the server](../server/README.md). No Electron, server package or server management code is required.

## Install

Install the package as described in the [main README](../README.md#install). It is one Rust executable, `/usr/bin/vpn4hound-cli`, with no interpreter or runtime dependencies beyond glibc.

Requires Linux, `/dev/net/tun` and root (it asks for sudo). Interfaces, addresses, routes and policy rules are managed through rtnetlink directly (`common/src/netlink.rs`); iproute2 is not used. The only external command is `resolvectl` for per-link DNS, because systemd-resolved is configured over D-Bus. Behaviour on unsupported platforms is documented in [`docs/platforms.md`](docs/platforms.md).

From source: `cargo build --release -p vpn4hound-cli`, then `target/release/vpn4hound-cli`. Cryptography, TLS, HTTP and JSON come from [wsbuilder](https://github.com/jorgelsc-dev/wsbuilder), whose own cryptography has not been audited by third parties. Downloads (HTTPS profiles, updates) need a server with TLS 1.3. `https_proxy` and `no_proxy` are honoured for HTTPS.

## Connect

Start the VPN in the server's web panel. Create a peer with the server's reachable IP/domain and UDP port, then download its JSON and transfer it securely to the client machine.

```sh
vpn4hound-cli
[peer file or URL] > /secure/path/phone.json
```

Or supply it directly:

```sh
vpn4hound-cli /secure/path/phone.json
```

The command requests sudo for TUN and temporary routes. A bare server IP does not provide authentication keys: use the downloaded JSON. An explicitly supplied HTTPS profile URL also works, with normal TLS validation; HTTP is allowed only on localhost for local tooling. A redirect chain that starts on HTTPS must stay on HTTPS (no downgrade to local HTTP), and at most 3 redirects are followed. No public remote peer-download server is created automatically.

Local profile files must be regular files owned by you (or root) with mode `0600`; anything readable or writable by group/others is refused with a `chmod 600` hint, and the key is never printed. To avoid file permissions entirely, serve the profile over an HTTPS URL instead.

Profile validation mirrors the server: `mtu` is 576–9000 (every packet gains 57 bytes of crypto/UDP/IPv4 overhead, so the network path to the server must carry the tunnel MTU plus 57; the default 1380 fits ordinary 1500-byte paths). A packet that is too big for the path is dropped with a warning that suggests a lower `mtu`. `address` must be an assignable IPv4 host (not network/broadcast, unspecified, loopback, multicast, link-local or reserved) in a `/8`–`/30` prefix. A compatible dual-stack profile may additionally contain `address6` in `/64`–`/126`; `dns` takes at most 4 IPv4 or IPv6 resolvers, none loopback, unspecified, multicast, link-local or reserved.

If the server hostname has several A/AAAA records, they are tried in DNS order: each must answer a probe handshake (3 s), so a dead record is skipped; if none answers, the first routable one is used and the client keeps retrying. This applies to both full-tunnel and `--socks` modes. A single address is not probed.

**When the network changes.** The client looks every second at the address that this computer would use to reach the server. If it is another one (cable to Wi-Fi, a new lease, back from suspend), the same session goes on from there and open connections survive. If the server does not answer for 25 s, or its port is closed for 16 s, the client starts a new session, which is enough after a restart of the server. If three attempts fail and the profile has a name instead of an IP, the name is looked up again, outside the tunnel (hosts file, then the DNS servers of the network, then `1.1.1.1` and `9.9.9.9`), and the next address is tried.

**When the server refuses the device.** If its credential expired or the device was revoked or removed, the server says so, the state becomes `degraded` with the reason, and the client tries again every minute.

**Clock.** The server accepts a handshake only if its time is after the previous one, so that a recorded one is useless. The client keeps the last time in `/var/lib/vpn4hound-cli` and never goes back, even if the clock does. Without that file (a new disk, another computer) a clock behind the last connection is refused: `diagnostics` on the server names the device. Set the clock, or give it a new key with `rotate-peer`.

Use one profile for each computer. Two that share one cut each other off, and the server reports it.

The client validates the profile, performs a real authenticated handshake and prints `VPN connected` only after receiving the server response. The console shows only that and the errors (the connection is lost, the server refuses this device, a packet does not fit); everything goes to `/var/log/vpn4hound-cli/client.log`, which starts again at 1 MiB and keeps the last four (`.1` to `.4`). Root and the group of the user who ran `sudo` can read it. `--verbose` shows it all on the console too. Status lines are versioned (`"schema": 1`) and written by a background thread from a bounded queue, as are log messages: a slow or closed stdout/stderr never stalls forwarding. Overflow drops the newest health event (counted in `telemetryDropped`/`logsDropped`); state changes wait up to 0.5 s for room. Health lines include counters (handshakes, rekeys, reconnects, tx/rx packets and bytes, drops by cause). Fields named like keys, tokens, cookies or command lines are redacted. States are `authenticating → connected → reconnecting → degraded → stopped`; each `VPN4HOUND_CLIENT_STATE` line carries `attempt`, `reason` and `nextRetry`, and a `VPN4HOUND_CLIENT_HEALTH` line follows every minute. Without a session, handshakes back off 1/2/4/8/16 s (±10 % jitter); after 5 unanswered attempts the state becomes `degraded` and retries continue every 16 s. Rekeys don't change the state, and responses to an older attempt are ignored. It reconnects after link loss and keeps routing into the tunnel while disconnected rather than falling back to ordinary Internet access. Ctrl+C, or closing the terminal, disconnects and removes its temporary configuration. Keep the process running while you use the VPN.

Full IPv4 is always enabled, even for an old profile containing `full_tunnel: false`. A profile with `address6` also installs a separate IPv6 TUN address and policy-table default route; the server must advertise and forward the same IPv6 subnet before IPv6 egress is considered supported. Without `address6`, IPv6 from host applications is blocked while connected. Policy routing covers applications on this host, including LAN destinations; local destination addresses and the VPN server transport address are exempt. With `--lan`, so is every network the main table reaches without its default route (printers, NAS, a LAN DNS resolver). Replies of the TCP services of this computer leave the way the connection came, so SSH sessions to it keep working: this covers services on ports below the ephemeral range (`net.ipv4.ip_local_port_range`, 32768 by default) and needs Linux 4.17. Those replies are therefore not hidden by the VPN. Connections this computer opens never qualify, including those from before the VPN started.

Other services must be named: `--serve 40000,5353/udp,60000-60010/udp` (`PORT[-PORT][/udp]`, TCP by default) leaves the replies of those ports outside the VPN, for example for mDNS, WireGuard or mosh. A UDP reply does not say which connection it belongs to, so **everything** that is sent from those UDP ports goes outside, whoever asked first. While the VPN is on, those UDP ports are reserved (`net.ipv4.ip_local_reserved_ports`), so that no other application gets one by chance.

 Routing priorities 1–5 and table 51820 must be unused; conflicts abort before any route changes. Existing rules/routes are never replaced or flushed. During setup failure and normal signal shutdown, only entries added by this client are removed. SIGKILL/power loss cannot run cleanup at that moment: every change is journaled first in `/run/vpn4hound-cli/undo.json` (root-only), and the next start, or `vpn4hound-cli --cleanup`, removes those leftovers (only the kinds of change that this client makes are replayed; a live instance blocks both). Until then the traffic stays blocked instead of leaving outside the VPN: the table of the tunnel has a second default route, to the loopback, which discards it. If a killed client left you without network and you do not want to connect again, run `sudo vpn4hound-cli --cleanup`; removing the package does it too.

The same command works when this PC also runs the server. Start the server listener first and use its local IP/domain in the peer. The CLI tunnels this host's applications, while the server's private gateway forwards their traffic through its normal Internet connection without looping into the CLI. The server itself never activates a client tunnel. On the same PC, Internet traffic still exits through that PC's connection; use another machine as the server to change the exit location. These policies use Linux's documented [`iif lo` selector](https://man7.org/linux/man-pages/man8/ip-rule.8.html) to distinguish local and forwarded packets.

When `resolvectl` is available, profile DNS (or defaults `1.1.1.1`, `9.9.9.9`) is assigned only to the temporary TUN with routing domain `~.` and reverted at exit. A failure while applying the settings to a working resolved aborts with a DNS-specific error after reverting them.

If `resolvectl` is missing, or `systemd-resolved` is stopped, a temporary file with the same servers and the search domains of this computer is mounted read-only over `/etc/resolv.conf`. The original is not touched and is back when the client ends; after a crash, the next start (or a reboot) removes the mount. There are two exceptions: if the profile has no `dns` and the resolver runs on this computer (dnsmasq, unbound), it stays; and if there is no `/etc/resolv.conf`, nothing changes. Persistent connection profiles are never rewritten. Upstream reference: [systemd per-link DNS configuration](https://www.freedesktop.org/software/systemd/man/latest/resolvectl.html).

**Panel of the server.** A profile can carry the name of the panel inside the tunnel (`vpn.internal`) and its private CA. While connected, the client puts that zone first in the DNS search, saves the CA in `/run/vpn4hound-cli/panel-ca.pem` and prints that address once connected. Only the private DNS of the server knows the name: a profile without `dns` (made before 0.15) asks the server first and the public ones after it; one with a DNS of its own gets a warning, and `vpn4hound-server view NAME` gives it again. `vpn4hound-cli ca` trusts that CA (next paragraph). Profiles with a `panel` block need this version of the client or a newer one.

**Trusting a CA of the server in the whole computer.** Run `vpn4hound-server ca` on the server and copy what it shows: the certificate, or the command in one line that it ends with. On this computer (without sudo; it asks for it):

```sh
vpn4hound-cli ca            # paste it, or: ca "-----BEGIN CERTIFICATE-----…", ca FILE, ca phone.json
vpn4hound-cli ca --remove phone.json
```

It prints the SHA-256 to compare with that of the server, and covers:

- the system store (curl, git, apt, Go and most programs), and Java if it comes from the Debian packages;
- Firefox, LibreWolf, Thunderbird, Chrome and Chromium of your user, also as snap or flatpak (NSS, with `certutil` of libnss3-tools). Firefox also gets `network.http.http3.disable_when_third_party_roots_found` in its `user.js`, without which it does not use HTTP/3 with a private CA. Quit the browser and open it again;
- Node.js, and Python and Ruby with their own list, by `NODE_EXTRA_CA_CERTS`, `REQUESTS_CA_BUNDLE` and `SSL_CERT_FILE` in `/etc/environment`, from the next time you sign in. Values that you set stay.

Not covered: programs with a list inside or that pin certificates (some Electron and mobile apps), Java installed by hand, containers, and the browsers of other users (each runs it once). Whoever has the private key of a CA that you trust can pretend to be any site for this computer: trust only that of your server. `--trust-panel phone.json` and `--untrust-panel` do the same as `ca phone.json`.

The public MITM CA is separate from VPN authentication. Trust it explicitly in a test browser only if you intend to inspect compatible HTTPS through the server. VPN transport does not require installing a CA, and full routing does not decrypt every protocol.

## Optional manual SOCKS mode

To route only selected browser applications, on the same PC or a separate client:

```sh
vpn4hound-cli /secure/path/phone.json --socks
```

This preserves the former `browser-connect` tooling in the independent client. It creates an isolated network namespace/TUN and local SOCKS5 listener without changing host VPN routes. It never launches, detects/restarts or stops a server. Keep its terminal/lifetime pipe open. It prints its address, and `VPN connected` after a real handshake:

```text
SOCKS5 proxy: 127.0.0.1:49152
VPN connected
```

The port is allocated dynamically. For programs, `--verbose` adds `VPN4HOUND_CLIENT_STATE {"status":"connected",...,"proxyPort":49152,...}` on stdout. Configure the server web inspector's **Settings → External SOCKS** with that listener address when it runs on the same machine. A SOCKS availability check alone does not prove a VPN connection. This optional application mode is not a system-wide full tunnel.

## Tests

```sh
cargo test                     # unit tests: no privileges, no network changes
cli/scripts/run_integration.sh # real TUN, routes and handshake in a disposable namespace
cli/scripts/run_acceptance.sh  # both, plus the crypto benchmark (what CI runs)
```

The integration tests run real client processes against a minimal in-test server inside an ephemeral user+network namespace (`unshare --user --map-root-user --net`), so no sudo is needed and the host's routes, DNS and services are never touched. They need `unshare`, `iproute2` (assertions only), access to `/dev/net/tun` and unprivileged user namespaces; on Ubuntu 24.04+ also run `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`. `resolvectl` is replaced by a logging stub, because its D-Bus call would reach the host's systemd-resolved. Coverage case by case: [docs/acceptance.md](docs/acceptance.md).

Treat peer JSON as a credential: it contains the client's private key. It is ignored by Git alongside PEM and key files.
