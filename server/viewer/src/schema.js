// Every editable server setting, grouped by the management endpoint that saves it.
// `read` maps the state snapshot to form values; `toForm`/`toApi` convert units and lists.
const split = value => String(value).split(/[,\n]/).map(item => item.trim()).filter(Boolean);
const list = {toForm: value => (value || []).join(', '), toApi: split};
const lines = {toForm: value => (value || []).join('\n'), toApi: split};
const kib = {toForm: value => value / 1024, toApi: value => Number(value) * 1024};
const integer = {toApi: value => Number(value)};

export const GROUPS = {
  server: {
    path: '/api/manage/server',
    read: state => state.server,
    // The backend rejects edits while the listener runs; say so instead of failing on save.
    locked: state => state.services.vpn.running || state.services.vpn.external ? 'Stop the listener to edit server settings.' : '',
    fields: {
      listen: {label: 'UDP listen', hint: 'host:port the VPN accepts clients on', placeholder: '0.0.0.0:51821'},
      subnet: {label: 'VPN subnet', hint: 'Peers cannot exist when this changes', placeholder: '10.77.0.0/24'},
      iface: {label: 'Server TUN interface', maxlength: 15},
      mtu: {label: 'MTU', type: 'number', min: 576, max: 9000, ...integer},
      client_dns: {label: 'Default client DNS', hint: 'Comma separated; applies to new peers', placeholder: '1.1.1.1, 9.9.9.9', ...list},
    },
  },
  isolation: {
    path: '/api/manage/server',
    read: state => ({isolate: state.server?.isolate ?? false}),
    fields: {
      isolate: {label: 'Devices reach only the Internet', type: 'switch', hint: 'Not each other, nor this computer, nor the networks around it. A running server applies it in seconds.'},
    },
  },
  mitm: {
    path: '/api/manage/mitm',
    read: state => state.mitm,
    fields: {
      domains: {label: 'TLS domains to decrypt', type: 'lines', hint: 'One per line. Clients must trust the public CA.', placeholder: 'example.com', ...lines},
      all_domains: {label: 'Inspect all compatible TLS domains', type: 'switch'},
      bypass_domains: {label: 'Never decrypt (pass through)', type: 'lines', hint: 'Always forwarded encrypted, even with all domains on; subdomains included. Keeps your own tools working.', placeholder: 'anthropic.com', ...lines},
      all_tcp: {label: 'Inspect all VPN TCP ports', type: 'switch', hint: 'Off = ports 80 and 443 only'},
      retain_bodies: {label: 'Retain bounded bodies in SQLite', type: 'switch', hint: 'Bodies may contain secrets'},
      body_limit: {label: 'MITM body limit (KiB)', type: 'number', min: 1, max: 256, ...kib},
      db_quota_mb: {label: 'MITM database quota (MiB)', type: 'number', min: 16, max: 1048576, hint: 'Oldest metadata, then oldest bodies, are evicted above this size', ...integer},
      record_limit: {label: 'Records retained', type: 'number', min: 200, max: 5000, hint: '200–5000 decoded HTTP + connection records kept in SQLite', ...integer},
      block_quic: {label: 'Block QUIC (UDP 443) and DoT (TCP 853)', type: 'switch', hint: 'Apps fall back to TCP+TLS so MITM can open them. Restart MITM to apply.'},
      port: {label: 'Transparent MITM port', type: 'number', min: 1024, max: 65535, ...integer},
      upstream_cafile: {label: 'Upstream CA file', placeholder: 'System trust by default'},
    },
  },
  web: {
    path: '/api/manage/web',
    read: state => ({socks: state.web.socks || '', request_limit: state.web.requestLimit, body_limit: state.web.bodyLimit, packets_quota_mb: state.web.packetsQuotaMb,
      port: state.web.nextPort || state.web.inspectorPort, proxy_port: state.web.nextProxyPort || state.web.proxyPort}),
    fields: {
      socks: {label: 'External SOCKS', hint: 'Blank = direct. A SOCKS listener does not prove a VPN.', placeholder: '127.0.0.1:49152'},
      request_limit: {label: 'Proxy requests retained', type: 'number', min: 10, max: 500, ...integer},
      body_limit: {label: 'Proxy body limit (KiB)', type: 'number', min: 1, max: 256, ...kib, hint: 'Requests × body limit ≤ 16 MiB'},
      packets_quota_mb: {label: 'Packet database quota (MiB)', type: 'number', min: 16, max: 102400, hint: 'The oldest packets are deleted above this size', ...integer},
      port: {label: 'Panel port (next launch)', type: 'number', min: 1024, max: 65535, ...integer},
      proxy_port: {label: 'Proxy port (next launch)', type: 'number', min: 1024, max: 65535, ...integer},
    },
  },
};
