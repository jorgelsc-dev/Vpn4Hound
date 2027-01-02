// Processes/handshakes alone do not prove application routing or TLS inspection.
export function sameHostPeer(state) {
  const own = state?.endpointHint?.suggestedHost;
  return (state?.services?.vpn?.peers || []).some(peer => peer.online && (peer.endpoint === own || peer.endpoint === '127.0.0.1'));
}

function failure(diag, codes, isFailure = () => true) {
  return diag?.checks?.find(row => codes.includes(row.code) && ['error', 'warning'].includes(row.level) && isFailure(row));
}

export function routeHealth(diag, now = Date.now()) {
  const age = now - diag?.receivedAt; // see refresh() in store.js
  if (!diag?.server?.fresh || !(age < 25000)) return {fresh: false, status: 'idle', metric: 'No current routing evidence'};
  const result = (status, metric) => ({fresh: true, status, metric});
  const failed = failure(diag, ['firewall', 'gateway', 'no_answers', 'dns_return', 'return_traffic', 'tcp_return'], row => row.code !== 'firewall' || row.level === 'error'); // rules put back are not a failure
  if (failed) return result(failed.level === 'error' ? 'error' : 'warn', failed.message);
  if (!diag.server.rx) return result('idle', 'Waiting for client IP traffic');
  if (!diag.server.tx) return result('error', 'Client packets arrive; no return bytes');
  const c = diag.server.counters || {};
  if (c.dnsReplies || c.tcpSynAck) return result('on', 'Network replies observed; not every destination verified');
  return result('warn', 'Return bytes observed; destination reachability unverified');
}

export function pathHealth({state, diag, inspection, error}, now = Date.now()) {
  const route = routeHealth(diag, now), fresh = route.fresh;
  const captureIssue = failure(diag, ['capture', 'packet_store', 'recent_capture']);
  const lost = fresh && failure(diag, ['mitm_lost']), device = fresh && failure(diag, ['peer_shared', 'peer_clock']);
  const stages = [
    {label: 'Listener', status: fresh ? 'on' : state?.services?.vpn?.running ? 'warn' : 'off', note: fresh ? 'Current server heartbeat' : 'No current heartbeat; start the listener and wait for readiness'},
    {label: 'Tunnel', status: fresh && diag.server.rx ? 'on' : 'idle', note: fresh && diag.server.rx ? 'Authenticated client IP bytes received' : 'A handshake alone does not prove application traffic'},
    {label: 'Return path', ...route, note: route.metric},
    {label: 'Capture', status: fresh && diag.capture?.running && !diag.capture?.failing && !captureIssue ? 'on' : 'warn', note: captureIssue?.message || (fresh && diag.capture?.running && !diag.capture?.failing ? 'Packets are being captured' : 'No live capture; stored rows may be history only')},
  ];
  const scope = state?.mitm, activeCoverage = fresh && inspection?.coverage?.scope === 'active server session';
  const rejected = activeCoverage && Object.keys(inspection.coverage.clientTlsRejected || {}).length;
  const decrypted = activeCoverage && inspection.coverage.counts?.tlsDecrypted;
  stages.push({label: 'HTTPS', status: lost ? 'error' : decrypted && !rejected ? 'on' : 'warn', note: lost ? lost.message : rejected ? 'Client rejected TLS; check CA trust, pinning and client certificate requirements' : !(scope?.all_domains || scope?.domains?.length) ? 'Empty TLS scope: HTTPS passes encrypted' : decrypted ? 'Completed decrypted TLS observed; incompatible protocols can remain encrypted' : 'Scope configured; successful TLS inspection has not been observed'});
  let message, node;
  if (error) { message = 'Control API unavailable: ' + error; node = '12'; }
  else if (!state?.initialized) { message = state ? 'Initialize the server, start its listener, then connect vpn4hound-cli on the client.' : 'Connecting to server controls…'; node = '14'; }
  else if (!fresh) { message = 'No current server heartbeat. This view may contain retained history; start/check the listener.'; node = '03'; }
  else if (route.status === 'error' || route.status === 'warn') { message = route.metric; node = '06'; }
  else if (device) { message = device.message; node = '02'; }
  else if (lost) { message = lost.message; node = '05'; }
  else if (stages[3].status !== 'on') { message = stages[3].note; node = '09'; }
  else if (!diag.server.rx) { message = 'Listener ready. Connect vpn4hound-cli and generate traffic on that client.'; node = '02'; }
  else if (stages[4].status !== 'on') { message = 'Tunnel traffic and capture are separate from HTTPS decryption. ' + stages[4].note + '.'; node = '05'; }
  else { message = 'Client traffic, network replies, capture and compatible TLS inspection observed.'; node = '12'; }
  return {stages, message, node};
}
