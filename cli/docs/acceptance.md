# Client acceptance matrix

Reproduce everything with `cli/scripts/run_acceptance.sh`; CI runs the same script. Statuses: **covered** (automated test), **partial** (part automated, rest stated), **unsupported** (reason and current safe behaviour given).

| Suite | Needs | Touches the host |
|---|---|---|
| Unit (`cargo test`) | nothing; loopback sockets only | no |
| Integration (`cli/tests/integration.rs`) | unprivileged user + network namespaces, `/dev/net/tun`; refuses to run otherwise | no (ephemeral netns; `resolvectl` stubbed, client `PATH` holds only that stub) |
| Benchmark (`cli/examples/bench.rs`) | nothing | no |

| Case | Status | Evidence |
|---|---|---|
| Wire compatibility with the Python version | covered | `known_answer_from_the_python_implementation` (frozen vector) |
| Connect / disconnect, cleanup | covered | `full_tunnel_handshake_traffic_and_cleanup` |
| Network loss, server down, reconnect | covered | `link_loss_keeps_routes_and_reconnects`, `backoff_grows_then_degrades_and_a_connection_resets_it` |
| Server restarted, moved to another IP | partial | the state machine and the search are unit tested in `client.rs` and `transport.rs`; checked by hand with real programs in namespaces |
| Clock that goes back | covered | tests of `Stamps` in `transport.rs`; `a_clock_that_went_back_is_told_from_a_repeated_message` in the server |
| Incoming SSH while connected | covered | `a_remote_client_is_served_inspected_and_cleaned_up` in `server/tests`; `only_replies_and_the_chosen_networks_leave_outside` |
| Closed terminal (SIGHUP) | covered | end of `link_loss_keeps_routes_and_reconnects` |
| Late handshake response | covered | `a_late_response_to_an_older_attempt_is_ignored` |
| Wi-Fi change / suspend | partial | a new address is covered by `a_remote_client_is_served_inspected_and_cleaned_up`; a real suspend is not automated |
| Reboot / SIGKILL, orphan repair, second instance | covered | `leftovers_of_a_killed_run_are_repaired`, journal tests |
| MTU too big / EMSGSIZE | covered | `oversized_packets_warn_once_and_other_errors_surface`; full-MTU packet in the integration suite |
| PMTUD on a real path | unsupported | oversize packets are dropped and a lower `mtu` is suggested |
| IPv6 / dual-stack | partial | routing plan and profile validation are unit tested; IPv6 blocking runs on real kernels that have IPv6 |
| DNS leaks | partial | per-link configuration asserted through a stub; a real systemd-resolved is not exercised. Without it: `without_systemd_resolved_the_resolver_changes_until_the_end` |
| Services reached from outside (`--serve`) | partial | rules and reserved ports in `full_tunnel_handshake_traffic_and_cleanup`; the traffic was checked by hand |
| SOCKS: remote DNS, half-close, limit, link-down refusal, parent exit | covered | `socks_remote_dns_limit_link_loss_and_parent_exit` |
| Replay, tampering, malformed datagrams | covered | `common/src/crypto.rs`, `garbage_and_replays_are_dropped` |
| Dead or stalled telemetry consumer | covered | `cli/src/telemetry.rs` |
| Existing interface / routing conflicts untouched | covered | `an_existing_interface_or_policy_is_left_untouched` |
| Unsafe profile files, URLs, values | covered | `cli/src/config.rs` |
| Upgrade from the Python package | covered | `packaging/cli/postinst` removes the old venv |
| Windows / other platforms | unsupported | Linux only |
