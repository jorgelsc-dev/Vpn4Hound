import {test} from 'node:test';
import assert from 'node:assert/strict';
import {HUES, REST, edge, forgetHues, hues, ms, paint, rate, ribbons, span, stack, ticks} from '../src/charts.js';

test('a thing keeps its hue when the ranking changes or others leave', () => {
  forgetHues();
  const first = hues('device', ['a', 'b', 'c']);
  assert.deepEqual(['a', 'b', 'c', 'z'].map(first), [HUES[0], HUES[1], HUES[2], REST]);
  const later = hues('device', ['c', 'd', 'a']);
  assert.deepEqual(['a', 'c', 'd'].map(later), [HUES[0], HUES[2], HUES[3]]);
  const full = hues('device', ['n1', 'n2', 'n3', 'n4', 'n5', 'n6', 'n7', 'a']);
  const given = ['n1', 'n2', 'n3', 'n4', 'n5', 'n6', 'n7', 'a'].map(full);
  assert.equal(new Set(given).size, 8); assert.equal(full('a'), HUES[0]);
});
test('lines are stacked in the order of the hues, with the rest outside', () => {
  forgetHues();
  const lines = paint([{key: 'x', down: [1]}, {key: '', down: [1]}, {key: 'y', down: [1]}], 'destination');
  assert.deepEqual(lines.map(line => line.key), ['x', 'y', '']); assert.equal(lines[2].color, REST);
  assert.equal(paint([{key: 'bad', color: '#dc3c3d', down: []}], 'outcome')[0].color, '#dc3c3d');
});
test('bytes become bits per second on both sides of the axis', () => {
  const {bands, above, below, most, hasBelow} = stack([{key: 'a', down: [100, 50], up: [10, 0]}, {key: 'b', down: [0, 50], up: [0, 0]}], 2, {scale: 8, elapsed: 1});
  assert.deepEqual(above, [400, 800], 'the last point has been filling for one second'); assert.deepEqual(below, [40, 0]);
  assert.deepEqual(bands[1].above, [[400, 400], [400, 800]]); assert.equal(most, 800); assert.equal(hasBelow, true);
  assert.equal(stack([], 2).most, 0);
});
test('axes end in round numbers', () => {
  assert.deepEqual(ticks(95), [0, 50, 100]); assert.deepEqual(ticks(3), [0, 1, 2, 3]); assert.deepEqual(ticks(0), [0, 1]);
  for (const most of [1, 7, 123, 9999, 1.5e7]) { const list = ticks(most); assert.ok(list.at(-1) >= most && list.length <= 5, `${most}: ${list}`); }
});
test('amounts are short', () => {
  assert.deepEqual([rate(0), rate(999), rate(1500), rate(25e6)], ['0 bit/s', '999 bit/s', '1.5 kbit/s', '25 Mbit/s']);
  assert.deepEqual([ms(null), ms(0.2), ms(42), ms(2500)], ['—', '<1 ms', '42 ms', '2.5 s']);
  assert.deepEqual([span(5), span(125), span(7300), span(200000)], ['5 s', '2 min', '2 h', '2 d']);
});
test('a sliding chart follows the clock of the server', () => {
  assert.equal(edge({now: 1000, receivedAt: 50_000}, 51_500, 4), 997.5);
});
test('ribbons fill both sides without overlap', () => {
  const links = [
    {device: '1', deviceName: 'phone', destination: 'a', protocol: 'tls', up: 10, down: 90}, {device: '2', deviceName: 'laptop', destination: 'a', protocol: 'tls', up: 0, down: 50},
    {device: '1', deviceName: 'phone', destination: 'b', protocol: 'dns', up: 25, down: 25}, {device: '1', deviceName: 'phone', destination: 'c', protocol: 'dns', up: 0, down: 10},
  ];
  const {nodes, ribbons: list} = ribbons(links, {height: 210, gap: 0, right: 2});
  assert.deepEqual(nodes[0].map(node => node.name), ['phone', 'laptop']); assert.deepEqual(nodes[1].map(node => node.name), ['a', '2 more']);
  assert.equal(list.length, 3);
  for (const side of nodes) { assert.ok(Math.abs(side.reduce((total, node) => total + node.size, 0) - 210) < 1e-9); side.forEach(node => assert.ok(Math.abs(node.next - node.y - node.size) < 1e-9)); }
  assert.deepEqual(ribbons([], {height: 100}), {nodes: [], ribbons: []});
});
