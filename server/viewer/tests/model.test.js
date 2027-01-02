import {test} from 'node:test';
import assert from 'node:assert/strict';
import {normalize, emptyFilters, packetParams, filterRows, sortRows, csv, keylogPieces } from '../src/model.js';

test('filters serialize UTC bounds and exact zero-byte lower limit', () => {
  const filters = {...emptyFilters(), protocol: ['dns', 'tls'], min_bytes: 0, window: '5', ip: '10.77.0.2'};
  const query = packetParams(filters, 3, 25, [{key:'length', order:'asc'}], Date.parse('2026-10-31T10:00:00Z'));
  assert.equal(query.get('since'), '2026-10-31T09:55:00.000Z');
  assert.equal(query.get('protocol'), 'dns,tls'); assert.equal(query.get('min_bytes'), '0'); assert.equal(query.get('page'), '3');
  assert.equal(query.get('sort'), 'length'); assert.equal(query.has('window'), false);
});
test('host and free text remain independent and SNI labels are searchable', () => {
  const f = {...emptyFilters(), host: 'named.test', q: 'payload', not_host: 'ads.test'};
  const p = packetParams(f,1,25,[]);
  assert.equal(p.get('q'),'payload'); assert.equal(p.get('host'),'named.test'); assert.equal(p.get('not_host'),'ads.test');
  const r = normalize({id:1,proto:'tcp',domain:'named.test',summary:'TCP payload'},'packets');
  assert.equal(filterRows([r],{...emptyFilters(),host:'named.test'}).length,1);
  assert.equal(filterRows([r],{...emptyFilters(),not_host:'named.test'}).length,0);
});
test('retained HTTP filtering combines outcome, default HTTPS port and text', () => {
  const rows = [{id:1,url:'https://example.test/a',method:'GET',status:200,time:100},
    {id:2,url:'https://example.test/b',method:'POST',status:503,time:200}].map(row=>normalize(row,'http'));
  const filters = {...emptyFilters(), port:'443', state:'failed', q:'example'};
  assert.deepEqual(filterRows(rows,filters).map(row=>row.id),[2]);
  assert.equal(normalize({url:'invalid URL'},'flows').urlPort,0);
  assert.doesNotThrow(()=>filterRows(rows,{...emptyFilters(),q:null,ip:null}));
});
test('time and numeric sorting are stable rather than lexical', () => {
  const rows=[normalize({id:1,created_at:'2026-10-31T10:00:00Z',length:90},'packets'),normalize({id:2,created_at:'2026-10-31T11:00:00Z',length:1000},'packets')];
  assert.deepEqual(sortRows(rows,[{key:'length',order:'asc'}]).map(row=>row.id),[1,2]);
  assert.deepEqual(sortRows(rows,[{key:'created_at',order:'desc'}]).map(row=>row.id),[2,1]);
  assert.deepEqual(filterRows(rows,{...emptyFilters(),since:'2026-10-31T10:30:00Z'}).map(row=>row.id),[2]);
});
test('CSV escapes quotes, newlines and spreadsheet formulas', () => {
  const exported=csv([{id:1,time:1000,summary:'=HYPERLINK("example")\nnext line'}]);
  assert.ok(exported.includes('"\'=HYPERLINK(""example"")\nnext line"'));
});
test('decrypted filtering requires a decrypted mode and keeps failures separate', () => {
  const rows = [
    {id:1, mode:'HTTPS decrypted', status:200},
    {id:2, mode:'HTTP plaintext', status:200},
    {id:3, mode:'transparent MITM metadata', status:200},
    {id:4, mode:'TLS decrypted', error:'SSLError'},
  ].map(row=>normalize(row,'mitm'));
  assert.deepEqual(filterRows(rows,{...emptyFilters(),state:'decrypted'}).map(row=>row.id),[1]);
  assert.equal(rows[1].state,'Plaintext HTTP');
  assert.deepEqual(filterRows(rows,{...emptyFilters(),state:'failed'}).map(row=>row.id),[4]);
  const timed = normalize({created_at:'2026-10-31T10:00:00Z'},'packets');
  assert.ok(timed.clock && timed.day && timed.dateLabel);
});
import {parseQuery, setToken, toggleToken, hasToken, removeToken, statusMatches, hexdump} from '../src/model.js';
test('query bar turns tokens into filters, source and free text', () => {
  const {filters, source, issues} = parseQuery('proto:DNS,tls ip:10.77.0.2 port:443 host:example.com size:>500 last:2h state:failed in:mitm "api key" token');
  assert.deepEqual(filters.protocol, ['dns', 'tls']); assert.equal(filters.ip, '10.77.0.2'); assert.equal(filters.port, '443');
  assert.equal(filters.host, 'example.com'); assert.equal(filters.min_bytes, 501); assert.equal(filters.window, '120');
  assert.equal(filters.state, 'failed'); assert.equal(filters.q, 'api key token'); assert.equal(source, 'mitm'); assert.deepEqual(issues, []);
  assert.deepEqual([parseQuery('size:100-900').filters.min_bytes, parseQuery('size:100-900').filters.max_bytes], [100, 900]);
  assert.equal(parseQuery('size:<=70000').filters.max_bytes, 65535);
});
test('bad or unsupported tokens are reported, not silently dropped', () => {
  const {issues, filters} = parseQuery('-state:failed last:soon state:odd in:nowhere port:');
  assert.equal(issues.length, 5); assert.deepEqual(filters.protocol, []); assert.equal(filters.window, 'all');
  assert.equal(parseQuery('http://example.com').filters.q, 'http://example.com');
});
test('quick-filter tokens replace, toggle and remove cleanly', () => {
  assert.equal(setToken('proto:dns last:15m foo', 'last', '1h'), 'proto:dns foo last:1h');
  assert.equal(toggleToken('foo', 'proto', 'dns'), 'foo proto:dns'); assert.equal(toggleToken('foo proto:dns', 'proto', 'dns'), 'foo');
  assert.ok(hasToken('proto:dns,tls', 'proto', 'tls')); assert.equal(removeToken('a proto:dns b', 'proto:dns'), 'a b');
});
test('HTTP status specs and hexdump', () => {
  const row = code => ({status: code});
  assert.deepEqual([404, 200, 0].map(code => statusMatches(row(code), '>=400')), [true, false, false]);
  assert.deepEqual([503, 404].map(code => statusMatches(row(code), '5xx')), [true, false]);
  assert.ok(statusMatches({error: 'x'}, 'error')); assert.ok(statusMatches(row(1), 'garbage'));
  assert.equal(hexdump('48 65 6c 6c 6f 00'), '00000000  48 65 6c 6c 6f 00' + ' '.repeat(47 - 17) + '  Hello.');
});
test('negated tokens exclude protocols, hosts, statuses and words, and reach the server query', () => {
  const {filters, issues} = parseQuery('-proto:dns,tls -ip:10.77.0.2 -port:53 -host:ads.example -status:5xx -noise keep');
  assert.deepEqual(filters.not_protocol, ['dns', 'tls']); assert.equal(filters.not_ip, '10.77.0.2'); assert.equal(filters.not_port, '53');
  assert.equal(filters.not_host, 'ads.example'); assert.equal(filters.not_status, '5xx'); assert.equal(filters.not_q, 'noise'); assert.equal(filters.q, 'keep');
  assert.deepEqual(issues, []);
  const query = packetParams(filters, 1, 25, []);
  assert.equal(query.get('not_protocol'), 'dns,tls'); assert.equal(query.get('not_q'), 'noise'); assert.equal(query.get('not_host'), 'ads.example'); assert.equal(query.has('not_status'), false);
  assert.equal(parseQuery('-state:failed').issues.length, 1); assert.equal(parseQuery('status:teapot').issues.length, 1);
  const rows = [{id: 1, url: 'https://ads.example/x', method: 'GET', status: 200}, {id: 2, url: 'https://ok.example/', method: 'GET', status: 503},
    {id: 3, url: 'https://ok.example/noise', method: 'POST', status: 200}, {id: 4, url: 'https://fine.example/', method: 'POST', status: 204}].map(row => normalize(row, 'http'));
  const kept = f => filterRows(rows, parseQuery(f).filters).map(row => row.id);
  assert.deepEqual(kept('-host:ads.example'), [2, 3, 4]); assert.deepEqual(kept('-status:5xx'), [1, 3, 4]); assert.deepEqual(kept('-proto:get'), [3, 4]);
  assert.deepEqual(kept('-noise'), [1, 2, 4]); assert.deepEqual(kept('-host:ads.example -status:5xx -noise'), [4]);
  assert.equal(setToken('-proto:dns proto:tls', 'proto', 'tcp'), '-proto:dns proto:tcp'); assert.ok(!hasToken('-proto:dns', 'proto', 'dns'));
});

test('a key log is sent in pieces that keep every line whole', () => {
  const lines = Array.from({length: 10}, (_, index) => `CLIENT_RANDOM ${index} secret`);
  const pieces = keylogPieces(`# comment\r\n${lines.join('\r\n')}\n\n`, 60);
  assert.ok(pieces.length > 1 && pieces.every(piece => piece.length <= 60));
  assert.deepEqual(pieces.join('').trim().split('\n'), lines);
  assert.deepEqual(keylogPieces('# only comments\n'), []);
});
