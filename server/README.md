# Vpn4HoundServer

Linux VPN server, browser control panel and traffic inspector. The independent client lives in [Vpn4houndCli](../Vpn4houndCli/README.md). Electron is separate and is never launched by the server.

## Install

Python 3.12+, Linux `/dev/net/tun`, `iproute2` 6.1+ and `iptables-nft` 1.8.9+ are required. These operations cross
the audited, argv-only boundary documented in [docs/linux-native-backend.md](docs/linux-native-backend.md). From this repository:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -e .
```

For this already moved environment, repair it without downloading dependencies:

```sh
python3 -m venv --upgrade .venv
.venv/bin/python -m pip install --no-deps --no-build-isolation -e .
```

## Start and manage

```sh
.venv/bin/Vpn4HoundServer
```

The command requests sudo when necessary and prints `http://127.0.0.1:8765/?token=…`. Open the exact URL printed in the terminal: the per-run token in it becomes an HttpOnly cookie and is removed from the address bar. The panel and explicit browser proxy start immediately; **Start server** starts only the UDP listener and isolated server gateway. Connect the other device with **Vpn4HoundCli**. Starting the server does not turn its host into a VPN client. No desktop application is launched.

The panel has two views. A compact path bar separates the listener, authenticated tunnel bytes, network replies, capture and HTTPS inspection. Evidence expires when the diagnostic heartbeat becomes stale. **Check node** opens the relevant card. A running process or retained database rows do not prove current client traffic or working navigation.

1. **Map:** an interactive D3 node map of the whole system (client apps and CLI, UDP listener, server TUN, MITM, gateway/NAT, TAP mirror, capture, SQLite stores, logs, web panel, config/CA and the explicit proxy) in the three lanes of the architecture diagram. Status dots, metrics and animated flows follow live server state. Drag nodes (positions are remembered), zoom/pan, search nodes, and toggle layers or flow types from the legend. **Click any node** to open its configuration card: start/stop/restart the listener and MITM; create, edit, download or revoke peers; edit listener, subnet, TUN/mirror interfaces, MTU, client DNS, TLS domains/scope, body retention, external SOCKS, proxy/panel ports and the packet database path; read logs, events and traffic-path checks; download the public CA; run a sample proxy fetch. Server network settings require the VPN to be stopped. MTU/DNS defaults apply to newly created peers; web/proxy port changes apply next launch. The panel stops only processes it launched; external processes are shown as unmanaged. **Configure map** changes labels, animation, node size, spring strength, layers and flows.
2. **Traffic:** one table for captured and inspected records; raw packets can still contain encrypted application traffic. **VPN packets** is the default for new browser preferences. **Recent mix** (formerly All) merges up to 200 matching packets plus retained records of other sources; **VPN packets** queries the full SQLite history with server-side sorting and pagination (25–200 rows); **MITM HTTP**, **TCP / TLS** and **Proxy HTTP** show their bounded retained samples. The query bar accepts `proto:dns,tls ip:10.77.0.2 src: dst: port:443 host:example.com size:>500 status:>=400 state:opened|decrypted|encrypted|failed last:15m in:mitm` plus free text; quick filters, summary cards and clicking a cell write the tokens for you. Click a row for headers, text/JSON/hex-dump body and metadata, step through records with Alt+Left/Right, export the page or selection as JSON/CSV. **Configure** sets density, page size, refresh interval, columns, summary cards and the live MITM scope/retention and proxy limits. Table preferences are stored in this browser.

**Opening encrypted traffic.** Plain HTTP, DNS and other unencrypted protocols can be inspected without a CA. For HTTPS: start node **03 (listener)**, connect **Vpn4HoundCli on the device whose traffic you want**, then use **Inspect compatible traffic** on node **05**. Choose TLS domains, retain bounded bodies if needed, trust the public CA in the intended client/browser, and start/restart MITM. Creating a peer alone does not connect it. The scope is not proof of decryption; the path bar shows observed outcomes. Optionally block QUIC/DoT on node 06 to encourage compatible applications to fall back to TCP; some applications cannot fall back. Pinning and inner encryption can remain opaque. Apps capable of exporting an NSS key log can use the TLS key log card and **Decrypt with key log** on retained passthrough flows; this is not a pinning bypass. The never-decrypt list is forwarded encrypted **through the VPN**, not outside it. On a shared PC, browsers and other applications still need explicit CA trust; the panel's explicit proxy trusts its own public CA in its application context only, including after settings changes. The transparent hop still validates the real origin. No system certificate store is changed. Invalid origin certificates remain failures.

On the other device, install the independent client and run `Vpn4HoundCli`, then enter the downloaded peer file path (or an explicitly supplied HTTPS profile URL). A server IP alone is insufficient: the profile supplies client keys. For remote clients, give the peer a public IP/domain endpoint and arrange UDP forwarding yourself; the suggested LAN address does not establish public reachability.

All new/exported profiles use full tunnel, including exports of old split profiles. **Only the independent CLI** installs full-tunnel policy routes on the device where it runs, including LAN destinations except the server transport address. The server accepts optional dual-stack profiles and IPv6 transport endpoints; the current independent CLI release still blocks device IPv6 until its dual-stack routing support is enabled. This does not mean every encrypted application protocol can be decrypted.

The server's TUN and capture mirror live in a private Linux network namespace (`v4hs-…`), reached through a temporary veth gateway with an unused /30 transit subnet. The host keeps its existing default route, policy routing and DNS. It gets only the private gateway link/connected route and scoped forwarding/NAT needed to serve remote peers; it never imports a client profile or installs client full-tunnel routes. Forwarding is restored and owned gateway resources are removed on normal shutdown or setup failure. Linux network namespaces, veth and root capabilities are required. Transparent MITM enters the active server namespace and refuses to fall back to the host network. Protocol isolation reference: [Linux network namespaces](https://man7.org/linux/man-pages/man7/network_namespaces.7.html).

The panel binds only to IPv4 loopback, checks Host/Origin and JSON requests, and **requires the per-run access token** on every route (reads, peer downloads, CA, exports and all actions); without it the API answers 401. The token is random per process, printed only in the terminal URL, never stored or logged, and scripts may send it as `Authorization: Bearer <token>`. Restarting the panel issues a new token. Optional bootstrap MFA is enabled with a base32 `VPN4HOUND_MFA_SECRET`; the token is then redeemed with an RFC 6238 code in the JSON body. Roles: that token is **admin**; an admin can mint one-time invite URLs (10 min) for `operator` (telemetry, traffic evidence, start/stop services, sample fetch), `analyst` (telemetry and traffic evidence) or `auditor` (telemetry and the audit log; no traffic bodies, no secrets) with `POST /api/manage/sessions {"role": ...}`. Peer downloads, configuration, CA rotation, purges and session management are admin-only. Sessions are in memory (12 h absolute, 2 h idle), listed at `GET /api/manage/sessions` and revoked immediately with `POST /api/manage/sessions/revoke {"id": ...|"others", "confirm": "revoke"}`. Browser POSTs must carry the panel Origin. More than 20 invalid credentials per minute get 429. Administrative actions, secret downloads, evidence exports, denials and invalid credentials go to `logs/audit.ndjson` (0600, UTC, actor id/role/action/target/result plus a content-addressed configuration version; never tokens, cookies, query strings or bodies), readable by admin/auditor at `GET /api/manage/audit`. Clearing proxy memory is admin-only and requires `POST /api/clear {"confirm":"clear"}`. Every administrative change from the panel is preceded by a configuration snapshot (`snapshots/` in the configuration home, 0700/0600, SHA-256 manifest; server.json, mitm.json, web.json and peer profiles; never the CA or key log; newest 20 kept, identical states deduplicated). If the snapshot fails, the change is refused. Roll back without the panel with `Vpn4HoundServer snapshots list|verify|restore ID` (or `POST /api/manage/snapshots/restore {"id": ..., "confirm": "restore"}` as admin). A restore verifies every hash first, snapshots the current state so it can be undone, and removes peer profiles created afterwards; restart services to apply it. **Evidence (PCAP):** the VPN server keeps a bounded ring of the last mirror frames (8192 frames, in memory). `POST /api/manage/evidence {"reason": ...}` (operator/admin) seals 30 s before and 60 s after the request into `$VPN4HOUND_DATA/evidence/<id>.pcap` (Ethernet, 0600) with a separate `<id>.json` manifest (SHA-256, packet count, window, operator session, reason, `truncated` when the ring overflowed). Evidence is stored outside configuration and keys (max 50 captures / 512 MiB). One capture window is open at a time (overlapping requests merge into it) and one worker seals at a time; the last 20 % of the quota is reserved for admin-triggered captures, non-admin roles may request one capture per 10 minutes each, and reaching the quota raises an `evidence.quota_reached` event and a Diagnostics error; when the quota is full new captures are refused, never rotated: only an admin deletes evidence (`POST /api/manage/evidence/delete {"id": ..., "confirm": "delete"}`, audited, or `evidence delete ID`). List/download as analyst/operator/admin (downloads are audited and re-verified against the hash), or `Vpn4HoundServer evidence list|verify|replay ID`; replay only re-decodes frames in memory and has no network output. Optional request fields: `peer` (peer name), `flow` (`src`/`dst`/`proto`/`port`), `format` `pcap`|`pcapng`, `redaction` `none`|`payload` (transport payload zeroed, headers kept) and `alert_id`; the manifest records the filter, alert id and active policy version. Without `redaction: payload` frames are raw and can contain secrets. **Security policy:** `policy.json` in the configuration home (or `GET/POST /api/manage/policy {"document": ...}` as admin) declares per-device rules (`peers` incl. `@group`, `dst` CIDR, `proto` tcp/udp/icmp, `ports` ranges, `action` allow/drop, `priority`, `state` active/disabled/deleted, `terminate`, `reason`, `author`) and a `default`. The VPN server compiles it off the data path, swaps it atomically within 3 s, and enforces it on peer egress in memory (no host firewall, no SQL); invalid files never replace the active policy (`status.json` → `policy.error`). Highest priority wins, ties break by id; unknown fields (e.g. ports of IP fragments) match drop rules but not allow rules. New rules apply to new flows; already-allowed flows continue unless the dropping rule has `terminate: true`. `POST /api/manage/policy/simulate` (analyst+) previews impact on recent packet history. Saved policies are included in configuration snapshots, so rollback uses `snapshots restore`. For SSH, forward the same local port number (`ssh -L 8765:127.0.0.1:8765 host`, the Host check needs it) and open the printed URL locally; another local user or forward without the token gets 401. Do not expose this root management interface publicly. No shell command input is accepted by this panel.

Advanced launch options:

```sh
.venv/bin/Vpn4HoundServer web --port 8765 --proxy-port 8080
.venv/bin/Vpn4HoundServer web --packets-db /absolute/path/to/Vpn4hound.db
```

## Browse and inspect HTTPS

Use your own browser with both HTTP and HTTPS proxy set to the address shown on the **Explicit HTTP(S) proxy** node of the Map, normally `127.0.0.1:8080`; bypass the panel address. Download the **public CA** from the CA card (Apps / browser or Config / peers / CA node) and trust it explicitly in a dedicated test browser profile. Choose domains, or press **Apply and start MITM** to open all compatible TLS domains, on the Transparent MITM node. Changes apply immediately to the explicit proxy; restart the transparent MITM to apply its settings.

The **Sample fetch** card on the Explicit HTTP(S) proxy node performs one GET through the explicit proxy (maximum 1 MiB read), without executing site scripts. This is not a remotely rendered browser.

The explicit proxy captures HTTP/1.0, HTTP/1.1, HTTP/2 over CONNECT/TLS and WebSocket messages. HTTP/2 retains per-stream headers and bounded bodies, including binary/gRPC payload previews. WebSocket supports masked frames, fragmentation and bounded permessage-deflate decoding. The proxy relays the original bytes, verifies upstream certificates and redacts sensitive HTTP headers. The default is the last 200 records and 64 KiB per side. URLs and bodies may still contain secrets. Explicit-proxy captures remain in memory until cleared, evicted or the panel exits; export them explicitly to retain them. The body-size × request-count setting is capped at 16 MiB of raw per-side capture capacity, excluding rendering/encoding overhead.

Transparent MITM can redirect **all TCP ports from the VPN subnet**, selected with **Inspect all VPN TCP ports** in the TLS scope card of the Transparent MITM node (enabled by default for new settings). Turning it off restricts interception to TCP 80/443. **Inspect all compatible TLS domains** removes the domain allowlist. Saving a scope does not start or restart a service; use Start / Restart on the same card (or **Apply and start MITM**) when ready. TLS is detected by its ClientHello on any selected port, including fragmented ClientHellos. Connections without SNI can use the original destination IP when all-domain inspection is enabled, with normal IP certificate verification. Upstream ALPN is offered only from the client offers and mirrored downstream, preserving HTTP/2 and generic TLS protocols. Invalid certificates and failed client trust/pinning are recorded as failures; certificate validation is never disabled and no insecure fallback is attempted.

The **MITM HTTP** source of Traffic shows HTTP/1, HTTP/2, WebSocket messages and optional bounded bodies from the transparent service. **TCP / TLS** records completed connections, endpoint, ALPN, byte totals, errors and explicit encrypted/decrypted/raw labels. Server-first and non-HTTP TCP streams are relayed without requiring HTTP. The summary cards and the SQLite · MITM / flows node summarize the retained completed connections (200 by default, up to 5000) that started during the current server session. Without a fresh session/start time they explicitly label retained history; the diagnostics report keeps historical totals separate. Idle keep-alive timeouts count as closed connections, not failures. It does not claim a universal percentage or count raw UDP as decrypted TLS. HTTP/2 prior-knowledge plaintext streams are decoded by the transparent observer; HTTP/2 upgrade, server push, extended CONNECT, proprietary protocols and oversized/malformed application frames may fall back to raw relay with a decoder-limit notice. Observation errors do not rewrite or drop application bytes.

SQLite retains historical HTTP metadata. **Retain bounded MITM bodies in SQLite** is off by default; explicitly enable it to persist payload previews (1–256 KiB per side, 64 KiB default). Detailed HTTP previews and TCP/TLS connections are retained for the latest 200 records; older HTTP metadata is preserved. Raw stream previews can contain original credential headers and application secrets, even though parsed HTTP header fields are redacted. Disabling retention applies to new records; existing previews expire through the stated retention policy. The original packet database is never purged by this inspector.

**Limits remain:** QUIC/HTTP3, DTLS, STARTTLS upgrades, certificate pinning, mTLS without client credentials and inner end-to-end encryption are not universally decrypted. UDP/DNS/ICMP remain inspectable through raw VPN packet capture when the mirror/capture service is available. A trusted CA cannot supply missing application keys or override pinning. Capture requires an available mirror/capture service; inspect VPN logs if packets are missing. Launching through sudo preserves the invoking user used for the capture database. Protocol references: [HTTP/2](https://www.rfc-editor.org/rfc/rfc9113.html), [WebSocket](https://www.rfc-editor.org/rfc/rfc6455.html), [h11](https://h11.readthedocs.io/en/latest/api.html), [HPACK](https://python-hyper.org/projects/hpack/en/latest/api.html).

Optional manual isolated SOCKS transport (the former `browser-connect` functionality now belongs to the independent client):

```sh
../Vpn4houndCli/.venv/bin/Vpn4HoundCli /secure/path/peer.json --socks
```

After a real handshake its stdout includes `VPN4HOUND_CLIENT_STATE` JSON with `proxyHost` and `proxyPort`. Enter `127.0.0.1:PORT` in the **External egress** card of the Internet / destination node. It never starts/restarts the server and does not change the host's system VPN routes. It routes only applications using that SOCKS proxy. A reachable SOCKS listener is not proof of a VPN connection; the panel always labels it **VPN unverified**, and never silently falls back to direct transport.

## Terminal compatibility

```sh
.venv/bin/Vpn4HoundServer init --listen 0.0.0.0:51821
.venv/bin/Vpn4HoundServer suggest-endpoint
.venv/bin/Vpn4HoundServer add-peer phone vpn.example.com:51821
.venv/bin/Vpn4HoundServer list-peers
sudo .venv/bin/Vpn4HoundServer up
# In another terminal, if using terminal management:
.venv/bin/Vpn4HoundServer mitm add example.com
sudo .venv/bin/Vpn4HoundServer mitm run
.venv/bin/Vpn4HoundServer status
```

`init` is only for a new server; existing configurations are never overwritten. `init --force` replaces the server identity; if peer profiles already exist (their private keys would be orphaned) it refuses until you choose `--backup` (moves the old `server.json` and `peers/` into a private `backup-<time>/` directory of the configuration home, 0700, to migrate or delete later) or `--discard-peers` (deletes them). Nothing changes before that decision. `chat` retains the older optional terminal assistant. `connect` and `browser-connect` have moved out of this server package; use `Vpn4HoundCli` and its optional `--socks` mode.

```sh
umask 077
.venv/bin/Vpn4HoundServer show-ca > public-ca.pem
.venv/bin/Vpn4HoundServer show-peer phone > phone.json
.venv/bin/Vpn4HoundServer show-client phone
```

`show-ca` outputs only public PEM; `show-peer` outputs reusable client JSON and its private-key warning goes to stderr. `show-client` labels separate public-CA and peer sections. `export-peer phone` and `mitm ca` remain compatible aliases. Never use `show-client` as a JSON download. The private CA and server private key are never exported. Client JSON contains that peer's private key: transfer it securely. Names and registered peer paths are validated against traversal and symlink escapes. Protected read exports request sudo automatically.

Configuration stays under `/etc/vpn4hound` (`VPN4HOUND_HOME` override); peer files under `peers/`, public/private CA under `mitm/`, MITM settings in `mitm.json`, inspector settings in `web.json`, owned service logs in `logs/`. Runtime status uses `/run/vpn4hound` (`VPN4HOUND_RUN`). Transparent MITM logs use `/var/lib/vpn4hound/mitm.db` (`VPN4HOUND_DATA`). That database has a byte quota (`db_quota_mb` in `mitm.json`, 16–102400 MiB, default 1024): when exceeded, the oldest metadata-only HTTP rows are evicted first, then the oldest records with retained bodies, inside the same transaction; a `storage.quota_evicted` event and a Diagnostics warning report it. Packet captures keep their own retention sweep. The inspection CA (separate from VPN keys) has a lifecycle: `Vpn4HoundServer mitm ca-info` (or `GET /api/manage/ca`) lists active/staged/previous fingerprints, serials and dates plus issuance/eviction/error counters; `mitm ca-rotate prepare` stages a new CA (`mitm ca next` or `/ca-next.pem` exports its public certificate so clients can trust it first), `activate` switches to it and keeps the old one in `previous/`, and `retire` deletes the old private key. The panel requires `{"confirm": "rotate"}`; restart MITM and the panel afterwards. It fails closed: an expired CA forges nothing, and a world/group-readable or mismatched CA key blocks startup until it is fixed or rotated. Host trust stores are never modified. Packet captures normally use the invoking user's `~/.local/share/vpn4hound/Vpn4hound.db`; change the read path on the SQLite · packets node if needed. No CA trust, browser proxy or router settings are installed automatically.

## Empty traffic and operational logs

```sh
.venv/bin/Vpn4HoundServer diagnostics
.venv/bin/Vpn4HoundServer diagnostics --json > diagnostics.json
.venv/bin/Vpn4HoundServer logs --follow
.venv/bin/Vpn4HoundServer logs --component capture --level WARNING --json
```

Protected log access requests sudo automatically. The read-only report checks the server heartbeat, authenticated RX/TX, capture health, persistence, datastore paths and saved MITM scope. It can query an older running capture process through its authenticated local IPC, using only `snapshot`. The web exposes the same report at `/api/manage/diagnostics`, and filtered events at `/api/manage/events?component=capture&level=WARNING&limit=100`.

**Capture running is not proof of working Internet access.** Diagnostics warns when return bytes are absent or very low relative to uploads (a heuristic, not a connectivity test). It counts DNS queries/replies, TCP SYN/SYN-ACK and returned ICMP errors in the tunnel. A bounded, read-only sample of up to 5,000 packets from the last 60 seconds of the current session also exposes repeated port-53 queries without replies, without returning names, addresses or payloads. Encrypted DNS is outside these DNS counters. If DNS has no replies, first check gateway/NAT, firewall and DNS reachability; importing a CA will not repair that path. Source-IP rejections are shown separately; apps bound to an old local address may need reconnecting. Anti-spoofing is kept enabled.

The server chooses its NAT uplink from the lowest-metric usable IPv4 default in **table main**, independently of the CLI's policy for local application traffic. It publishes the chosen uplink, private link/subnet and start time in status/Diagnostics. A local `ip route get` previously selected the client TUN if the CLI was already connected before the server started, breaking forwarding on a restrictive firewall. This start-order regression is fixed; the listener never installs a client tunnel. An uplink change while running is reported and requires restarting the listener at a convenient interruption point.

Optional `init --subnet6 fd00:77::/64` assigns IPv6 addresses to peers. A listener such as `--listen '[::]:51821'` accepts IPv6 and IPv4-mapped UDP clients, preserving the authenticated ingress source/interface for replies. The isolated veth, TUN and NAT path are dual-stack; IPv4 and IPv6 may use different default uplinks. If no usable IPv6 default exists, status reports `network.ipv6.egress=unsupported` with the reason while IPv4 keeps forwarding.

The server-owned capture now **starts automatically** without waiting for a legacy frontend RPC, works with or without a sudo invoking UID, and stores ordinary packets as well as alerts. The all-packet mode is scoped to that capture process; it does not rewrite the preserved legacy persistence preference. Existing resource guards still apply and pauses are shown in diagnostics. Explicit `SNIFF4HOUND_DB_PATH`/`SNIFF4HOUND_DATA_DIR` paths are shared by capture and default web reader; a saved web reader override can differ, which Diagnostics flags.

Operational events use UTC timestamps and contain only process IDs, states, counters, error types and inspection mode. They omit URLs, headers, packet bodies, keys and IPC tokens. Each component writes `logs/{web,vpn,capture,mitm}.ndjson`: 1 MiB per file plus three backups, private permissions. Events cover lifecycle/actions, authenticated handshakes, aggregate forwarding/drop counters every 15 seconds, capture health/pipeline, completed MITM connection classification and web errors. There is no per-packet operational log. Legacy console tails remain available as the VPN / MITM logs on the NDJSON logs node; they are separate from these bounded event files. Metadata/body retention for traffic records remains separate too.

MITM failures include an error stage (`upstream_connect`, `upstream_tls`, `client_tls` or `relay`) and numeric error when available. Timeouts/refused upstream connections point to routing or endpoint availability rather than CA trust. Relay errors are retained as failures instead of silently counted as successful raw streams. Starting MITM with empty TLS scope explicitly reports that HTTPS will remain encrypted. The private mirror disables automatic IPv6 address generation, avoiding unrelated link-local/DAD noise in the IPv4 VPN capture.

If VPN RX/TX increase while capture says `idle`, the tunnel is working but packet capture is not running. Older versions launched a capture process without starting its engine, and defaulted to alert-only storage. After updating, at a convenient interruption point, stop the old panel with Ctrl+C and launch `sudo .venv/bin/Vpn4HoundServer` again; then **Start server**, reconnect the CLI and start MITM if needed. Existing processes do not reload Python changes. Nothing restarts automatically during development or diagnosis.

If **TCP/TLS** shows encrypted passthrough and the TLS domain scope is empty, select domains or explicitly enable **Inspect all compatible TLS domains**, save, and restart MITM. Trust the public CA in the intended client/browser. Packet capture and HTTPS decryption are independent; an empty Proxy HTTP tab does not mean that VPN traffic is missing.

## Traffic explorer

**Full history versus decoded samples:** Recent mix is a bounded sample. Use **VPN packets** (or `in:packets`) to page through every stored packet matching the query. Raw packets do not have an HTTP status or a decryption outcome: those filters show an explanatory message on this source instead of being silently discarded. Choose MITM HTTP, TCP / TLS or Recent mix for `state:opened`, `state:decrypted` or `status:` queries. `host:` and free text combine with AND; `-host:` remains an independent exclusion.

The API labels proxy transport as **host network (routing unverified)** instead of claiming that direct sockets cannot use a local VPN. Read-only polls have an eight-second deadline and keep control-API failures visible until that API recovers. Service mutations do not inherit the polling deadline or trigger automatic retries.

Click DNS/TLS/Decrypted/Failures for a quick filter, close individual filter chips or reset the view. Click an IP to filter either endpoint; **Advanced filters** adds independent source/destination addresses, peer, start/end local times and size bounds. Column headers sort; **Columns** controls packet columns. **Pause view** pauses polling while capture continues; explicit filtering, pagination and Refresh still query the data. Matching packet/byte totals cover the filtered SQLite history, not just the visible page. Expensive history queries have a 1.5-second SQL execution budget; narrow the time range or IP when needed.

Click a row (or focus it and press Enter) for endpoint/transport metadata and retained payload. HTTP records have request/response headers and bodies. Text, pretty JSON and hex are available; content is never rendered as HTML. Missing payload is labelled separately from a VPN failure. Selection remains stable during live refresh; changing source closes it. **Export page** downloads metadata JSON/CSV for the current page or selected rows on that page. CSV cells neutralize spreadsheet formula prefixes. This export does not fetch bodies or export all matching history.

The **VPN packets** source opens the full stored history, paginated at 25–200 rows. Clicking a row opens the record inspector; the arrows (Alt+Left/Right) traverse the page, selection, or adjacent pages. Opening a record pauses live polling while capture continues; press Resume when ready. The wide-view button gives the record the full width. **Record JSON** includes its available retained fields/body previews; it cannot recover absent bytes or reconstruct a complete PCAP from partial payloads.

The summary cards show decrypted, encrypted and failed counts; the Transparent MITM node shows the saved scope and the Traffic **Configure** drawer edits it. Select domains, trust the public CA in the intended client, restart transparent MITM and make new connections. The **Opened** quick filter (`state:opened`) and `state:decrypted` show decoded requests, rather than waiting for completed TCP connections. Plain HTTP metadata is not labelled as decrypted TLS. Old encrypted captures cannot be decrypted with the CA alone.

The viewer reuses date formatters and unchanged row objects; background polls do not repaint the whole table or show a blocking loading overlay. Polling stops in hidden browser tabs and while inspecting a record. Queries support exclusion with a minus prefix (`-proto:dns`, `-host:ads.example`, `-status:5xx`, `-word`). Compact flow summaries keep retained stream bodies out of list/coverage queries; individual details still load on demand, including compatible older SQLite records. Notifications dismiss automatically and can be closed manually.

The history API accepts `/api/packets?protocol=dns,tls&ip=10.77.0.2&port=443&page=1&limit=50&sort=created_at&order=desc`. Optional fields: `q`, `src`, `dst`, `since`, `until` (ISO timestamps with timezone), `min_bytes`, `max_bytes`. Values are validated; SQL uses bound parameters and a read-only snapshot. `/api/packets` without filters retains the original latest-200 response for tooling compatibility.

The viewer source is [vpn4hound/web/viewer](vpn4hound/web/viewer/), independent of the preserved dashboard/Electron. Local prebuilt Vue 3/Vuetify 4 assets are included in the Python package; running the server needs no Node process or CDN. Rebuild only when editing the viewer:

```sh
cd vpn4hound/web/viewer
npm ci
npm run build
npm test
```

The single-page app (Vue 3, Vuetify 4, D3 7.9, `@mdi/js`) is built to `web/assets/viewer/{viewer.js,viewer.css}`; `web/assets/index.html` only mounts it. Its theme uses a per-response CSP nonce. Script execution still permits only same-origin files, with no `unsafe-eval`. Restart an older panel once to load the new static routes/query backend, then refresh the browser; development does not restart a live VPN automatically.

## Tests and preserved history

Transport regression checks include arbitrary UDP ports with a 48-KiB fragmented datagram, ICMP and a byte-for-byte 1-MiB HTTPS response through verified transparent TLS inspection. `--same-host --mixed-clients` additionally connects a remote peer while the server host runs its own CLI (combine with `--client-first` to test restart ordering). Before the fix the remote handshake reached the server, but its UDP reply re-entered the local CLI's TUN and the remote client's HTTP request timed out. Server UDP now uses Linux `IP_PKTINFO`/`recvmsg`/`sendmsg` to retain the authenticated ingress interface and addressed source; it changes no host policy rules, keeps local peers working, and updates roaming metadata only after authentication. Socket metadata is described in the [Linux manual](https://man7.org/linux/man-pages/man2/IP_PKTINFO.2const.html).

The CLI's full-tunnel policy covers locally generated IPv4 in its own network namespace, with intentional loopback/server-transport exceptions; IPv6 is blocked. Containers/other network namespaces need their own routing or client. An explicit browser proxy or manual SOCKS proxy only carries applications configured to use it. The server cannot capture traffic that a device never sends into its tunnel.

```sh
.venv/bin/python -m pytest -q
```

Current server tests live in [tests/](tests/) and use temporary configuration, certificates, databases, loopback fixtures and simulated service/routing actions. Independent client tests live in [Vpn4houndCli/tests](../Vpn4houndCli/tests/). No production service needs to run for these tests.

The offline integration test [e2e_server_isolation.py](scripts/e2e_server_isolation.py) exercises the real independent CLI, authenticated transport, DNS query/reply, both isolated NAT gateways and transparent MITM against temporary HTTP/TLS origins. Its disposable parent firewall drops forwarding unless the server's scoped rules allow it. It waits for capture readiness before sending traffic and verifies persistence of ordinary packets; mirror background traffic cannot make the test pass. It asserts that the parent default route/rules remain unchanged, only the CLI installs full-tunnel rules, the parent has no server TUN and direct parent HTTPS keeps the origin certificate. It refuses the actual host network/mount/user namespaces:

```sh
unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py
unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py --same-host
unshare -Urnm .venv/bin/python scripts/e2e_server_isolation.py --same-host --client-first
```

The second invocation runs the full CLI alongside the server in the disposable parent namespace. It checks that local applications use the tunnel, server forwarding keeps its normal WAN route without a loop, HTTPS traverses MITM, and disconnecting the CLI restores direct host access while the server continues listening. A same-PC CLI no longer requires SOCKS mode; only launching the CLI activates client routing.

The third invocation starts the CLI first, with its policy routes already active when the listener chooses NAT. It reproduces server restart/reconnect ordering and asserts that the server uplink remains the main-table gateway, with working DNS/TCP replies.

[dashboard/frontend](dashboard/frontend/) and [legacy-desktop](legacy-desktop/) are preserved. The older `dashboard` command resolves `dashboard/frontend/dist`; the default control panel serves [vpn4hound/web/assets](vpn4hound/web/assets/) independently. [legacy-desktop](legacy-desktop/ARCHIVED.md) is archived: it has no `package.json`/lockfile on purpose, its Electron tests (`node --test tests/*.cjs`) fail with `MODULE_NOT_FOUND` for `electron` by design, and no active test flow runs them (pytest `testpaths` is `tests/`; there is no CI job for it). They were not modified or run.

Manual namespace scripts [e2e_netns.sh](scripts/e2e_netns.sh), [e2e_browser.py](scripts/e2e_browser.py) and [dev_env.sh](scripts/dev_env.sh) use the sibling client executable (override `VPN4HOUND_CLIENT`). They require disposable network/mount namespaces and private `/run`, change only that test network and are not run by pytest. Run with `unshare -Urnm`; do not run them with sudo in the actual host network. Mirror inspection enters the server's own namespace. The optional historical `--electron` fixture still points at sibling `Vpn4hound/desktop` (override `VPN4HOUND_ELECTRON_DIR`) and is incompatible with newer import-only Electron clients. No Electron dependency is needed by the server or independent CLI.
