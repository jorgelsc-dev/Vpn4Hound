# Client acceptance matrix

Reproduce everything with:

```sh
scripts/run_acceptance.sh
```

It runs the unit suite, the namespace integration suite and the data-plane benchmark. CI runs the
same script (`.github/workflows/acceptance.yml`). Statuses: **covered** (automated test),
**partial** (part automated, rest stated), **unsupported** (the client does not do it; reason and
current safe behaviour given).

## Permissions by suite

| Suite | Needs | Touches the host |
|---|---|---|
| Unit (`tests/test_*.py` except integration) | nothing; netlink, TUN, resolvectl and sockets mocked or loopback only | no |
| Integration (`tests/test_integration.py`) | unprivileged user + network namespaces, `/dev/net/tun`; refuses to run otherwise | no (ephemeral netns; `resolvectl` stubbed, client `PATH` holds only that stub) |
| Benchmark (`scripts/bench_dataplane.py`) | nothing | no |

## Cases

| Case | Status | Evidence |
|---|---|---|
| Connect / disconnect, cleanup | covered | `test_full_tunnel_handshake_traffic_and_cleanup` (real kernel) |
| Network loss, server down, reconnect | covered | `test_link_loss_keeps_routes_and_reconnects`, `test_network_down_during_handshake_does_not_crash`, backoff tests in `test_recovery.py` |
| Late/stale handshake response | covered | `test_late_response_from_an_older_attempt_is_ignored` |
| Wi-Fi change / suspend | partial | send errors and silence are simulated (`test_network_down_during_handshake_does_not_crash`, DEAD timeout); a real suspend or interface swap is not automated |
| Reboot / SIGKILL, orphan repair | covered | `test_sigkill_leftovers_are_repaired_on_next_start` (real kernel), journal tests |
| IPv4 traffic, full-MTU packet | covered | `test_full_tunnel_handshake_traffic_and_cleanup` (1380-byte packet) |
| MTU too big / EMSGSIZE | covered | `test_emsgsize_drops_the_packet_and_warns_once_with_a_hint`; MTU range tests |
| PMTUD / fragmentation on a real path | unsupported | no ICMP "frag needed" is synthesized toward the TUN; oversize packets are dropped and a lower `mtu` is suggested |
| IPv6 / dual-stack | partial | client accepts `address6`, AAAA endpoints, IPv6 DNS and dual-family policy routing; end-to-end server egress remains unsupported until the server's IPv6 gateway/NAT is enabled. IPv4-only profiles continue to block IPv6 with `EACCES` while connected (`test_full_tunnel_handshake_traffic_and_cleanup`) |
| DNS leaks | partial | per-link resolved config + `~.` routing domain asserted via stub; resolver behaviour of a real systemd-resolved is not exercised (its D-Bus would reach the host) |
| SOCKS: remote DNS, limit, link-down refusal, parent exit | covered | `test_socks_remote_dns_limit_link_loss_and_parent_exit` |
| Replay, tamper, out-of-order, malformed datagrams | covered | `test_crypto.py`, `test_malformed_and_replayed_datagrams_are_dropped_without_crashing` |
| Revoked / expired credentials | unsupported | no credential lifecycle yet (#13, needs server); unknown keys are rejected by the server handshake (`test_unknown_peer_and_handshake_replay`) |
| Policy decisions with metadata present / absent / unknown | unsupported | no process attribution or policy engine in the client (#14) |
| Telemetry queue saturation, dead consumer | covered | `test_telemetry.py` |
| No shell, firewall or permanent DNS/route changes | covered | `test_no_shell_firewall_or_permanent_dns_changes_in_the_code` (static), client runs without iproute2 in `PATH` (integration) |
| Existing interface / routing conflicts untouched | covered | `test_existing_interface_is_left_untouched`, `test_full_tunnel_refuses_existing_policy_without_changing_routes` |
| Unsafe profile files, URLs, values | covered | permission, redirect and validation tests in `test_client.py` |
| Windows / other platforms | unsupported | Linux only (#17); non-Linux fails before any change |

## Baseline

`scripts/bench_dataplane.py` (20 000 × 1380-byte packets, real ChaCha20-Poly1305, one health
event per 10 packets to stress the queue). Reference run on the development machine
(Python 3.14, x86-64), 2026-11-01:

| Telemetry | p50 µs | p95 µs | p99 µs | CPU s | peak KiB | dropped |
|---|---|---|---|---|---|---|
| healthy | 6.1 | 72.1 | 76.3 | 0.30 | 815 | 0 |
| stalled | 6.3 | 75.9 | 79.1 | 0.30 | 1213 | 976 |

p95/p99 are dominated by the stress health event; throughput over a real network and reconnect
timing under load are not benchmarked.
