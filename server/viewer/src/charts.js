// Arithmetic of the charts: no DOM here, so that it can be tested.

// Eight hues in an order whose neighbours stay apart for colour-blind readers, checked on the surface of the panels.
export const HUES = ['#338ced', '#e76624', '#00a888', '#d28e05', '#e24d8b', '#0aac23', '#9887ef', '#eb6263'];
export const REST = '#64768a';
export const STATE = {good: '#0aac23', warning: '#fbb315', serious: '#f18a59', critical: '#dc3c3d'};

// A thing keeps its hue while it is on screen, whatever its rank; a new one takes the hue of one that left.
const taken = {};
export function hues(dimension, keys) {
  const used = taken[dimension] ||= new Map(), wanted = keys.filter(Boolean).slice(0, HUES.length);
  for (const key of wanted) {
    if (used.has(key)) continue;
    const busy = new Set(used.values()), free = HUES.findIndex((_, index) => !busy.has(index));
    if (free >= 0) { used.set(key, free); continue; }
    const gone = [...used.keys()].find(known => !wanted.includes(known));
    const index = used.get(gone);
    used.delete(gone); used.set(key, index);
  }
  return key => used.has(key) ? HUES[used.get(key)] : REST;
}
export const forgetHues = () => Object.keys(taken).forEach(dimension => delete taken[dimension]);

// Lines in the order of their hues, which is the order that keeps neighbours apart; the rest goes outside.
export function paint(lines, dimension) {
  const hue = hues(dimension, lines.map(line => line.key));
  return lines.map(line => ({...line, color: line.color || (line.key ? hue(line.key) : REST)}))
    .sort((a, b) => (HUES.indexOf(a.color) + 1 || 99) - (HUES.indexOf(b.color) + 1 || 99));
}

const UNITS = ['bit/s', 'kbit/s', 'Mbit/s', 'Gbit/s', 'Tbit/s'];
export function rate(bits) {
  let value = Math.max(0, bits || 0), unit = 0;
  while (value >= 1000 && unit < UNITS.length - 1) { value /= 1000; unit++; }
  return `${unit && value < 10 ? value.toFixed(1) : Math.round(value)} ${UNITS[unit]}`;
}
export const plural = (count, one, many = one + 's') => `${Number(count || 0).toLocaleString()} ${count === 1 ? one : many}`;
export const percent = (part, whole) => whole ? `${Math.round(100 * part / whole)} %` : '—';
export const ms = value => value == null ? '—' : value < 1 ? '<1 ms' : value < 1000 ? `${Math.round(value)} ms` : `${(value / 1000).toFixed(1)} s`;
export function span(seconds) {
  const value = Math.max(0, Math.round(seconds || 0));
  return value < 60 ? `${value} s` : value < 3600 ? `${Math.floor(value / 60)} min` : value < 86400 ? `${Math.floor(value / 3600)} h` : `${Math.floor(value / 86400)} d`;
}
export const ago = (at, now) => at ? `${span(now - at)} ago` : '—';

// Round ticks from zero, at most `count`, that reach `most`.
export function ticks(most, count = 3) {
  if (!(most > 0)) return [0, 1];
  const raw = most / count, power = 10 ** Math.floor(Math.log10(raw)), step = [1, 2, 2.5, 5, 10].find(factor => factor * power >= raw * 0.9999) * power;
  return Array.from({length: Math.ceil(most / step - 1e-9) + 1}, (_, index) => index * step);
}

// Values per second of each line, stacked up (`down`, what devices receive) and down (`up`, what they send).
// `elapsed` is how long the last point has been filling.
export function stack(lines, step, {scale = 1, elapsed = step} = {}) {
  const slots = lines[0]?.down.length || 0, above = new Array(slots).fill(0), below = new Array(slots).fill(0);
  const bands = lines.map(line => {
    const side = (values, base) => base.map((low, at) => {
      const time = at === slots - 1 ? Math.max(elapsed, step / 4) : step;
      return [low, base[at] = low + (values?.[at] || 0) * scale / time];
    });
    return {...line, above: side(line.down, above), below: side(line.up, below)};
  });
  return {bands, above, below, most: Math.max(0, ...above, ...below), hasBelow: below.some(Boolean)};
}

// Time at the right edge of a chart that slides. It stays `lag` behind, so the newest point is always complete.
export const edge = (data, clock, lag) => data.now + (clock - data.receivedAt) / 1000 - lag;

// Devices on the left, destinations on the right, and a ribbon as thick as the traffic between them.
export function ribbons(links, {height, gap = 10, left = 8, right = 12} = {}) {
  const sum = (key, name) => {
    const nodes = new Map();
    for (const link of links) {
      const node = nodes.get(link[key]) || {key: link[key], name: link[name], bytes: 0};
      node.bytes += link.up + link.down; nodes.set(link[key], node);
    }
    return [...nodes.values()].sort((a, b) => b.bytes - a.bytes || String(a.key).localeCompare(String(b.key)));
  };
  const fold = (nodes, most) => nodes.length <= most ? nodes : [...nodes.slice(0, most - 1), {key: '', name: `${nodes.length - most + 1} more`, bytes: nodes.slice(most - 1).reduce((total, node) => total + node.bytes, 0)}];
  const sides = [fold(sum('device', 'deviceName'), left), fold(sum('destination', 'destination'), right)];
  const total = links.reduce((all, link) => all + link.up + link.down, 0);
  if (!total) return {nodes: [], ribbons: []};
  const most = Math.max(sides[0].length, sides[1].length), scale = Math.max(0, height - gap * (most - 1)) / total;
  for (const nodes of sides) {
    let y = (height - total * scale - gap * (nodes.length - 1)) / 2;
    for (const node of nodes) { Object.assign(node, {y, size: node.bytes * scale, next: y}); y += node.size + gap; }
  }
  const find = (nodes, key) => nodes.find(node => node.key === key) || nodes.at(-1), merged = new Map();
  for (const link of links) {
    const from = find(sides[0], link.device), to = find(sides[1], link.destination), id = `${from.key}\n${to.key}`;
    const ribbon = merged.get(id) || {id, from, to, bytes: 0, up: 0, down: 0, protocols: new Map()};
    ribbon.bytes += link.up + link.down; ribbon.up += link.up; ribbon.down += link.down;
    ribbon.protocols.set(link.protocol, (ribbon.protocols.get(link.protocol) || 0) + link.up + link.down);
    merged.set(id, ribbon);
  }
  const at = (nodes, node) => nodes.indexOf(node);
  const list = [...merged.values()].sort((a, b) => at(sides[0], a.from) - at(sides[0], b.from) || at(sides[1], a.to) - at(sides[1], b.to));
  for (const ribbon of list) {
    ribbon.size = ribbon.bytes * scale;
    ribbon.y0 = ribbon.from.next + ribbon.size / 2; ribbon.from.next += ribbon.size;
    ribbon.protocol = [...ribbon.protocols].sort((a, b) => b[1] - a[1])[0][0];
  }
  for (const ribbon of [...list].sort((a, b) => at(sides[0], a.from) - at(sides[0], b.from))) { ribbon.y1 = ribbon.to.next + ribbon.size / 2; ribbon.to.next += ribbon.size; }
  return {nodes: sides, ribbons: list};
}
