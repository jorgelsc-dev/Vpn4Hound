import { test } from 'node:test';
import assert from 'node:assert/strict';
import { api, refresh, live } from '../src/store.js';

test('successful packet reads do not erase a failing control API', async t => {
  t.mock.method(globalThis, 'fetch', async url => {
    if (url.endsWith('/state')) throw new Error('Temporary control failure');
    return {ok: true, json: async () => ({rows: []})};
  });
  await refresh('state');
  await refresh('packets');
  assert.equal(live.error, 'Temporary control failure');
  globalThis.fetch.mock.mockImplementation(async () => ({ok: true, json: async () => ({initialized: true})}));
  await refresh('state');
  assert.equal(live.error, '');
});
test('a stuck read aborts after its deadline and releases the poller', async t => {
  t.mock.timers.enable({apis: ['setTimeout']});
  t.mock.method(globalThis, 'fetch', (_url, options) => new Promise((_resolve, reject) => {
    options.signal.addEventListener('abort', () => reject(new Error('Timed out')), {once: true});
  }));
  const read = refresh('state');
  t.mock.timers.tick(8000);
  await read;
  assert.equal(live.error, 'Timed out');
  globalThis.fetch.mock.mockImplementation(async () => ({ok: true, json: async () => ({initialized: true})}));
  await refresh('state');
  assert.equal(live.error, '');
});
test('service mutations do not get an automatic retry-inducing read timeout', async t => {
  t.mock.timers.enable({apis: ['setTimeout']});
  let complete, signal;
  t.mock.method(globalThis, 'fetch', (_url, options) => { signal = options.signal; return new Promise(resolve => { complete = resolve; }); });
  const action = api('/api/manage/services/vpn/stop', {});
  t.mock.timers.tick(16000);
  assert.equal(signal.aborted, false);
  complete({ok: true, json: async () => ({ok: true})});
  assert.deepEqual(await action, {ok: true});
});
