# Vpn4HoundCli

Independent Linux client for [Vpn4HoundServer](../Vpn4houndServer/README.md). No Electron, server package or server management code is required.

## Install

Requires Linux, Python 3.12+, `/dev/net/tun`, sudo and Python `cryptography`. Interfaces, addresses, routes and policy rules are managed through rtnetlink directly (`vpn4hound_cli/netlink.py`, stdlib only); iproute2 is not used. The only external command is `resolvectl` for per-link DNS, because systemd-resolved is configured over D-Bus; missing permissions are reported as `CAP_NET_ADMIN` errors. The tested privileged backends and deliberate failure behavior on unsupported platforms are documented in [`docs/platforms.md`](docs/platforms.md). On a fresh client machine:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -e .
```

The isolated environment prepared in this checkout reuses already installed local dependencies without downloading them. Installation alone does not change routes, DNS, certificates or services.

## Connect

Start the VPN in the server's web panel. Create a peer with the server's reachable IP/domain and UDP port, then download its JSON and transfer it securely to the client machine.

```sh
.venv/bin/Vpn4HoundCli
[peer file or URL] > /secure/path/phone.json
```

Or supply it directly:

```sh
.venv/bin/Vpn4HoundCli /secure/path/phone.json
```

The command requests sudo for TUN and temporary routes. A bare server IP does not provide authentication keys: use the downloaded JSON. An explicitly supplied HTTPS profile URL also works, with normal TLS validation; HTTP is allowed only on localhost for local tooling. A redirect chain that starts on HTTPS must stay on HTTPS (no downgrade to local HTTP), and at most 3 redirects are followed. No public remote peer-download server is created automatically.

Local profile files must be regular files owned by you (or root) with mode `0600`; anything readable or writable by group/others is refused with a `chmod 600` hint, and the key is never printed. To avoid file permissions entirely, serve the profile over an HTTPS URL instead.

Profile validation mirrors the server: `mtu` is 576–9000 (every packet gains 57 bytes of crypto/UDP/IPv4 overhead, so the network path to the server must carry the tunnel MTU plus 57; the default 1380 fits ordinary 1500-byte paths). A packet that is too big for the path is dropped with a warning that suggests a lower `mtu`. `address` must be an assignable IPv4 host (not network/broadcast, unspecified, loopback, multicast, link-local or reserved) in a `/8`–`/30` prefix. A compatible dual-stack profile may additionally contain `address6` in `/64`–`/126`; `dns` takes at most 4 IPv4 or IPv6 resolvers, none loopback, unspecified, multicast, link-local or reserved.

If the server hostname has several A/AAAA records, they are tried in DNS order: each must answer a probe handshake (3 s), so a dead record is skipped; if none answers, the first routable one is used and the client keeps retrying. This applies to both full-tunnel and `--socks` modes. A single address is not probed.

The client validates the profile, performs a real authenticated handshake and prints `VPN connected` only after receiving the server response. Status lines are versioned (`"schema": 1`) and written by a background thread from a bounded queue, as are log messages: a slow or closed stdout/stderr never stalls forwarding. Overflow drops the newest health event (counted in `telemetryDropped`/`logsDropped`); state changes wait up to 0.5 s for room. Health lines include counters (handshakes, rekeys, reconnects, tx/rx packets and bytes, drops by cause). Fields named like keys, tokens, cookies or command lines are redacted. `scripts/bench_dataplane.py` reports per-packet p50/p95/p99, CPU and memory with healthy vs. stalled telemetry. States are `authenticating → connected → reconnecting → degraded → stopped`; each `VPN4HOUND_CLIENT_STATE` line carries `attempt`, `reason` and `nextRetry`, and a `VPN4HOUND_CLIENT_HEALTH` line follows every 5 s. Without a session, handshakes back off 1/2/4/8/16 s (±10 % jitter); after 5 unanswered attempts the state becomes `degraded` and retries continue every 16 s. Rekeys don't change the state, and responses to an older attempt are ignored. It reconnects after link loss and keeps routing into the tunnel while disconnected rather than falling back to ordinary Internet access. Ctrl+C disconnects and removes its temporary configuration. Keep the process running while you use the VPN.

Full IPv4 is always enabled, even for an old profile containing `full_tunnel: false`. A profile with `address6` also installs a separate IPv6 TUN address and policy-table default route; the server must advertise and forward the same IPv6 subnet before IPv6 egress is considered supported. Without `address6`, IPv6 from host applications is blocked while connected. Policy routing covers applications on this host, including LAN destinations; local destination addresses and the VPN server transport address are exempt. Routing priorities 1–2 and table 51820 must be unused; conflicts abort before any route changes. Existing rules/routes are never replaced or flushed. During setup failure and normal signal shutdown, only entries added by this client are removed. SIGKILL/power loss cannot run cleanup at that moment: every change is journaled first in `/run/vpn4hound-cli/undo.json` (root-only), and the next start removes those leftovers before connecting (only `ip … del` and `resolvectl revert` entries are replayed; a live instance blocks the start).

The same command works when this PC also runs the server. Start the server listener first and use its local IP/domain in the peer. The CLI tunnels this host's applications, while the server's private gateway forwards their traffic through its normal Internet connection without looping into the CLI. The server itself never activates a client tunnel. On the same PC, Internet traffic still exits through that PC's connection; use another machine as the server to change the exit location. These policies use Linux's documented [`iif lo` selector](https://man7.org/linux/man-pages/man8/ip-rule.8.html) to distinguish local and forwarded packets.

When `resolvectl` is available, profile DNS (or defaults `1.1.1.1`, `9.9.9.9`) is assigned only to the temporary TUN with routing domain `~.` and reverted at exit. If `resolvectl` is missing, or installed but `systemd-resolved` is stopped or unreachable, the client logs a warning and the current resolver is reached through the VPN; a failure while applying the settings to a working resolved aborts with a DNS-specific error after reverting them. In the fallback case: a LAN-only DNS resolver may be unreachable, so configure a DNS server reachable from the server side. The client never rewrites resolv.conf or persistent connection profiles. Upstream reference: [systemd per-link DNS configuration](https://www.freedesktop.org/software/systemd/man/latest/resolvectl.html).

The public MITM CA is separate from VPN authentication. Trust it explicitly in a test browser only if you intend to inspect compatible HTTPS through the server. VPN transport does not require installing a CA, and full routing does not decrypt every protocol.

## Optional manual SOCKS mode

To route only selected browser applications, on the same PC or a separate client:

```sh
.venv/bin/Vpn4HoundCli /secure/path/phone.json --socks
```

This preserves the former `browser-connect` tooling in the independent client. It creates an isolated network namespace/TUN and local SOCKS5 listener without changing host VPN routes. It never launches, detects/restarts or stops a server. Keep its terminal/lifetime pipe open. After a real handshake, stdout includes:

```text
VPN4HOUND_CLIENT_STATE {"status":"connected",...,"proxyHost":"127.0.0.1","proxyPort":49152,...}
```

The port is allocated dynamically; read the actual `proxyPort`. Configure the server web inspector's **Settings → External SOCKS** with that listener address when it runs on the same machine. A SOCKS availability check alone does not prove a VPN connection. This optional application mode is not a system-wide full tunnel.

## Tests

```sh
.venv/bin/python -m pytest -q
```

Tests use temporary profiles and mocked TUN/routes/DNS/process calls. The optional interoperability test loads the sibling server's crypto module when available; the installed client has no server dependency. No real VPN, system CA or production routes are touched by these tests.

### Acceptance

`scripts/run_acceptance.sh` runs unit, namespace integration and benchmark; CI runs it on every push. Case-by-case coverage, required permissions, unsupported cases and the performance baseline are in [docs/acceptance.md](docs/acceptance.md).

### Integration tests (opt-in)

```sh
scripts/run_integration.sh
```

Runs real client subprocesses against a minimal in-test server inside an ephemeral user+network namespace (`unshare --user --map-root-user --net`), so no sudo is needed and the host's routes, DNS and services are never touched. Covers: real handshake, IPv4 traffic through the TUN, IPv6 prohibit rule, link loss with routes kept and reconnection, cleanup after SIGTERM, TUN name collision, and SOCKS5 (remote DNS, 64-connection limit, refusal while the link is down, exit when the lifetime pipe closes).

Requirements: Linux, `unshare` (util-linux), `iproute2` (test assertions only; the client runs with a `PATH` holding just the `resolvectl` stub), `/dev/net/tun` accessible to your user, and unprivileged user namespaces enabled. On Ubuntu 24.04+ (including GitHub Actions) also run `sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`. The tests refuse to run outside a fresh namespace, and `resolvectl` is replaced by a logging stub because its D-Bus call would reach the host's systemd-resolved; real `resolvectl` behaviour stays covered only by the mocked unit tests.

Treat peer JSON as a credential: it contains the client's private key. It is ignored by Git alongside PEM/key files. The repository is initialized without commits.
