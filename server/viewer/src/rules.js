// The rules of policy.json as a form, and the other way round. Nothing here talks to the server.
export const ACTIONS = [
  {value: 'reject', title: 'Block and say so'}, {value: 'drop', title: 'Block in silence'}, {value: 'allow', title: 'Allow'}, {value: 'limit', title: 'Slow down'}, {value: 'watch', title: 'Only watch'}];
export const TONES = {reject: 'error', drop: 'error', allow: 'success', limit: 'warning', watch: 'info'};
export const DAYS = [{value: 'mon', title: 'Mon'}, {value: 'tue', title: 'Tue'}, {value: 'wed', title: 'Wed'}, {value: 'thu', title: 'Thu'}, {value: 'fri', title: 'Fri'}, {value: 'sat', title: 'Sat'}, {value: 'sun', title: 'Sun'}];
export const PROTOCOLS = ['tcp', 'udp', 'icmp', 'icmpv6'];
export const METHODS = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE', 'HEAD', 'OPTIONS', 'CONNECT', 'TRACE'];
const LISTS = ['domains', 'dst'], TEXTS = ['domain_regex', 'url_regex', 'payload_regex', 'alert', 'reason'];
const RATES = {down: 'download_bytes_per_second', up: 'upload_bytes_per_second', packets: 'packets_per_second', flows: 'new_flows_per_second'};
const KB = 1000;

export const blank = () => ({id: '', action: 'reject', direction: 'out', priority: 0, peers: [], domains: '', dst: '', proto: [], ports: '', domain_regex: '', url_regex: '', methods: [], payload_regex: '',
  days: [], from: '', to: '', until: '', down: '', up: '', packets: '', flows: '', shared: false, alert: '', terminate: false, reason: ''});

export const TEMPLATES = [
  {title: 'Block a site', about: 'It and everything under it', form: {id: 'no-site', domains: 'example.com'}},
  {title: 'Block by pattern', about: 'Names that follow a regular expression', form: {id: 'no-pattern', domain_regex: '(^|\\.)(ads?|track(er|ing)?)[0-9]*\\.'}},
  {title: 'Bedtime', about: 'No Internet at night', form: {id: 'bedtime', from: '22:00', to: '07:00'}},
  {title: 'Speed limit', about: 'So that one device does not take it all', form: {id: 'slow', action: 'limit', down: '1000', up: '500'}},
  {title: 'No file sharing between networks', about: 'SMB, NetBIOS and remote desktop', form: {id: 'no-smb', action: 'drop', proto: ['tcp', 'udp'], ports: '137-139, 445, 3389'}},
  {title: 'Close a device to the others', about: 'Nobody opens connections to it', form: {id: 'closed', action: 'drop', direction: 'in'}},
  {title: 'Attack patterns', about: 'Log4Shell and paths that climb, in what is not encrypted', form: {id: 'attacks', action: 'drop', payload_regex: '\\$\\{jndi:|\\.\\./\\.\\./', alert: 'high'}},
];

const split = text => String(text || '').split(/[\s,;]+/).filter(Boolean);
const pad = number => String(number).padStart(2, '0');
// The local time that an <input type="datetime-local"> shows.
const local = seconds => { const at = new Date(seconds * 1000); return `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}T${pad(at.getHours())}:${pad(at.getMinutes())}`; };
export const portsText = ports => (ports || []).map(([low, high]) => low === high ? `${low}` : `${low}-${high}`).join(', ');

export function readPorts(text) {
  return split(String(text || '').replace(/\s*-\s*/g, '-')).map(part => {
    const match = /^(\d{1,5})(?:-(\d{1,5}))?$/.exec(part), low = Number(match?.[1]), high = Number(match?.[2] ?? match?.[1]);
    if (!match || high > 65535 || low > high) throw new Error(`"${part}" is not a port or a range such as 8000-8100.`);
    return [low, high];
  });
}

export function toForm(rule) {
  const form = blank();
  for (const key of ['id', 'action', 'direction', 'priority', 'peers', 'proto', 'methods', 'terminate', ...TEXTS]) if (rule[key] != null) form[key] = Array.isArray(rule[key]) ? [...rule[key]] : rule[key];
  for (const key of LISTS) form[key] = (rule[key] || []).join('\n');
  form.ports = portsText(rule.ports);
  Object.assign(form, {days: [...(rule.schedule?.days || [])], from: rule.schedule?.from || '', to: rule.schedule?.to || '', until: rule.until ? local(rule.until) : ''});
  for (const [key, field] of Object.entries(RATES)) if (rule.limit?.[field]) form[key] = String(['down', 'up'].includes(key) ? rule.limit[field] / KB : rule.limit[field]);
  form.shared = !!rule.limit?.shared;
  return form;
}

// Keeps the fields of `old` that the form does not show, such as its author and its state.
export function fromForm(form, old = {}) {
  const rule = {id: form.id.trim(), action: form.action};
  for (const key of ['state', 'author']) if (old[key] != null) rule[key] = old[key];
  if (Number(form.priority)) rule.priority = Math.trunc(Number(form.priority));
  if (form.direction === 'in') rule.direction = 'in';
  for (const key of ['peers', 'proto', 'methods']) if (form[key].length) rule[key] = [...form[key]];
  for (const key of LISTS) if (split(form[key]).length) rule[key] = split(form[key]);
  for (const key of TEXTS) if (form[key]) rule[key] = form[key];
  const ports = readPorts(form.ports);
  if (ports.length) rule.ports = ports;
  if (form.days.length || form.from || form.to) {
    rule.schedule = {...(form.days.length ? {days: [...form.days]} : {}), ...(form.from ? {from: form.from} : {}), ...(form.to ? {to: form.to} : {})};
  }
  if (form.until) rule.until = Math.round(new Date(form.until).getTime() / 1000);
  if (form.action === 'limit') {
    rule.limit = {};
    for (const [key, field] of Object.entries(RATES)) if (Number(form[key]) > 0) rule.limit[field] = Number(form[key]) * (['down', 'up'].includes(key) ? KB : 1);
    if (old.limit?.burst != null) rule.limit.burst = old.limit.burst;
    if (form.shared) rule.limit.shared = true;
  }
  if (form.terminate) rule.terminate = true; else if (rule.schedule && old.terminate === false) rule.terminate = false;
  return rule;
}

const some = (list, most = 3) => list.length > most ? `${list.slice(0, most).join(', ')} and ${list.length - most} more` : list.join(', ');
export function what(rule) {
  const parts = [];
  if (rule.domains) parts.push(some(rule.domains));
  if (rule.domain_regex) parts.push(`names like /${rule.domain_regex}/`);
  if (rule.methods) parts.push(some(rule.methods));
  if (rule.url_regex) parts.push(`addresses like /${rule.url_regex}/`);
  if (rule.payload_regex) parts.push(`contents like /${rule.payload_regex}/`);
  if (rule.dst) parts.push(`${rule.direction === 'in' ? 'from' : 'to'} ${some(rule.dst)}`);
  if (rule.proto) parts.push(rule.proto.join('/').toUpperCase());
  if (rule.ports) parts.push(`port ${portsText(rule.ports)}`);
  const limit = rule.limit || {}, speed = rate => rate >= 1e6 ? `${rate / 1e6} MB/s` : `${rate / KB} kB/s`;
  if (limit[RATES.down]) parts.push(`↓ ${speed(limit[RATES.down])}`);
  if (limit[RATES.up]) parts.push(`↑ ${speed(limit[RATES.up])}`);
  if (limit[RATES.packets]) parts.push(`${limit[RATES.packets]} packets/s`);
  if (limit[RATES.flows]) parts.push(`${limit[RATES.flows]} new connections/s`);
  return parts.join(' · ') || (rule.direction === 'in' ? 'every incoming connection' : 'everything');
}
export function when(rule, now = Date.now()) {
  const {days, from, to} = rule.schedule || {};
  const hours = rule.schedule ? `${days ? days.join(', ') : 'every day'}${from || to ? ` ${from || '00:00'}–${to || '24:00'}` : ''}` : '';
  const end = rule.until ? rule.until * 1000 <= now ? 'ended' : `until ${new Date(rule.until * 1000).toLocaleString()}` : '';
  return [hours, end].filter(Boolean).join(' · ') || 'always';
}
// In the order in which the server looks at them.
export const ordered = rules => [...(rules || [])].filter(rule => rule.state !== 'deleted').sort((a, b) => (b.priority || 0) - (a.priority || 0) || (a.id < b.id ? -1 : 1));
export function freeId(rules, wanted) { const used = new Set((rules || []).map(rule => rule.id)); let id = wanted, turn = 2; while (used.has(id)) id = `${wanted}-${turn++}`; return id; }
// Changes in a document: `old` is the identifier of the rule that `rule` replaces.
export function put(document, rule, old) {
  const rules = (document.rules || []).filter(item => !(item.id === rule.id && item.state === 'deleted'));
  if (rules.some(item => item.id === rule.id && item.id !== old)) throw new Error(`There is a rule ${rule.id} already.`);
  const at = rules.findIndex(item => item.id === old);
  return {...document, rules: at < 0 ? [...rules, rule] : rules.map((item, index) => index === at ? rule : item)};
}
export const setState = (document, id, state) => ({...document, rules: (document.rules || []).map(rule => rule.id === id ? {...rule, state} : rule)});
// A rule that lets a blocked connection through, for the device that asked.
export const exception = row => ({...blank(), id: `allow-${(row.name || row.address).split('/')[0].replace(/[^a-zA-Z0-9_.-]/g, '-').slice(0, 50)}`, action: 'allow', priority: 100, peers: [row.peer],
  ...(row.name ? {domains: row.name.split('/')[0]} : {dst: `${row.address}/${row.address.includes(':') ? 128 : 32}`, ports: row.port ? String(row.port) : ''}), direction: row.direction === 'in' ? 'in' : 'out'});
