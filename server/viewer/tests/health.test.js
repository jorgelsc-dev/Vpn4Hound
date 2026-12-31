import { test } from 'node:test';
import assert from 'node:assert/strict';
import { pathHealth, routeHealth, sameHostPeer } from '../src/health.js';
const now = Date.now();
const state = {initialized: true, services: {vpn: {running: true}}, mitm: {all_domains: true}};
const diag = {receivedAt: now, server: {fresh: true, rx: 1000, tx: 2000, counters: {tcpSynAck: 4}}, capture: {running: true}, checks: []};
test('a profile pointing at the server does not prove a same-PC client', () => {
  const s = {endpointHint: {suggestedHost: '192.0.2.1'}, peers: [{endpoint: '192.0.2.1:51821'}], services: {vpn: {peers: [{online: true, endpoint: '192.0.2.2'}]}}};
  assert.equal(sameHostPeer(s), false);
  s.services.vpn.peers[0].endpoint = '192.0.2.1';
  assert.equal(sameHostPeer(s), true);
  s.services.vpn.peers[0].online = false;
  assert.equal(sameHostPeer(s), false);
});

test('running listener and stale successful history cannot prove Internet connectivity', () => {
  assert.equal(routeHealth(undefined, now).status, 'idle');
  assert.equal(routeHealth({...diag, receivedAt: now - 26000}, now).status, 'idle');
  assert.equal(routeHealth({...diag, server: {...diag.server, fresh: false}}, now).status, 'idle');
  assert.equal(pathHealth({state, diag: {...diag, server: {...diag.server, fresh: false}}}, now).node, '03');
});
test('the clock of the server does not matter', () => {
  for (const time of [now - 3600000, now + 50, now + 3600000]) assert.equal(routeHealth({...diag, time: new Date(time).toISOString()}, now).status, 'on');
  assert.equal(routeHealth({...diag, receivedAt: now + 50}, now).status, 'on'); // rounding, or a clock set back
});
test('problems of the firewall, the devices and the inspection reach the map', () => {
  const at = (code, level = 'error') => pathHealth({state, diag: {...diag, checks: [{code, level, message: code}]}}, now);
  assert.deepEqual(['firewall', 'no_answers', 'peer_shared', 'peer_clock', 'mitm_lost'].map(code => at(code).node), ['06', '06', '02', '02', '05']);
  assert.equal(at('mitm_lost').stages.at(-1).status, 'error');
  assert.equal(at('firewall', 'warning').stages[2].status, 'on');
});
test('no return, DNS and gateway failures stay visible despite healthy capture', () => {
  assert.equal(routeHealth({...diag, server: {...diag.server, tx: 0}}, now).status, 'error');
  const broken = {...diag, checks: [{code: 'dns_return', level: 'error', message: 'DNS replies missing'}]};
  assert.equal(routeHealth(broken, now).status, 'error');
  assert.equal(pathHealth({state, diag: broken}, now).node, '06');
});
test('capture and actual TLS outcomes are separate from a configured scope', () => {
  assert.equal(pathHealth({state, diag}, now).stages.at(-1).status, 'warn');
  const inspection = {coverage: {scope: 'active server session', counts: {tlsDecrypted: 3}}};
  assert.equal(pathHealth({state, diag, inspection}, now).stages.at(-1).status, 'on');
  inspection.coverage.clientTlsRejected = {'temporary-client': 1};
  assert.equal(pathHealth({state, diag, inspection}, now).node, '05');
  assert.equal(pathHealth({state, diag: {...diag, capture: {running: false}}, inspection}, now).node, '09');
  assert.equal(pathHealth({state, diag: {...diag, checks: [{code: 'packet_store', level: 'error', message: 'The packet database cannot be read'}]}, inspection}, now).node, '09');
  inspection.coverage.scope = 'retained history (no active session)';
  assert.equal(pathHealth({state, diag, inspection}, now).stages.at(-1).status, 'warn');
  assert.equal(pathHealth({state, diag, error: 'Temporary read failure'}, now).node, '12');
});
