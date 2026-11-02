# Linux native-operation boundary

Vpn4hound does not execute a shell and never interpolates configuration into a command string. Linux TUN/TAP
ioctls live in `tunnel/tun.py`; the remaining namespace, route and netfilter operations cross the single
`tunnel/native.py::NativeOps` boundary as validated argv arrays. Only `ip`, `iptables` and `ip6tables` are
allowlisted. Interface names, addresses and prefixes are validated before that boundary.

The supported baseline is Ubuntu 24.04's `iproute2` 6.1+ and `iptables-nft` 1.8.9+. They are platform adapters,
not application policy: rules are tagged `vpn4hound`, recorded as they are installed, removed in reverse order,
and cleanup never flushes a table, replaces a default route or touches host DNS. Partial namespace, link, TUN,
forwarding or NAT failures exercise the same rollback path as normal shutdown.

Netlink can replace `ip` behind `NativeOps` without changing the application. Netfilter NAT remains an explicit
Linux dependency until Python's standard library exposes a stable nftables/netfilter API; invoking nft directly
would merely exchange one audited external adapter for another. CI and the namespace E2E test verify the declared
backend, unchanged parent routes/rules/DNS and owned-resource cleanup.
