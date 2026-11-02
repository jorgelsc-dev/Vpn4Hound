# Server QA matrix

Every row names where it is verified. "Unit" runs in `pytest -q` (CI); "E2E" is
`unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py [--same-host [--client-first] | --mixed-clients]`
(needs the sibling `Vpn4houndCli`, unprivileged user namespaces and no root; it creates only disposable
namespaces and asserts their cleanup plus unchanged parent routes/rules/DNS).

| Area | Verified by |
|---|---|
| Handshake, anti-replay (Msg1 skew, persisted high-water mark), rate limits | Unit `test_server_logic.py` |
| Revoked/expired/rotated credentials | Unit `test_server_logic.py`, `test_qa_degradation.py` |
| Truncated, tampered, replayed data frames | Unit `test_qa_degradation.py` |
| TUN queue full, mirror saturated (counted, forwarding continues) | Unit `test_qa_degradation.py` |
| Policy enforcement under load, no host firewall | Unit `test_policy.py`, `test_qa_degradation.py` |
| IPv4/IPv6/dual-stack parsing, anti-spoofing per family | Unit `test_dual_stack.py`, `test_server_network.py` |
| Fragmentation (48 KiB UDP), ICMP, 1 MiB HTTPS, DNS round trip | E2E |
| Server DNS: private zone, split, failover, TTL, rebinding, malformed | Unit `test_dns_service.py`; E2E |
| HTTP cache: no-store/private/no-cache/Vary/ETag/purge/isolation | Unit `test_http_cache.py` |
| TLS inspection, bypass list, pinning-style passthrough + key log, QUIC block, CA rotation | Unit `test_protocols.py`, `test_ca_lifecycle.py`; E2E |
| Snapshots, staged change, watchdog rollback, crash recovery of owned network | Unit `test_snapshots.py`, `test_changes.py` |
| Evidence seal, PCAPNG, redaction, quota, isolated replay | Unit `test_evidence.py` |
| Storage quotas and global alert | Unit `test_diagnostics.py`, `test_mitm.py` |
| Host cleanup (owned rules only, forwarding restored) | E2E final step |
| Data-path performance | `scripts/bench_gateway.py` (CI artifact `gateway-baseline`) |

## Performance baseline

`scripts/bench_gateway.py` drives the real `Server` in memory (handshake, decrypt, anti-spoofing, 50 policy rules,
TUN write to a drained pipe) and prints p50/p95/p99 latency, packets/s, Mbit/s, CPU, peak RSS and drop counters.
It fails if an unsaturated path drops anything. Compare runs on the same machine with
`--baseline previous.json --tolerance 0.3`; thresholds come from these measurements, not invented SLAs.
Reference run (2026-11-01, developer laptop, Python 3.12, 1200-byte packets): p50 77 µs, p95 107 µs,
p99 166 µs, ~13 000 packets/s (~125 Mbit/s) on one core.

## Not automated here

- Reconnection backoff 1/2/4/8/16 s, Wi-Fi change and suspend/resume are client behaviour (Vpn4houndCli) and need
  real hardware; the server side (authenticated roaming changes the reply path, unauthenticated packets cannot)
  is unit-tested.
- MTU/PMTUD against real middleboxes and real-Internet DNS leaks need a manual run on the target network.
- The E2E is not in CI: GitHub's Ubuntu 24.04 restricts unprivileged user namespaces and the client lives in a
  separate repository.
