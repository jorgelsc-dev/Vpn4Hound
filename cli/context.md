# Independent client context

- Runtime: `vpn4hound_cli`, executable `Vpn4HoundCli`, dependency cryptography only. Linux/Python 3.12+.
- Minimal workflow: launch, enter peer JSON path or HTTPS URL, validate, request sudo, full IPv4 connect; no server lifecycle or Electron.
- `client.py` owns the handshake loop, temporary policy routing (priorities 1–2/table 51820), IPv6 prohibit rule, per-link resolved DNS and cleanup. Existing routing resources are checked first and never replaced. A real handshake reports connected; link loss reconnects without removing full routes.
- Rules select locally generated packets with `iif lo`; forwarded traffic retains normal routing. This permits a full client on the same PC as the server's isolated gateway without feeding server egress back into the client. No mandatory SOCKS fallback for local endpoints. Same-host and remote-client integration tests live in the sibling server's `scripts/e2e_server_isolation.py` and use disposable user/network/mount namespaces only.
- `tun.py` creates the TUN with `IFF_TUN_EXCL` and no `IFF_PERSIST`: an existing interface of that name is refused (never reused/reconfigured) and closing the fd destroys only our own TUN.
- `browser_client.py` preserves manual isolated SOCKS functionality with optional `--socks` and stdout `VPN4HOUND_CLIENT_STATE`/`proxyPort`. It never restarts a local server.
- `config.py` validates schema/keys/address/interfaces and securely loads bounded JSON from file/HTTPS (HTTPS origins stay HTTPS across ≤3 redirects; local HTTP only as the initial origin). Old split profiles normalize to full without rewriting their source. Local profiles must be regular files, owned by the user/root (`SUDO_UID` trusted only as root), mode with no group/other bits (checked on the opened fd). A server IP alone is not a credential.
- `crypto.py` shares the server wire protocol. Keep both implementations compatible; tests include independent client/server interoperability when the sibling checkout exists.
- Tests mock route/TUN/DNS changes and use temporary secrets. Do not run real VPNs, change routes/trust/services, print real credentials or commit during development. Use apply_patch for edits.
