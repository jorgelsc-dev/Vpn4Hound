# Client context

- Rust, crate `vpn4hound-cli` (executable `vpn4hound-cli`), migrated from Python on 2026-12-26. Dependencies: `libc` and `wsbuilder` only. Shared code is in `../common` (`vpn4hound-common`): wire crypto, control envelopes, rtnetlink, downloads, updates.
- `src/client.rs`: session state machine, all I/O behind the `Link` trait (tests use a fake clock and socket). `src/transport.rs`: endpoint choice, following the network, looking the server up again, handshake times on disk. `src/names.rs`: small DNS client. `src/connect.rs`: routing plan, crash journal (`/run/vpn4hound-cli/undo.json`, still reads journals of the Python version), DNS, main loop. `src/socks.rs`: isolated SOCKS mode; `unshare` affects only the calling thread, so VPN sockets must be opened by threads spawned after it.
- `src/trust.rs` (from Sniff4Hound): `--trust-panel`/`--untrust-panel` put the panel CA of the profile in NSS of the user (certutil) and, via sudo `--system-store`, in `/usr/local/share/ca-certificates`. `connect.rs` writes it to `/run/vpn4hound-cli/panel-ca.pem` and puts the panel zone first in the DNS search. Profiles may have `panel {name, domain, ca}` (`common/src/profile.rs`); older clients refuse them.
- `src/tun.rs`: `IFF_TUN_EXCL`, never persistent. `src/telemetry.rs`: bounded queues for STATE/HEALTH lines (schema 1) and logs. `src/attribution.rs`: best-effort flow owner, off the packet path.
- Keys and nonces come from `crypto::random` (getrandom(2)), never from `wsbuilder::crypto::random_bytes`, which has a weak fallback.
- Debug builds read `VPN4HOUND_TEST_DEAD`, `VPN4HOUND_TEST_JOURNAL` and `VPN4HOUND_TEST_STATE` for the integration tests; release builds ignore them.
- Version: `VPN4HOUND_VERSION` at build time (`packaging/build_deb.sh`), otherwise `dev`.
- Tests: `cargo test`, `scripts/run_integration.sh`. Do not run real VPNs, change routes, trust or services, or print real credentials during development.
