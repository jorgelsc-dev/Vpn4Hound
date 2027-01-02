import { reactive, ref, watch } from 'vue';

export async function api(path, body, signal) {
  const controller = new AbortController(), abort = () => controller.abort();
  if (signal?.aborted) controller.abort(); else signal?.addEventListener('abort', abort, {once: true});
  // Only reads time out automatically; service mutations may legitimately
  // wait for a graceful shutdown and must not be retried after uncertainty.
  const timer = !body ? setTimeout(() => controller.abort(), 8000) : null;
  try {
    const response = await fetch(path, body ? {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify(body), signal: controller.signal} : {signal: controller.signal});
    const data = await response.json();
    if (!response.ok) throw new Error(data.error || `Request failed (${response.status})`);
    return data;
  } finally { clearTimeout(timer); signal?.removeEventListener('abort', abort); }
}

export const toast = reactive({show: false, text: '', color: 'info'});
export const notify = (text, color = 'info') => Object.assign(toast, {show: true, text, color});

// Which view is open, plus a one-shot request from the map to the table (source + query).
export const view = ref('map');
export const trafficRequest = ref(null);
export const nodeRequest = ref(null);
export function openNode(id) { nodeRequest.value = id; view.value = 'map'; }
export function openTraffic(source = 'all', query = '') { trafficRequest.value = {source, query}; view.value = 'traffic'; }

const DEFAULT_PREFS = {
  map: {labels: true, animate: true, metrics: true, lanes: true, pin: true, scale: 1, anchor: 0.07, layers: [1, 2, 3], kinds: ['vpn', 'ip', 'inspect', 'data', 'control'], pos: {}},
  traffic: {source: 'packets', query: '', columns: ['created_at', 'kind', 'protocol', 'host', 'source', 'destination', 'length', 'status', 'summary'], density: 'compact', refreshMs: 2500, pageSize: 25, cards: ['matching', 'decrypted', 'encrypted', 'failed', 'stored'], wide: false},
  views: {seconds: 300, device: '', by: 'device'},
};
const KEY = 'vpn4hound.ui.v1';
function load() {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) || '{}');
    return {map: {...DEFAULT_PREFS.map, ...saved.map}, traffic: {...DEFAULT_PREFS.traffic, ...saved.traffic}, views: {...DEFAULT_PREFS.views, ...saved.views}};
  } catch { return structuredClone(DEFAULT_PREFS); }
}
export const prefs = reactive(load());
watch(prefs, () => { try { localStorage.setItem(KEY, JSON.stringify(prefs)); } catch { /* Private mode: preferences stay in memory. */ } }, {deep: true});
export const resetPrefs = key => Object.assign(prefs[key], structuredClone(DEFAULT_PREFS[key]));

// Live server snapshots shared by both views; polled only while the tab is visible.
export const live = reactive({state: null, diag: null, inspection: null, packets: null, error: '', now: Date.now()});
const sources = {
  state: () => api('/api/manage/state'),
  diag: () => api('/api/manage/diagnostics'),
  inspection: () => api('/api/inspection'),
  packets: () => api('/api/packets?limit=1'),
};
const busy = new Set();
export async function refresh(name) {
  if (busy.has(name)) return;
  busy.add(name);
  try {
    // Ages are measured from the arrival: the clock of the server may differ from the one of this browser.
    live[name] = {...await sources[name](), receivedAt: Date.now()};
    if (name === 'state') live.error = '';
  }
  catch (error) { if (name === 'state') live.error = error.message; }
  finally { busy.delete(name); live.now = Date.now(); }
}
let timers = [];
export function startPolling() {
  if (timers.length) return;
  const every = (name, ms) => { refresh(name); timers.push(setInterval(() => { if (!document.hidden) refresh(name); }, ms)); };
  every('state', 5000); every('diag', 10000); every('inspection', 10000); every('packets', 10000);
}
export function stopPolling() { timers.forEach(clearInterval); timers = []; }

// POST a management action, show the server's message, then refresh the state snapshot.
export async function act(path, body = {}) {
  try {
    const result = await api(path, body);
    notify(result.message || 'Saved.', 'success');
    await refresh('state');
    return result;
  } catch (error) { notify(error.message, 'error'); return null; }
}

export const svc = name => live.state?.services?.[name];
export const running = name => !!(svc(name)?.running || svc(name)?.external);
