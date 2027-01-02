import assert from 'node:assert/strict';
import test from 'node:test';
import { TEMPLATES, blank, exception, freeId, fromForm, ordered, put, readPorts, setState, toForm, what, when } from '../src/rules.js';

test('a rule survives the form', () => {
  const rule = {id: 'night', action: 'reject', state: 'disabled', author: 'me', priority: 7, direction: 'out', peers: ['@kids', 'tv'], proto: ['tcp'], domains: ['a.example', 'b.example'], dst: ['10.0.0.0/8'],
    domain_regex: '^x', alert: 'low', reason: 'school', ports: [[80, 80], [8000, 8100]], schedule: {days: ['mon'], from: '21:00', to: '07:00'}, until: 1800000000 - 1800000000 % 60};
  const {direction, ...kept} = rule;
  assert.deepEqual(fromForm(toForm(rule), rule), kept);
  const slow = {id: 's', action: 'limit', limit: {download_bytes_per_second: 500000, new_flows_per_second: 3, burst: 5, shared: true}};
  assert.deepEqual(fromForm(toForm(slow), slow), slow);
});

test('an empty form is a rule about everything', () => {
  assert.deepEqual(fromForm({...blank(), id: ' all '}), {id: 'all', action: 'reject'});
  assert.equal(what({}), 'everything');
  assert.equal(when({}), 'always');
});

test('ports are numbers or ranges', () => {
  assert.deepEqual(readPorts('80, 443 8000 - 8100'), [[80, 80], [443, 443], [8000, 8100]]);
  for (const bad of ['http', '70000', '9-3', '1-2-3']) assert.throws(() => readPorts(bad), /not a port/);
});

test('rules are described in words', () => {
  assert.equal(what({domains: ['a', 'b', 'c', 'd'], ports: [[1, 2]], limit: {download_bytes_per_second: 2e6}}), 'a, b, c and 1 more · port 1-2 · ↓ 2 MB/s');
  assert.equal(when({schedule: {from: '22:00'}}), 'every day 22:00–24:00');
  assert.equal(when({until: 1}), 'ended');
});

test('documents change without losing the rest', () => {
  const document = {default: 'drop', rules: [{id: 'a'}, {id: 'b', priority: 2}, {id: 'c', state: 'deleted'}]};
  assert.deepEqual(ordered(document.rules).map(rule => rule.id), ['b', 'a']);
  assert.throws(() => put(document, {id: 'b'}, 'a'), /already/);
  assert.deepEqual(put(document, {id: 'c', action: 'drop'}).rules.map(rule => rule.id), ['a', 'b', 'c']);
  const renamed = put(document, {id: 'z'}, 'a');
  assert.deepEqual([renamed.default, renamed.rules[0].id], ['drop', 'z']);
  assert.equal(setState(document, 'a', 'deleted').rules[0].state, 'deleted');
  assert.equal(freeId(document.rules, 'a'), 'a-2');
});

test('templates and exceptions are valid forms', () => {
  for (const template of TEMPLATES) assert.ok(fromForm({...blank(), ...template.form}).id, template.title);
  const rule = fromForm(exception({peer: 'tv', name: 'x.example/a?b', address: '1.1.1.1', port: 80}));
  assert.deepEqual(rule, {id: 'allow-x.example', action: 'allow', priority: 100, peers: ['tv'], domains: ['x.example']});
  assert.deepEqual(fromForm(exception({peer: 'tv', name: '', address: '2001:db8::1', port: 22})).dst, ['2001:db8::1/128']);
});
