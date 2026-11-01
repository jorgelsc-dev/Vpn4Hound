# WSBuilder capability matrix for the Server

Verified against the installed WSBuilder package on 2026-11-01. The project
dependency remains the declared `wsbuilder[tls,mdns]==1.3.0`; the local runtime
reported `0.25.9.dev0`, so CI must verify the pinned release before relying on
any API below.

| Server need | Verified API | Current use | Integration decision |
| --- | --- | --- | --- |
| HTTP request/response | `wsbuilder.App`, `wsbuilder.Request`, `wsbuilder.Response` | Inspector app and mobile stream | Reuse for the administrative API after route/auth parity tests |
| HTTP serving | `wsbuilder.server.HTTPServer` | Inspector/mobile code | Replace `http.server.ThreadingHTTPServer` only after lifecycle and error tests |
| WebSocket control | `wsbuilder.ws.WebSocket`, `handshake_websocket_with_options`, frame helpers | Inspector app | Use for health/control notifications; keep VPN data on the encrypted transport |
| DNS server | `wsbuilder.dns.LocalDNSServer` and `QTYPE_*`/`RCODE_*` constants | No Server DNS listener yet | Adapt `vpn4hound.tunnel.dns.DNSManager` as the policy/zone backend |
| ORM/SQLite | `wsbuilder.orm.Database`, `Model`, `Transaction`, `create_tables` | No Server ORM integration | Verify transactions/migrations before storing policy/DNS/cache metadata |
| Cache | `wsbuilder.cache.Cache`, `SQLiteMemoryCache`, `install_cache` | No HTTP response cache before #20 | Keep RFC cache semantics in the Server adapter; use WSBuilder only for storage if its eviction semantics fit |
| Tasks | `wsbuilder.tasks.TaskManager` | No Server task manager | Use only for control/analysis jobs, never forwarding or mandatory policy decisions |
| Metrics | `wsbuilder.metrics.AppMetrics`, `install_metrics` | Inspector has separate diagnostics | Bridge aggregate Server counters without putting metrics writes in the packet path |
| Security/rate limiting | `wsbuilder.security.SecurityPolicy`, `ACLRule`, `install_security` | Server panel has its own RBAC/session layer | Compare policy semantics before consolidating; do not regress existing role checks |
| Logs | `wsbuilder.logs.NDJSONLog` | Inspector log setup uses it | Reuse only if private permissions, rotation and redaction remain equivalent |

## Non-negotiable boundaries

- WSBuilder is not assumed to be the VPN packet transport. The authenticated
  UDP transport remains the data plane.
- No ORM, DNS lookup, cache write, task dispatch or log write is allowed for
  every forwarded packet.
- The Server administrative API must preserve Host/Origin checks, RBAC,
  revocable sessions, body limits, audit redaction and rollback behavior.
- A migration must be reversible. The standard-library service remains the
  fallback until parity tests pass.

## Next migration slices

1. Add an adapter-level contract test for the existing management routes and
   role matrix.
2. Run the adapter against `wsbuilder.server.HTTPServer` with the same loopback
   binding, token bootstrap and shutdown semantics.
3. Add WebSocket health notifications only after authentication and frame-size
   limits are covered.
4. Connect the DNS manager and HTTP cache through explicit adapters; do not
   import WSBuilder storage into the forwarding loop.
5. Pin and test the declared WSBuilder release in CI; fail the build if the
   imported API differs from this matrix.
