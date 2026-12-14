# WSBuilder capability matrix (client)

Audited: **wsbuilder 2.1.0** (MIT, no runtime dependencies), as pinned by the server
(`server/pyproject.toml`: `wsbuilder[tls,mdns]==2.1.0`). Audit date: 2026-12-13 (previous: 1.3.0, 2026-11-01).
`tests/test_wsbuilder_audit.py` fails when the installed version differs, forcing a re-review.

Evidence was gathered by importing the package and reading its source; nothing below is assumed
from module names alone.

## Matrix

| Client requirement | Real WSBuilder API | Fit | Client decision | Test / fallback |
|---|---|---|---|---|
| Packet tunnel, TUN, addresses, MTU | none | ❌ | stdlib `fcntl`/`os` (`tun.py`) | unit + namespace integration |
| Routes, policy rules, netns | none (no netlink) | ❌ | currently `iproute2` via `tun.sh`; native netlink is #10 | integration suite |
| Temporary DNS on the TUN | `dns.LocalDNSServer` is an authoritative UDP *server*, not a resolver configurator | ❌ | `resolvectl` per link (`_configure_dns`) | unit (mocked) |
| Wire protocol, handshake, AEAD | none | ❌ | `crypto.py` (`cryptography`), shared with the server | `test_crypto`, `test_interop` |
| Post-quantum key exchange | `wsbuilder.pqc` (2.x): ML-KEM/ML-DSA in pure Python, **documented as not constant time** | ❌ | VPN handshake uses ML-KEM-768 from `cryptography` (OpenSSL, constant time) | `test_crypto`, `test_interop` |
| Versioned control-plane contracts | none (HTTP/WS framework only) | ❌ | own stdlib package when #11 is done; must be shared with the server | — |
| Device identity, rotation, revocation | `pki.CertificateAuthority`/`CertificateManager`: X.509 TLS material for HTTPS servers | ⚠️ | not reused: VPN identity is X25519 keys; mixing it with the TLS/inspection CA is explicitly forbidden (#13) | — |
| Async logs off the hot path | `logs.NDJSONLog`: opens and appends the file **synchronously per record**, no queue/thread | ⚠️ | allowed only off the hot path (behind our own bounded queue, #16) | — |
| Metrics | `metrics.AppMetrics`: HTTP/WS/TCP counters for an `App` (requests, status, paths) | ⚠️ | no VPN counters (handshake, drops, rekey); would need `set_extra_snapshot_provider` + an `App` to serve it | — |
| Background tasks / bounded queues | `tasks.TaskManager`: `max_concurrent` semaphore and, since 2.x, `max_pending_tasks` | ⚠️ | candidate for #16; the data plane keeps its own bounded queue (`telemetry.py`) | — |
| TTL cache (flow → process attribution) | `cache.Cache`: thread-safe in-memory SQLite with TTL, `max_entries`/`max_bytes` | ✅ candidate | evaluate for #14 outside the hot path; a dict with TTL may be enough | — |
| Security policy (allow/deny) | `security.SecurityPolicy`/`ACLRule`: HTTP request ACL (methods, paths, CIDRs) | ⚠️ | not a packet/flow policy engine | — |
| ORM / migrations | `orm.Model`, `Database` | ❌ for the client | the client has no persistent store; the data plane must never touch an ORM | — |
| Local admin/health endpoint | `App`, `HTTPServer`, `ws.WebSocket` | ✅ candidate | only if a local API is required; not today (state goes to stdout) | — |

## Decisions

- **No new dependency.** Nothing the client needs today is provided by WSBuilder in a usable
  form; the client keeps `cryptography` as its only dependency (`test_package_has_no_server_dependency`).
- WSBuilder is **not** treated as a packet tunnel, PKI for VPN identity, DNS resolver configurator
  or migration tool.
- Candidates (`Cache`, `App` for a local health API, `TaskManager` behind our own bounded queue)
  are adopted only when the issue that needs them (#14, #15, #16) lands, pinned to the audited
  version, with a test and a stdlib fallback when the package is absent.

## Client-server contracts to settle before changing the wire protocol

1. Message types and framing (`MSG_INIT/RESP/DATA`, `DATA_HDR`, AEAD tag) — `crypto.py` in both repos.
2. Anti-replay: handshake timestamp (ns) monotonic per peer, kept by the server.
3. Peer profile JSON schema (`config.FIELDS`) and its ranges (prefix /8–/30, MTU 576–9000, ≤4 DNS).
4. Version/capability negotiation: **does not exist**; required by #11/#12 before any new frame type.

## Incremental integration and rollback

1. Add a capability flag in the profile/handshake (#11) while keeping v1 frames as default.
2. Introduce each WSBuilder component behind a client-side interface with a stdlib fallback.
3. Rollback = remove the optional import; the v1 data path never depends on WSBuilder.

## Open risks / pending decisions (spec section 19)

- WSBuilder is mandated as the main technology, but it has no networking primitives for a VPN
  client; the mandate can only apply to auxiliary layers (local API, cache, tasks, logs).
- Synchronous `NDJSONLog` (still per-record append in 2.1.0) conflicts with the
  "no blocking in the data plane" requirement unless wrapped.
- Windows support (#17) has no WSBuilder counterpart; it depends on OS APIs/drivers (e.g. Wintun).
