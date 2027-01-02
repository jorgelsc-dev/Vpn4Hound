import { mdiConsole, mdiCogOutline, mdiDatabase, mdiDatabaseLock, mdiEye, mdiLaptop, mdiMagnify,
  mdiMonitorDashboard, mdiPackageVariantClosed, mdiServerNetwork, mdiShieldAlertOutline, mdiSitemap, mdiSwapHorizontal, mdiTextBoxOutline, mdiWeb } from '@mdi/js';

import { routeHealth } from './health.js';

// Canvas is ~1940 x 1000 virtual units; node boxes are NODE_W x NODE_H.
export const NODE_W = 204, NODE_H = 80, LANE_X = 20, LANE_W = 1920;

export const LAYERS = [
  {id: 1, title: '1 · MAIN ROUTE · VPN', note: 'Client to server and out to the Internet', color: '#3b9bff', y: 60, h: 300},
  {id: 2, title: '2 · CAPTURE & DATA', note: 'Internal traffic capture, optional inspection, storage', color: '#ff8f3f', y: 410, h: 220},
  {id: 3, title: '3 · CONTROL & WEB', note: 'Panel, configuration and optional proxy', color: '#a47bff', y: 680, h: 290},
];

// Legend colours of the original diagram: blue VPN, teal internal IP, orange inspection, purple data, grey control.
export const KINDS = {
  vpn: {title: 'Encrypted VPN', color: '#3b9bff'}, ip: {title: 'IP traffic', color: '#19c9b2'},
  inspect: {title: 'HTTP/TLS inspection', color: '#ff8f3f'}, data: {title: 'Data', color: '#a47bff'},
  control: {title: 'Control / config', color: '#8a97a6'},
};

const peersOnline = s => (s?.services?.vpn?.peers || []).filter(peer => peer.online).length;
const on = service => !!(service?.running || service?.external);
const num = value => (value ?? 0).toLocaleString();
const sizeText = value => value >= 1048576 ? (value / 1048576).toFixed(1) + ' MiB' : value >= 1024 ? (value / 1024).toFixed(1) + ' KiB' : (value || 0) + ' B';

const storageRows = ({diag}) => {
  const s = diag?.storage;
  if (!s) return [['Storage', 'waiting for diagnostics']];
  const row = (label, item) => [label, item ? `${sizeText(item.bytes)}${item.quotaBytes ? ' / ' + sizeText(item.quotaBytes) + ` (${item.percent}%)` : ''}` : '—'];
  return [row('Total traffic data', s.total), row('Packets SQLite', s.packetDb), row('MITM SQLite', s.mitmDb), row('Evidence', s.evidence),
    ['HTTP cache (memory)', s.httpCache ? `${sizeText(s.httpCache.bytes)} / ${sizeText(s.httpCache.quotaBytes)}` : '—']];
};

// Panels render inside the node's configuration card (see NodeDrawer.vue). `rows` are read-only facts.
export const NODES = [
  {id: '01', title: 'Apps / browser', sub: 'Normal system applications', icon: mdiLaptop, layer: 1, host: 'client', x: 110, y: 215,
    panels: [{t: 'info', title: 'Client side', rows: ({state}) => [['Role', 'Runs on the client PC'], ['Tunnel peers online', peersOnline(state)], ['Proxy (optional)', state ? `${state.web.proxyHost}:${state.web.proxyPort}` : '—']]}, {t: 'ca'}]},
  {id: '02', title: 'vpn4hound-cli', sub: 'Full IPv4 TUN · IPv6 blocked', icon: mdiConsole, layer: 1, host: 'client', x: 390, y: 215,
    panels: [{t: 'peers'}, {t: 'form', group: 'server', fields: ['client_dns'], title: 'Default client DNS'}]},
  {id: '03', title: 'VPN UDP listener', sub: 'Authenticates and opens the tunnel', icon: mdiServerNetwork, layer: 1, host: 'server', x: 670, y: 215,
    panels: [{t: 'service', name: 'vpn'}, {t: 'form', group: 'server', fields: ['listen', 'subnet'], title: 'Listener'}, {t: 'interfaces', service: 'vpn'}, {t: 'form', group: 'isolation', fields: ['isolate'], title: 'Reach of the devices'}, {t: 'peerstatus'}, {t: 'doc', kind: 'policy'}, {t: 'ops', kind: 'changes'}]},
  {id: '04', title: 'Server TUN', sub: 'IPv4/IPv6 interface · private network', icon: mdiSitemap, layer: 1, host: 'server', x: 950, y: 215,
    panels: [{t: 'info', title: 'Isolated network', rows: ({state}) => [['Namespace', state?.services?.vpn?.networkNamespace || 'starts with the listener'], ['Server IP', state?.server?.server_ip || '—'], ['Host routing', 'unchanged']]}, {t: 'form', group: 'server', fields: ['iface', 'mtu'], title: 'Tunnel interface'}, {t: 'privatepanel'}, {t: 'dnsops'}, {t: 'doc', kind: 'dns'}]},
  {id: '05', title: 'Transparent MITM', sub: 'HTTP/TLS inspection · optional', icon: mdiMagnify, layer: 1, host: 'server', x: 1240, y: 140,
    panels: [{t: 'service', name: 'mitm'}, {t: 'preset'}, {t: 'form', group: 'mitm', fields: ['domains', 'all_domains', 'bypass_domains', 'all_tcp', 'port', 'upstream_cafile'], title: 'TLS scope'}, {t: 'ops', kind: 'ca'}, {t: 'open', label: 'Open decoded HTTP', source: 'mitm'}]},
  {id: '06', title: 'Gateway / NAT', sub: 'Private NAT + host egress NAT', icon: mdiSwapHorizontal, layer: 1, host: 'server', x: 1530, y: 240,
    panels: [{t: 'info', title: 'Egress', rows: ({state, diag}) => [['Subnet', state?.server?.subnet || '—'], ['Uplink', diag?.server?.network?.wan || '—'], ['DNS queries / replies', `${num(diag?.server?.counters?.dnsQueries)} / ${num(diag?.server?.counters?.dnsReplies)}`], ['TCP SYN / SYN-ACK', `${num(diag?.server?.counters?.tcpSyn)} / ${num(diag?.server?.counters?.tcpSynAck)}`]]}, {t: 'form', group: 'mitm', fields: ['block_quic'], title: 'Force TCP + TLS'}]},
  {id: '07', title: 'Internet / destination', sub: 'Verified real TLS', icon: mdiWeb, layer: 1, host: 'internet', x: 1820, y: 215,
    panels: [{t: 'form', group: 'web', fields: ['socks'], title: 'External egress'}, {t: 'info', title: 'Transport', rows: ({state}) => [['Mode', state?.web?.transport || '—'], ['VPN verified', state?.web?.vpnVerified ? 'yes' : 'no (a SOCKS listener does not prove a VPN)']]}]},
  {id: '16', title: 'Security / IDS', sub: 'Rate limits · anomalies · quarantine', icon: mdiShieldAlertOutline, layer: 2, host: 'server', x: 390, y: 510,
    panels: [{t: 'security'}, {t: 'sniffer'}, {t: 'analyst'}, {t: 'doc', kind: 'security'}, {t: 'doc', kind: 'policy'}, {t: 'ops', kind: 'changes'}]},
  {id: '09', title: 'Packet capture', sub: 'TCP, UDP, DNS, ICMP…', icon: mdiPackageVariantClosed, layer: 2, host: 'server', x: 790, y: 510,
    panels: [{t: 'info', title: 'Capture', rows: ({diag}) => [['Running', diag?.capture?.running ? 'yes' : 'no'], ['Storing packets', !diag?.capture?.running ? '—' : diag.capture.failing ? 'failing' : 'yes']]}, {t: 'ops', kind: 'evidence'}, {t: 'open', label: 'Open packets', source: 'packets'}]},
  {id: '10', title: 'SQLite · packets', sub: 'Metadata + payload when available', icon: mdiDatabase, layer: 2, host: 'server', x: 1080, y: 510,
    panels: [{t: 'form', group: 'web', fields: ['packets_quota_mb'], title: 'Packet database'}, {t: 'info', title: 'Storage quotas', rows: storageRows}, {t: 'datastore'}, {t: 'open', label: 'Open packets', source: 'packets'}]},
  {id: '11', title: 'SQLite · MITM / flows', sub: 'Decoded HTTP, connections, errors', icon: mdiDatabaseLock, layer: 2, host: 'server', x: 1370, y: 510,
    panels: [{t: 'form', group: 'mitm', fields: ['retain_bodies', 'body_limit', 'record_limit', 'db_quota_mb'], title: 'Retention'}, {t: 'keylog'}, {t: 'open', label: 'Open decoded HTTP', source: 'mitm'}, {t: 'open', label: 'Open TCP / TLS connections', source: 'flows'}]},
  {id: '12', title: 'NDJSON logs / state', sub: 'Counters and failures, no secrets', icon: mdiTextBoxOutline, layer: 2, host: 'server', x: 1660, y: 510,
    panels: [{t: 'checks'}, {t: 'logs'}]},
  {id: '13', title: 'Web panel + viewer', sub: 'Shows captures and state', icon: mdiMonitorDashboard, layer: 3, host: 'server', x: 950, y: 800,
    panels: [{t: 'interfaces', service: 'panel'}, {t: 'form', group: 'web', fields: ['port'], title: 'This panel'}, {t: 'ops', kind: 'sessions'}, {t: 'ops', kind: 'audit'}, {t: 'open', label: 'Open traffic table', source: 'all'}]},
  {id: '14', title: 'Config / peers / CA', sub: 'Services and configuration', icon: mdiCogOutline, layer: 3, host: 'server', x: 110, y: 800,
    panels: [{t: 'init'}, {t: 'peers'}, {t: 'ca'}, {t: 'ops', kind: 'snapshots'}, {t: 'ops', kind: 'changes'}]},
  {id: '15', title: 'Explicit HTTP(S) proxy', sub: 'Chosen interfaces · optional', icon: mdiEye, layer: 3, host: 'server', x: 330, y: 900,
    panels: [{t: 'interfaces', service: 'proxy'}, {t: 'form', group: 'web', fields: ['proxy_port', 'request_limit', 'body_limit'], title: 'Proxy capture'}, {t: 'fetch'}, {t: 'open', label: 'Open proxy requests', source: 'http'}]},
];

export const HOST_TAG = {client: 'CLIENT', server: 'SERVER', internet: 'INTERNET'};

export const EDGES = [
  {from: '01', to: '02', kind: 'ip', label: 'client traffic'},
  {from: '02', to: '03', kind: 'vpn', label: 'Encrypted VPN · UDP 51821', both: true},
  {from: '03', to: '04', kind: 'ip', label: 'internal IP packets'},
  {from: '04', to: '05', kind: 'inspect', label: 'selected TCP'},
  {from: '04', to: '06', kind: 'ip', label: 'rest of the traffic'},
  {from: '05', to: '06', kind: 'inspect'},
  {from: '06', to: '07', kind: 'ip', label: 'IP egress; app encryption may remain', both: true},
  {from: '04', to: '09', kind: 'ip', label: 'copy of the internal IP traffic'},
  {from: '09', to: '10', kind: 'ip', label: 'transported IP'},
  {from: '05', to: '11', kind: 'inspect', label: 'selected TCP/TLS only (after MITM)'},
  {from: '03', to: '12', kind: 'control', label: 'operational telemetry'},
  {from: '03', to: '16', kind: 'control', label: 'verdicts · alerts'},
  {from: '16', to: '12', kind: 'control'},
  {from: '05', to: '12', kind: 'control'},
  {from: '09', to: '12', kind: 'control'},
  {from: '10', to: '13', kind: 'data', label: 'packet data'},
  {from: '11', to: '13', kind: 'data', label: 'MITM data'},
  {from: '12', to: '13', kind: 'data', label: 'logs and state'},
  {from: '13', to: '14', kind: 'control', label: 'management', both: true},
  {from: '13', to: '03', kind: 'control', label: 'start / stop own services'},
  {from: '13', to: '05', kind: 'control'},
  {from: '14', to: '01', kind: 'control', label: 'public CA · explicit trust'},
  {from: '14', to: '02', kind: 'control', label: 'peer.json'},
  {from: '01', to: '15', kind: 'inspect', label: 'browser proxy (optional)'},
  {from: '15', to: '13', kind: 'inspect', label: 'HTTP captures in memory'},
  {from: '15', to: '07', kind: 'ip', label: 'proxy upstream via host routing', both: true, route: 'hv'},
];

// Live status of each node derived from the shared snapshots; null snapshots read as "unknown".
export function statusOf(id, {state, diag, inspection, packets, now}) {
  const vpn = state?.services?.vpn, mitm = state?.services?.mitm, ready = !!state?.initialized;
  const counts = inspection?.coverage?.counts || {};
  const checks = diag?.checks || [];
  const status = (kind, metric) => ({status: kind, metric});
  switch (id) {
    case '01': return status(peersOnline(state) ? 'on' : 'idle', peersOnline(state) ? `${peersOnline(state)} peer online` : 'no tunnel');
    case '02': return (vpn?.peers || []).some(peer => peer.shared || peer.clockBehind) ? status('error', 'a device needs attention') : status(peersOnline(state) ? 'on' : 'idle', `${state?.peers?.length ?? 0} peer profiles`);
    case '03': return status(!ready ? 'warn' : on(vpn) ? 'on' : 'off', !ready ? 'not initialized' : `UDP ${state.server.listen}`);
    case '04': return status(vpn?.networkNamespace ? 'on' : 'off', state?.server?.iface ? `${state.server.iface} · MTU ${state.server.mtu}` : '—');
    case '05': return status(on(mitm) ? 'on' : 'off', state ? (state.mitm.all_domains ? 'all TLS domains' : `${state.mitm.domains.length} TLS domains`) : '—');
    case '06': return status(vpn?.networkNamespace ? 'on' : 'off', state?.server?.subnet ? `NAT · ${state.server.subnet}` : '—');
    case '07': return routeHealth(diag, now);
    case '09': return !routeHealth(diag, now).fresh ? status('idle', 'capture status unverified') : status(diag?.capture?.failing ? 'error' : diag?.capture?.running ? 'on' : 'off', diag?.capture?.running ? 'capturing' : 'idle');
    case '10': return status(packets?.available ? 'on' : 'off', packets?.available ? `${num(packets.total)} pkts · ${sizeText(packets.totalBytes)}` : 'no database');
    case '11': return status(counts.failed ? 'warn' : counts.tlsDecrypted ? 'on' : 'idle', `${num(counts.tlsDecrypted)} opened · ${num(counts.failed)} failed`);
    case '12': { const bad = checks.filter(check => check.level === 'error').length, warn = checks.filter(check => check.level === 'warning').length;
      return status(bad ? 'error' : warn ? 'warn' : checks.length ? 'on' : 'idle', checks.length ? `${bad} errors · ${warn} warnings` : '—'); }
    case '13': return status('on', state ? `127.0.0.1:${state.web.inspectorPort}` : '—');
    case '14': return status(ready ? 'on' : 'warn', ready ? `${state.peers.length} peers · CA ready` : 'initialize server');
    case '15': return status('on', state ? `${state.web.proxyHost}:${state.web.proxyPort}` : '—');
    case '16': { const security = vpn?.security;
      if (!security) return status('idle', 'starts with the listener');
      if (security.error) return status('error', 'security.json refused');
      if (security.holds) return status('warn', `${security.holds} held · ${security.alerts} alerts`);
      return status(security.high ? 'warn' : 'on', `${security.alerts} alerts${security.high ? ` · ${security.high} high` : ''}`); }
    default: return status('idle', '');
  }
}
