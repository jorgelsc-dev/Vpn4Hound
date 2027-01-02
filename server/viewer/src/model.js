export const SOURCES = [
  { value: 'all', title: 'Recent mix', hint: 'Recent sample: up to 200 matching packets plus retained MITM/flow/proxy records. Choose VPN packets for full stored history.' },
  { value: 'packets', title: 'VPN packets', hint: 'Packet history · filters search SQLite, including older captures.' },
  { value: 'mitm', title: 'MITM HTTP', hint: 'Decoded transparent HTTP · latest 200 retained records.' },
  { value: 'flows', title: 'TCP / TLS', hint: 'Completed connections · latest 200 records. Active connections appear when they close.' },
  { value: 'http', title: 'Proxy HTTP', hint: 'Explicit browser proxy and Fetch · bounded in-memory requests.' },
];
export const KINDS = {packets: 'PKT', mitm: 'MITM', flows: 'FLOW', http: 'PROXY'};
export const endpoint = (ip, port) => ip ? `${ip}${port ? ':' + port : ''}` : '—';
const timeFormatter = new Intl.DateTimeFormat(undefined, {hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit', fractionalSecondDigits: 3});
const dayFormatter = new Intl.DateTimeFormat();
const fullFormatter = new Intl.DateTimeFormat(undefined, {dateStyle: 'medium', timeStyle: 'medium'});
export function timestamp(row) {
  const value = row.created_at ?? row.timestamp ?? row.time;
  return typeof value === 'number' ? value * 1000 : Date.parse(value) || 0;
}
export function normalize(row, source) {
  let host = '', urlPort = 0;
  if (row.url) try { const url = new URL(row.url); host = url.hostname; urlPort = Number(url.port) || (url.protocol === 'https:' ? 443 : url.protocol === 'http:' ? 80 : 0); } catch { /* Not every flow has a URL. */ }
  const time = timestamp(row);
  return { ...row, uid: source + ':' + row.id, src: source, kind: KINDS[source], time, clock: time ? timeFormatter.format(time) : '—', day: time ? dayFormatter.format(time) : '—', dateLabel: time ? fullFormatter.format(time) : '—', protocol: source === 'packets' ? row.proto : row.method || 'TCP',
    host: source === 'packets' ? row.domain || '' : row.sni || host,
    source: source === 'packets' ? endpoint(row.src_ip, row.src_port) : row.client || row.method || '—',
    destination: source === 'packets' ? endpoint(row.dst_ip, row.dst_port) : host || '—',
    length: source === 'packets' ? row.length : (row.upBytes || 0) + (row.downBytes || 0),
    summary: row.summary || row.url || row.mode || '', urlPort,
    state: source === 'packets' ? '' : row.error || (row.status >= 400 ? 'HTTP error' : row.mode?.includes('passthrough') || row.mode === 'encrypted tunnel' ? 'Encrypted' : row.mode?.includes('decrypted') ? 'Decrypted' : row.mode === 'HTTP plaintext' ? 'Plaintext HTTP' : row.status ? `HTTP ${row.status}` : 'Raw TCP'),
  };
}
export const emptyFilters = () => ({q: '', protocol: [], ip: '', src: '', dst: '', port: '', window: 'all', since: '', until: '', min_bytes: '', max_bytes: '', state: 'all', host: '', status: '', not_protocol: [], not_ip: '', not_port: '', not_host: '', not_status: '', not_q: ''});
export function bounds(filters, now = Date.now()) {
  return {
    since: filters.window !== 'all' ? new Date(now - Number(filters.window) * 60000).toISOString() : filters.since ? new Date(filters.since).toISOString() : '',
    until: filters.until ? new Date(filters.until).toISOString() : '',
  };
}
const SERVER_SORT = {created_at: 'created_at', protocol: 'proto', proto: 'proto', source: 'src_ip', src_ip: 'src_ip', destination: 'dst_ip', dst_ip: 'dst_ip', length: 'length'};
export function packetParams(filters, page, limit, sort, now = Date.now()) {
  const query = new URLSearchParams({page, limit, sort: SERVER_SORT[sort[0]?.key] || 'created_at', order: sort[0]?.order || 'desc'});
  for (const [key, value] of Object.entries({...filters, ...bounds(filters, now)})) {
    if (['window', 'state', 'status', 'not_status'].includes(key)) continue;
    const text = Array.isArray(value) ? value.join(',') : String(value ?? '').trim();
    if (text !== '') query.set(key, text);
  }
  return query;
}
// `404`, `>=400`, `<300`, `4xx` or `error`; an unparsable spec does not filter.
export function statusMatches(row, spec) {
  const text = String(spec).trim().toLowerCase(), code = Number(row.status) || 0;
  if (text === 'error') return !!row.error || code >= 400;
  const family = text.match(/^(\d)xx$/);
  if (family) return Math.floor(code / 100) === Number(family[1]);
  const match = text.match(/^(>=|<=|>|<|=)?(\d{3})$/);
  if (!match) return true;
  const n = Number(match[2]);
  return code > 0 && {'>=': code >= n, '<=': code <= n, '>': code > n, '<': code < n, '=': code === n}[match[1] || '='];
}
export function filterRows(rows, filters, now = Date.now()) {
  const {since, until} = bounds(filters, now);
  const q = String(filters.q || '').trim().toLowerCase();
  return rows.filter(row => {
    const text = [row.summary, row.host, row.source, row.destination, row.protocol, row.mode].join(' ').toLowerCase();
    const ip = String(filters.ip || '').trim(), src = String(filters.src || '').trim(), dst = String(filters.dst || '').trim();
    const host = String(filters.host || '').trim().toLowerCase();
    if (q && !text.includes(q)) return false;
    if (host && !`${row.host || ''} ${row.destination} ${row.summary} ${row.url || ''}`.toLowerCase().includes(host)) return false;
    if (filters.status && !statusMatches(row, filters.status)) return false;
    const notHost = String(filters.not_host || '').trim().toLowerCase(), words = String(filters.not_q || '').toLowerCase().split(/\s+/).filter(Boolean);
    if (filters.not_protocol?.includes(row.protocol?.toLowerCase())) return false;
    if (filters.not_ip && [row.src_ip, row.dst_ip, row.client, row.destination].includes(String(filters.not_ip).trim())) return false;
    if (filters.not_port && [row.src_port, row.dst_port, row.urlPort].includes(Number(filters.not_port))) return false;
    if (notHost && `${row.host || ''} ${row.destination} ${row.summary} ${row.url || ''}`.toLowerCase().includes(notHost)) return false;
    if (words.some(word => text.includes(word))) return false;
    if (filters.not_status && row.status && statusMatches(row, filters.not_status)) return false;
    if (filters.protocol.length && !filters.protocol.includes(row.protocol?.toLowerCase())) return false;
    if (ip && ![row.src_ip, row.dst_ip, row.client, row.destination].includes(ip)) return false;
    if (src && (row.src_ip || row.client) !== src || dst && (row.dst_ip || row.destination) !== dst) return false;
    if (filters.port && ![row.src_port, row.dst_port, row.urlPort].includes(Number(filters.port))) return false;
    if (since && row.time < Date.parse(since) || until && row.time > Date.parse(until)) return false;
    if (filters.min_bytes !== '' && row.length < Number(filters.min_bytes) || filters.max_bytes !== '' && row.length > Number(filters.max_bytes)) return false;
    const state = filters.state;
    return state === 'all' || state === 'opened' && (row.state === 'Decrypted' || row.state === 'Plaintext HTTP') || state === 'failed' && (row.error || row.status >= 400) || state === 'encrypted' && row.state === 'Encrypted' ||
      state === 'decrypted' && row.state === 'Decrypted' || state === 'success' && row.status >= 200 && row.status < 400;
  });
}
export function sortRows(rows, sort) {
  const {key = 'created_at', order = 'desc'} = sort[0] || {};
  return [...rows].sort((a, b) => {
    const left = key === 'created_at' ? a.time : a[key], right = key === 'created_at' ? b.time : b[key];
    const difference = typeof left === 'number' && typeof right === 'number' ? left - right : String(left ?? '').localeCompare(String(right ?? ''));
    return (difference || a.id - b.id) * (order === 'desc' ? -1 : 1);
  });
}
export function csv(rows) {
  const keys = ['id', 'kind', 'created_at', 'protocol', 'source', 'destination', 'length', 'status', 'summary', 'state'];
  const cell = value => {
    let text = String(value ?? '');
    if (/^[=+@\-\t\r\n]/.test(text)) text = "'" + text;
    return '"' + text.replaceAll('"', '""') + '"';
  };
  return [keys.join(','), ...rows.map(row => keys.map(key => cell(key === 'created_at' ? new Date(row.time).toISOString() : row[key])).join(','))].join('\r\n');
}
export function bytes(value) {
  if (value >= 1048576) return `${(value / 1048576).toFixed(1)} MiB`;
  if (value >= 1024) return `${(value / 1024).toFixed(1)} KiB`;
  return `${value || 0} B`;
}

// Query bar: `proto:dns ip:10.77.0.2 port:443 host:example.com size:>500 last:15m state:failed in:mitm free text`.
const FIELDS = {proto: 'protocol', protocol: 'protocol', method: 'protocol', ip: 'ip', src: 'src', dst: 'dst', port: 'port', host: 'host', domain: 'host', url: 'host',
  status: 'status', code: 'status', state: 'state', last: 'window', since: 'window', size: 'size', bytes: 'size', len: 'size', in: 'source', type: 'source'};
const STATES = ['all', 'opened', 'failed', 'encrypted', 'decrypted', 'success'];
const unquote = text => text.replace(/^"|"$/g, '');
export function tokenize(text) {
  return [...String(text || '').matchAll(/(-?)([a-z_]+):("[^"]*"|\S*)|"[^"]*"|\S+/gi)].map(match => {
    const field = match[2] && FIELDS[match[2].toLowerCase()];
    return field ? {raw: match[0], key: match[2].toLowerCase(), field, value: unquote(match[3]), neg: !!match[1]} : {raw: match[0], key: null, field: null, value: unquote(match[0])};
  });
}
const NEGATABLE = {protocol: 'not_protocol', ip: 'not_ip', port: 'not_port', host: 'not_host', status: 'not_status'};
const STATUS_SPEC = /^(error|\dxx|(>=|<=|>|<|=)?\d{3})$/i;
export function parseQuery(text) {
  const filters = emptyFilters(), free = [], excluded = [], issues = [];
  let source = null;
  const sizeBound = value => Math.min(65535, Number(value));
  for (const token of tokenize(text)) {
    const {field, value} = token, bad = reason => issues.push(`${token.raw}: ${reason}`);
    if (!field) {
      if (token.raw.length > 1 && token.raw.startsWith('-') && !token.raw.startsWith('-"')) excluded.push(token.raw.slice(1)); else free.push(value);
      continue;
    }
    if (!value) { bad('missing value'); continue; }
    if (field === 'status' && !STATUS_SPEC.test(value)) { bad('use 404, >=400, 5xx or error'); continue; }
    if (token.neg) {
      const key = NEGATABLE[field];
      if (!key) bad('only proto, ip, port, host, status and plain words can be excluded');
      else if (field === 'protocol') filters.not_protocol.push(...value.toLowerCase().split(',').filter(Boolean));
      else filters[key] = value;
      continue;
    }
    if (field === 'protocol') filters.protocol.push(...value.toLowerCase().split(',').filter(Boolean));
    else if (field === 'state') STATES.includes(value.toLowerCase()) ? filters.state = value.toLowerCase() : bad('use ' + STATES.join(', '));
    else if (field === 'window') {
      const match = value.match(/^(\d+)([mhd])$/i);
      match ? filters.window = String(Number(match[1]) * {m: 1, h: 60, d: 1440}[match[2].toLowerCase()]) : bad('use 15m, 2h or 1d');
    } else if (field === 'size') {
      const match = value.match(/^(>=|<=|>|<)?(\d+)(?:-(\d+))?$/);
      if (!match) bad('use >500, <=1000, 100-500 or 512');
      else if (match[3]) { filters.min_bytes = sizeBound(match[2]); filters.max_bytes = sizeBound(match[3]); }
      else if (match[1]?.startsWith('>')) filters.min_bytes = sizeBound(match[2]) + (match[1] === '>' ? 1 : 0);
      else if (match[1]?.startsWith('<')) filters.max_bytes = Math.max(0, sizeBound(match[2]) - (match[1] === '<' ? 1 : 0));
      else filters.min_bytes = filters.max_bytes = sizeBound(match[2]);
    } else if (field === 'source') SOURCES.some(item => item.value === value.toLowerCase()) ? source = value.toLowerCase() : bad('use ' + SOURCES.map(item => item.value).join(', '));
    else filters[field] = value;
  }
  filters.q = free.join(' ');
  filters.not_q = excluded.join(' ');
  return {filters, source, issues};
}
export const keyedTokens = text => tokenize(text).filter(token => token.field);
export const removeToken = (text, raw) => String(text).replace(raw, ' ').replace(/\s+/g, ' ').trim();
export function setToken(text, key, value) {
  const kept = tokenize(text).filter(token => token.key !== key || token.neg).map(token => token.raw);
  if (value !== '' && value != null) kept.push(`${key}:${/\s/.test(value) ? `"${value}"` : value}`);
  return kept.join(' ');
}
export const hasToken = (text, key, value) => tokenize(text).some(token => token.key === key && !token.neg && token.value.toLowerCase().split(',').includes(String(value).toLowerCase()));
export const toggleToken = (text, key, value) => hasToken(text, key, value) ? setToken(text, key, '') : setToken(text, key, value);

// 16-byte rows: offset, hex, ASCII. Input is the server's hex string, spaced or not.
export function hexdump(hex) {
  const pairs = String(hex || '').match(/[0-9a-f]{2}/gi) || [], lines = [];
  for (let offset = 0; offset < pairs.length; offset += 16) {
    const chunk = pairs.slice(offset, offset + 16);
    const ascii = chunk.map(pair => { const code = parseInt(pair, 16); return code >= 32 && code < 127 ? String.fromCharCode(code) : '.'; }).join('');
    lines.push(`${offset.toString(16).padStart(8, '0')}  ${chunk.join(' ').padEnd(47)}  ${ascii}`);
  }
  return lines.join('\n');
}

// The panel in the tunnel takes requests of up to 384 KiB.
export const UPLOAD_PIECE = 256 * 1024;

// The lines of a key log (ASCII), without comments, in texts that fit in one request.
export function keylogPieces(text, size = UPLOAD_PIECE) {
  const pieces = [];
  let piece = '';
  for (const line of text.split(/\r?\n/)) {
    if (!line || line.startsWith('#') || line.length > size) continue;
    if (piece.length + line.length + 1 > size) { pieces.push(piece); piece = ''; }
    piece += line + '\n';
  }
  return piece ? [...pieces, piece] : pieces;
}
