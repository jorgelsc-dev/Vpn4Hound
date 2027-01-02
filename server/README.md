# vpn4hound-server

Linux VPN server, web control panel and traffic inspector in one executable. The client is [`vpn4hound-cli`](../cli/README.md).

Needs Linux with `/dev/net/tun` and network namespaces, `iproute2` and `iptables`. See the [main README](../README.md) for the apt packages. From a checkout, `./run.sh` builds and starts it, and `scripts/install_desktop.sh [--pin | --uninstall]` manages a launcher in `~/.local`.

## Start

```sh
vpn4hound-server
```

It asks for sudo when it needs it, starts the VPN if it is configured, and prints two ways in:

- `http://127.0.0.1:8765/?token=…`, only on this computer (or over SSH, forwarding the port).
- `https://vpn.internal/?code=…`, for the devices of the VPN. The code opens one administrator session, once, and expires in 10 minutes (not printed with `VPN4HOUND_MFA_SECRET`, which it would skip).

The networks of this computer do not see the panel: other devices open it by its name, connected to the VPN. The first time:

```sh
vpn4hound-server init                              # or in the panel: Map, node 14
vpn4hound-server add laptop                        # its profile: /etc/vpn4hound/peers/laptop.json
vpn4hound-server                                   # the panel, which starts the VPN
# on the other device, with its profile:
vpn4hound-cli ca laptop.json                       # once: the whole computer trusts the panel
vpn4hound-cli laptop.json
```

Profiles made before 0.15 do not carry the DNS of the server: `vpn4hound-cli` 0.16 asks it anyway, and `vpn4hound-server view NAME` gives them again with it.

The profile has the private key of its device, so move it over a safe channel. Clients outside your network need your public address or name in it, and the UDP port forwarded. If this computer has a firewall, open the port:

```sh
sudo ufw allow 51821/udp
sudo firewall-cmd --permanent --add-port=51821/udp && sudo firewall-cmd --reload   # firewalld
```

**The Web Manager as a service** (systemd):

```sh
vpn4hound-server enable    # start it with the computer
vpn4hound-server start     # start it now and print a one-time link (stop, disable: the opposite)
vpn4hound-server code      # another one-time link to sign in, as administrator and without a password
```

The service never prints the token, which would stay in the journal: sign in with the link of `start` or `code`. They print one for this computer and the one inside the VPN; the link works once and expires in 10 minutes (`--minutes N`, up to 1440), and signing out ends its session for good. The .deb ships `vpn4hound-web.service`; a copy built by hand writes it in `/etc/systemd/system` the first time. Stopping it stops the services that the panel started.

**Interfaces.** Each service that listens on the network of this computer has its own choice: the browser proxy on node 15 (`proxy_interfaces`) and the VPN listener on node 03 (`interfaces` in `server.json`). Each lists the interfaces with their addresses, and allows every one (also those that appear later) until you choose. The change applies at once, also to a running listener (within 3 s; it drops the other datagrams without an answer and counts them as `interfaceRefused`). This computer (127.0.0.1 and its own addresses) always gets in. MITM and the DNS of the server listen only inside the tunnel, so they have no choice. A client belongs to the interface that answers it (main routing table), so a device of one network cannot come in through the address that this computer has on another. The panel stays on the loopback and inside the VPN. `vpn4hound-server web --host 0.0.0.0` also opens it, over plain HTTP, to the networks chosen on node 13 (`interfaces` in `web.json`); there, the browser must call it by an address of this computer, `localhost` or its host name.

To run the server at boot without the panel: `sudo systemctl enable --now vpn4hound-server`, and `vpn4hound-mitm` for the HTTPS inspection.

Create one profile for each computer or phone. Two that share one cut each other off; the panel and `diagnostics` say so.

**Map** shows each part of the system with its live state; click a node to configure it. **Traffic** is a table of what was captured, with filters such as `proto:dns ip:10.77.0.2 port:443 host:example.com status:>=400 state:decrypted last:15m in:mitm`. The other views read the same capture by subject, for the last 2 minutes up to 24 hours, of every device or of one:

| View | What it shows |
| --- | --- |
| **Live** | speed by device, destination or protocol as it happens, who talks to what, conversations, and what deserves a look |
| **DNS** | history of questions with their answer and time, most asked names, the answers that the server keeps, and rules and records to add or remove |
| **HTTP** | requests that could be read, sites with what protects them, sites without encryption, and the cache of the browser proxy |
| **TLS** | sites, versions, HTTP/2 and HTTP/3, what the inspection did, and programs by their JA4 fingerprint |
| **Protocols** | every other protocol of the capture (SSH, ICMP, NTP, mDNS, MQTT…): traffic, messages and risks |

Their security notes are facts of the capture, such as a connection that is not encrypted or a device that asks another DNS server; they are not alerts and nothing acts on them.

Over SSH, forward the same port: `ssh -L 8765:127.0.0.1:8765 host`. Do not publish the panel: it manages root services.

## Commands

`vpn4hound-server --help` lists them and `vpn4hound-server COMMAND --help` shows the options of one.

Short names for the devices:

```sh
vpn4hound-server init                          # once: creates the server
vpn4hound-server list                          # where it listens (UDP), and the devices
vpn4hound-server add phone 203.0.113.5:51821   # the address that the device will call; without it, the local one
vpn4hound-server view phone                    # its profile (.json), with its private key
vpn4hound-server del phone
```

| Command | What it does |
|---|---|
| `web` | control panel and browser proxy (default) |
| `chat` | assistant that asks what to do |
| `up` | VPN server only |
| `init`, `add-peer`, `list-peers`, `show-peer`, `show-client`, `rotate-peer`, `revoke-peer`, `remove-peer`, `suggest-endpoint` (short: `add`, `list`, `view`, `del`) | server and devices |
| `isolate on`, `isolate off` | whether devices reach only the Internet |
| `ca`, `ca inspection` | the public CA of the panel, or of the inspection, and the command that trusts it on a device (`vpn4hound-cli ca …`) |
| `mitm`, `show-ca` | HTTPS inspection and its CA |
| `snapshots`, `changes`, `evidence` | copies of the configuration, staged changes, sealed captures |
| `rules list`, `rules add NAME --action …`, `rules remove NAME`, `rules test DEVICE --name SITE`, `rules blocked`, `rules strict on` | what each device may open |
| `security show`, `security alerts`, `security release NAME`, `security quarantine NAME`, `security unban IP` | rate limits, alerts and quarantines |
| `analyst download URL --use`, `analyst models`, `analyst model /path/model.gguf`, `analyst search "DNS of the phone"`, `analyst triage`, `analyst explain ALERT` | a local model that helps to read the traffic |
| `dns status`, `dns flush`, `dns blocklists`, `dns update [ID]` | cache and block lists of the DNS of the server |
| `status`, `diagnostics`, `logs` | what is happening and why |
| `update-verify` | check an Ed25519 signature; installs nothing |

`init` never replaces an existing server. `init --force` does, and if there are devices it also asks for `--backup` (moves them to `backup-<time>/`) or `--discard-peers`.

```sh
(umask 077; vpn4hound-server show-peer phone > phone.json)
```

## Inspecting traffic

The server stores every packet that crosses the tunnel, up to a quota. Plain HTTP and DNS can be read from there. For HTTPS:

1. Trust the public CA (`vpn4hound-server show-ca`, or the panel) in the device or browser to inspect. Nothing installs it for you.
2. Choose the domains, or all of them, on node 05, and start MITM. Restart it after changing its settings.
3. Turn on **Retain bounded bodies** to store contents; they may have secrets.

What stays encrypted, and is marked so:

- **TLS 1.2 and older**. Only TLS 1.3 connections are opened. If a server does not speak 1.3, the connection passes through untouched.
- The domains of the never-decrypt list. They still go through the VPN.
- QUIC. Node 06 can block it, so most applications fall back to TCP.
- Applications that pin their certificate, ask for client certificates or encrypt again inside.

If an application can export its session keys (`SSLKEYLOGFILE`), upload that file on node 11 to read its retained connections, TLS 1.2 included.

The certificates of the real servers are always verified. An invalid one is recorded as a failure, never accepted.

**Browser proxy.** Without a VPN client, set the HTTP and HTTPS proxy of a test browser to `127.0.0.1:8080`, or to an address of this computer from another one. It has no password: whoever is on an allowed network may browse through it and is captured. Browsers of other computers reach only public addresses through it (not this computer, its loopback, local networks, containers or the devices of the VPN; the name is resolved and checked here, also with `--socks`), and do not read its cache. It reads the same domains and keeps the requests in memory. Plain HTTP pages are cached as long as their site says; **HTTP → Cache** makes caches of your own (`http_cache` in `web.json`): a site, optionally a path, and how long to keep its pages or never. They never keep answers with cookies, `private` or `no-store`. HTTPS and the traffic of the VPN are not cached. `--socks IP:PORT` sends them through a SOCKS5 proxy, such as `vpn4hound-cli phone.json --socks`.

## Network

The tunnel lives in a private network namespace (`v4hs-…`) joined to the computer by a veth pair. The routes, rules and DNS of the computer do not change. While the server runs there are NAT and forwarding rules with its tag; stopping it (or closing its terminal) removes them, and if it crashes the next start does. If a firewall reload removes them, the server puts them back within 10 seconds. If the MITM process dies, the server removes its redirection and the traffic passes without inspection; `diagnostics` says so. If the default route of the computer moves to another interface, the rules move with it in a few seconds. IP forwarding returns to its earlier value at the end, unless other networks use it: there are bridges (Docker, libvirt) or other forwarding rules.

A firewall with its own drop policy for forwarded traffic, such as firewalld, can still block the clients. `diagnostics` reports that nothing answers. The link to allow is the `v4hh…` one, whose name changes on every start. A client can run on the same computer.

`init --subnet6 fd00:77::/64` gives devices IPv6 addresses, and `--listen '[::]:51821'` accepts IPv6 clients. The current client still blocks IPv6 on its device.

**What devices reach.** By default they reach each other, the services of this computer that listen on all its addresses (those of the loopback are not exposed; the browser proxy is, unless its choice leaves out the interface of the VPN), the panel by its name and its local networks. That is useful at home and not when the devices belong to different people. `isolate on`, or the switch on node 03, leaves them only the Internet and the DNS servers of the profiles. It goes before the policy.

**Rules.** `policy.json` says what each device may open, when and how fast. Edit it in the **Rules** tab of the panel, with `vpn4hound-server rules`, or by hand:

```sh
vpn4hound-server rules add no-video --action reject --peers tv --domains video.example,play.example
vpn4hound-server rules add no-ads --action drop --domain-regex '(^|\.)(ads?|track(er|ing)?)[0-9]*\.'
vpn4hound-server rules add bedtime --action reject --peers phone --from 22:00 --to 07:00 --days sun,mon,tue,wed,thu
vpn4hound-server rules add slow --action limit --peers tv --down 1000000
vpn4hound-server rules test phone --name www.video.example
vpn4hound-server rules blocked                 # the latest connections that were refused
```

The rule with the highest `priority` decides; ties go by `id`. Without a rule, `default` (what devices open) and `default_in` (what others open to them) say `allow` or `drop`.

| Field | Meaning |
|---|---|
| `action` | `allow`; `drop` (in silence); `reject` (the program is told at once); `limit` (slower); `watch` (only an alert). The last two do not decide: the rules after them still count |
| `peers` | devices or `@group` (from `groups`) |
| `direction` | `out` (default), or `in`: connections that others open to the device |
| `domains` | names with everything under them |
| `domain_regex` | a regular expression for the name, without case. It finds any part of it: use `^` and `$` |
| `url_regex`, `methods` | host and path (`site.example/private/`), and the HTTP method |
| `payload_regex` | the first 2 kB that the device sends. It never allows |
| `dst`, `proto`, `ports` | networks, `tcp`/`udp`/`icmp`/`icmpv6`, and `[low, high]` pairs |
| `schedule`, `until` | `{"days": ["mon"], "from": "21:00", "to": "07:00"}` in the time of the server, and a last moment in seconds since 1970 |
| `limit` | `download_bytes_per_second`, `upload_bytes_per_second`, `packets_per_second`, `new_flows_per_second`, `burst` (seconds) and `shared` (one allowance for all the devices) |
| `alert` | `low`, `medium` or `high`: an alert when it matches, once for each connection |
| `terminate` | also ends connections that are open. Otherwise new rules are for new connections. On by default with a `schedule` |
| `state` | `active`, `disabled` or `deleted` |

- **Names** come from the DNS question, the TLS hello, the HTTP request and the first packets of QUIC, so rules by name need no inspection. The address of an HTTPS page is only known for the sites that the inspection decrypts: there `url_regex` and `methods` apply to every request, and one that is refused ends its connection.
- **`strict: true`** closes the ways around the rules by name: DNS over TLS, known DNS over HTTPS servers and private relays, encrypted names (ECH), and connections to the Internet that say no name. Some apps that connect without a name stop working; a rule that allows their address in `dst` is an exception.
- Regular expressions run in linear time. Their length and repetitions are limited, so that none can slow the server down.
- The panel refuses rules that would close it to the device that saves them.
- The latest 200 refused connections stay in memory. While **Rules → Latest blocks** is open, the server writes them to a private file that it deletes a minute later.
- **What they cannot do.** A program made to deceive filters can send a false name, or packets that only the server sees, and go to an address of its choice. Against that, use `default: drop` with a list of what is allowed by address. The network of this computer is not filtered: rules are for what passes through the VPN.

**DNS.** A resolver inside the VPN, on by default and configured in `dns.json`: names for each device (`phone.vpn4hound.internal`), own records, rules by domain and several upstreams. Names are not logged; the **DNS** view reads them from the packet capture. Profiles use it unless they or `client_dns` choose another.

**DNS cache and block lists.** `cache` in `dns.json` sets its size and TTLs (`size`, `min_ttl`, `max_ttl`, `negative_ttl`); `dns flush` or the panel (node 04, or **DNS → Cache**, which also shows its answers and forgets one) empties it. While that page is open the server writes the answers to a private file in `/run/vpn4hound`, which it deletes a minute later. `blocklists` names lists of domains to answer with NXDOMAIN: `{"id": "malware", "url": "https://…", "category": "malware"}` or `{"id": "own", "file": "/path"}`, optionally only for some `devices`. Hosts files, plain domain lists and `||domain^` lines are read, and a listed domain blocks its subdomains. `dns update` (or **Download** in the panel) fetches them over HTTPS; the server loads them in the background. An `allow` rule is an exception. Malware and phishing lists raise a security alert when a device asks for a listed name. `"enforce": true` drops DNS (53) and DNS over TLS (853) to any other resolver, so the lists cannot be skipped; DNS over HTTPS cannot be told apart from other HTTPS. A device on this same computer may still reach the upstreams of `dns.json`, because it carries the questions of the server itself.

**Security: rate limits, detection and responses.** `security.json` (node 16, or `changes prepare security.json`) is applied by the server within 3 s:

- `rate_limits`: per device or `@group` (or `*`), packets per second, upload and download bytes per second and new connections per second, with a `burst` in seconds. `action: drop` drops the excess; `alert` only reports it.
- `detection`: port scans (many ports of one host, or many silent hosts on one port), floods of new connections, upload volume and spikes, DNS tunnels (long or many distinct names), many NXDOMAIN answers (DGA malware), connections at a regular interval (beaconing), failed handshakes on the VPN port, many refusals of the policy, block-list hits and DNS that skips the server. Each has its thresholds, `severity` and `enabled`. Alerts go to `/var/lib/vpn4hound/security/alerts.ndjson`, the `security` log and the panel; the same alert of one device repeats at most once per `cooldown` (300 s). Domains are recorded only with `record_names: true`.
- `response`: off by default. With `enabled: true`, an alert of `min_severity` or more puts the device in `quarantine` (or `throttle`) for `seconds`. Never more than `max_peers` devices at once, never the `exempt_peers`. With `ban_handshakes: true` (off by default, as a source address can be forged), sources that fail many handshakes are ignored for a while, but never an address where a device authenticated in the last day. Holds survive a restart of the server, not a reboot. Release them in the panel or with `security release NAME`.

Nothing of this touches the network of the computer, its firewall or the panel: it all happens in the packet loop of the server. A device in quarantine still reaches SSH (TCP 22) of this computer, the DNS of the server and the `protected` destinations of `security.json`; rate limits never apply to them either. The ACL of each device stays in `policy.json`.

**Sniffer and honeypot.** `sniffer.json` (the Security node, or `changes prepare sniffer.json`) adds three things, all on the copy of the traffic or on sockets of their own, so the packet loop never waits for them:

- `decoders` (on): the packet list names the application protocol of packets that were plain TCP or UDP (SSH, SMB, SIP, NTP, Redis, LDAP, Kerberos, QUIC, STUN, WireGuard, DHCP, SNMP, Syslog, TFTP, RADIUS, Modbus, DNP3, MQTT and more), with a one-line summary.
- `signatures` (on): about thirty attack strings (Log4Shell, Shellshock, web shells, path traversal, SQL and command injection, reverse shells, miners, known scanners) in what devices send, plus `extra_signatures` of your own (`{"name", "pattern", "severity", "category"}`). Each device is reported once per signature every ten minutes.
- `honeypot` (off): decoys on the address of the server in the tunnel (by default TCP 21, 22, 23, 25, 110, 139, 445, 1433, 3306, 3389, 5432, 5900, 6379, 8080, 8443, 9200, 11211, 27017 and UDP 69, 123, 161, 1900, 5060; never 53 or 443). They answer only devices of the VPN, like the service they pretend to be. No device has a reason to open one, so whoever does is probing the server. With `isolate` on, the decoy ports stay reachable.

Findings are alerts of the device (kinds `signature` and `honeypot`) with what it sent, and they follow the cooldown and responses of `security.json`; `"detection": {"signature": {"enabled": false}}` there silences a kind.

**Panel in the tunnel.** While the server runs, the panel answers inside the VPN at `https://vpn.internal`, over HTTP/3 (UDP 443) and HTTP/2 (TCP 443; TCP 80 only redirects there), with a key exchange of X25519 + ML-KEM-768 only (`tunnel_key_exchange`: `pq`, or `hybrid` to also accept other hybrid groups). Its certificate comes from a private CA of its own (`/etc/vpn4hound/panel-tls`, 10 years; the certificate lasts 90 days and renews itself), never the MITM CA. The DNS of the server answers the name with A, AAAA and an HTTPS record (h3 first), and new profiles carry the name and the CA; `vpn4hound-server ca` shows that CA and the command to run on a device, `vpn4hound-cli ca …`, which trusts it in the system, the browsers, Java, Node.js and Python. A browser without it shows the usual certificate warning. Only addresses of the VPN reach it there, Host must be its name (not the address of the server), and Origin is checked as on the computer. `peer-panel NAME admin|operator|analyst|auditor` lets a device sign in by its tunnel address alone (devices cannot forge it); `off`, the default, still asks for a code. Firefox uses HTTP/3 with a private CA once `vpn4hound-cli ca` has run, and Chrome never does, so it uses HTTP/2: `tunnel_http3_only: true` in the panel settings (or its switch in node 13) closes TCP 443 and leaves it out. If the panel does not open inside the VPN, use the address of the computer of the server (`http://127.0.0.1:8765`, or an SSH tunnel to it). `tunnel_panel: false` turns it off.

**Private DNS zones and catalog.** The DNS of the server is on unless `dns.json` has `"enabled": false`, and profiles use it unless `client_dns` or the profile chooses another; without it the name of the panel does not resolve. `dns.json` also takes `panel` (the name, `""` turns it off), `zones` (local zones, `home.arpa` by default, never sent upstream) and `catalog`: with `true`, the server browses the network of the computer with mDNS every 2 minutes (printers, scanners, storage, TVs, speakers, SSH and web services) and publishes what it finds as DNS-SD under the first zone, so devices of the VPN can find them by unicast DNS (`_ipp._tcp.home.arpa`).

**Analyst: a local model for the traffic.** `analyst.json` names a GGUF file (`model`, an absolute path; `fast` for the int8 mode, `max_context`, `max_tokens`, `temperature`, `autoload`). wsbuilder runs it on this computer: the weights are memory-mapped and the chat template comes from the file (Qwen, Llama 3, Gemma, Phi-3, Mistral and DeepSeek). Small instruct models of 1 to 4 B parameters work well.

The panel (node 16) also manages the files, in `/var/lib/vpn4hound/models`: download a `.gguf` over HTTPS (suggested Qwen 2.5 and Llama 3.2 models, any address, an optional SHA-256 checked at the end; only public addresses, every redirect checked again, no proxy), upload one from the browser in 256 KiB pieces, choose one, load or unload it, and delete the others (never the one in use). A file only takes its name when it is complete and starts as a GGUF, and a new model must leave 2 GiB free on the disk. Downloading, finishing an upload and deleting need the configuration permission and are in the audit log.

In the panel (node 16) or the command line it:

- turns a question (“DNS of the phone to unknown names in the last hour”) into a search of the traffic table, with **Open in Traffic**;
- answers a question about the last minutes, from the totals of the packets, the alerts and the held devices;
- ranks what to look at first (`triage`), next to the leads of the alerts themselves, which need no model;
- explains an alert: what it means, harmless and risky causes, and what to check.

It only suggests: every search is checked against the grammar of the traffic view and nothing is applied. It reads totals, names and alerts, never payloads, and nothing leaves the computer. The model runs in the panel on one thread at the lowest CPU priority with a queue of 4, and loads at the first question; the VPN is another process and never waits for it. Asking needs the traffic permission, like reading the packets, and each question is in the audit log.

**Staged changes.** `changes prepare` and `changes activate` apply a policy or DNS document and watch the server for 30 seconds. If something that worked stops working, the file is put back, even without the panel. `watchdog.json` can add TCP and HTTPS probes.

## Access

The token of the URL changes on every start and belongs to the administrator. Root can also sign in with `vpn4hound-server code`: an administrator session, without the token or the TOTP code, from a link that works once. **Sign out** (toolbar) ends the session of the browser. From the panel, one-time invitations can be created for these roles:

| Role | Can |
|---|---|
| `operator` | see traffic, start and stop services |
| `analyst` | see traffic |
| `auditor` | see state and the audit log, no traffic |

Scripts send the token as `Authorization: Bearer`. `VPN4HOUND_MFA_SECRET` (base32) also asks for a TOTP code. Every administrative action goes to `logs/audit.ndjson`, and a copy of the configuration is made before each change (`snapshots`).

## Files

| Path | Variable | Content |
|---|---|---|
| `/etc/vpn4hound` | `VPN4HOUND_HOME` | `server.json`, `peers/`, `mitm.json`, `web.json`, `policy.json`, `dns.json`, `security.json`, `sniffer.json`, `analyst.json`, `mitm/` (CA), `panel-tls/` (CA of the panel), `snapshots/`, `logs/` |
| `/var/lib/vpn4hound` | `VPN4HOUND_DATA` | `packets.db`, `inspection.db`, `evidence/` |
| `/run/vpn4hound` | `VPN4HOUND_RUN` | state of the running server |

Packets and inspected requests have a quota each and the oldest are deleted; the files shrink when they are over it. Sealed evidence is never deleted automatically: when it is full, new captures are refused. `diagnostics` shows the use of each store and warns when all of them pass `VPN4HOUND_STORAGE_QUOTA_MB`.

`mitm ca-rotate prepare`, `activate` and `retire` replace the CA without surprises: devices can trust the next one (`mitm ca next`) before it is used.

## Coming from the Python version (0.3 and older)

The configuration, devices, keys and CA are kept, and clients do not notice. What changes:

- Old packet and inspection databases are not read. They stay on the disk and can be deleted: `mitm.db` in `/var/lib/vpn4hound` and `~/.local/share/vpn4hound/Vpn4hound.db`.
- HTTPS inspection opens only TLS 1.3.
- The old dashboard (`dashboard`), `desktop-export` and the archived Electron client are gone. The honeypot is back, inside the tunnel (`sniffer.json`).
- The capture reads the tunnel directly: there is no mirror interface, and the packet database has a fixed place (`--packets-db` is ignored).

## Development

```sh
cargo test -p vpn4hound-server
scripts/run_integration.sh                      # with the real client, in disposable namespaces, no root
VPN4HOUND_HOME=/tmp/demo VPN4HOUND_RUN=/tmp/demo/run VPN4HOUND_DATA=/tmp/demo/data cargo run -p vpn4hound-server
```

The last one runs the panel without root on a test configuration. The panel is in [viewer/](viewer/) (Vue); `npm run build` writes [assets/viewer](assets/viewer/), which goes inside the executable. [docs/qa.md](docs/qa.md) says what each test covers.
