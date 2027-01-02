// What the views by protocol share: one window of time and one device for all of them, and polling.
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import { api, live, prefs } from './store.js';

export const WINDOWS = [{value: 120, title: '2 min'}, {value: 300, title: '5 min'}, {value: 900, title: '15 min'}, {value: 3600, title: '1 h'}, {value: 21600, title: '6 h'}, {value: 86400, title: '24 h'}];
export const pace = seconds => seconds <= 300 ? 2000 : seconds <= 900 ? 5000 : seconds <= 3600 ? 10000 : 30000;
export const paused = ref(false);
export const known = reactive(new Map()); // devices seen, by address
export const devices = computed(() => {
  const all = new Map(known);
  for (const peer of live.state?.peers || []) if (peer.ip) all.set(peer.ip, peer.name);
  return [{title: 'All devices', value: ''}, ...[...all].map(([ip, name]) => ({title: name === ip ? ip : `${name} · ${ip}`, value: ip}))];
});

// Reads `sources` (name → function that returns a path) again and again. The last answer stays on screen while the next one comes.
export function useViews(sources, {every} = {}) {
  const data = reactive({}), state = reactive({error: '', busy: false});
  let timer, controller, generation = 0;
  const query = more => { const text = new URLSearchParams({seconds: prefs.views.seconds}); if (prefs.views.device) text.set('device', prefs.views.device); for (const [key, value] of Object.entries(more || {})) if (value) text.set(key, value); return text; };
  async function load(quiet = false) {
    const turn = ++generation;
    controller?.abort(); controller = new AbortController(); state.busy = !quiet;
    const names = Object.keys(sources);
    const results = await Promise.allSettled(names.map(name => { const path = sources[name](query); return path ? api(path, undefined, controller.signal) : null; }));
    if (turn !== generation) return;
    const errors = [];
    results.forEach((result, index) => {
      if (result.status === 'rejected') { if (result.reason?.name !== 'AbortError') errors.push(result.reason.message); return; }
      if (!result.value) return;
      if (result.value.available === false && result.value.message) errors.push(result.value.message);
      for (const device of result.value.devices || []) if (device.ip && device.name) known.set(device.ip, device.name);
      data[names[index]] = {...result.value, receivedAt: Date.now()};
    });
    state.error = [...new Set(errors)].join(' '); state.busy = false;
    plan();
  }
  function plan() { clearTimeout(timer); timer = setTimeout(() => { if (!document.hidden && !paused.value) load(true); else plan(); }, every?.() || pace(prefs.views.seconds)); }
  watch(() => [prefs.views.seconds, prefs.views.device], () => load());
  onMounted(() => load());
  onUnmounted(() => { ++generation; controller?.abort(); clearTimeout(timer); });
  return {data, state, load};
}
