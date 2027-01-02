<script setup>
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { api, live, notify, refresh } from './store.js';

const props = defineProps({mode: {type: String, default: 'logs'}});
const tab = ref('vpn'), text = ref(''), component = ref('all'), level = ref('INFO'), events = ref([]), busy = ref(false);
let timer;

async function load() {
  if (busy.value || props.mode !== 'logs') return;
  busy.value = true;
  try {
    if (tab.value === 'events') {
      const result = await api(`/api/manage/events?component=${component.value}&level=${level.value}&limit=100`);
      events.value = result.rows.map(({time, level, component, event, ...rest}) => `${time} ${level} ${component} ${event} ${JSON.stringify(rest)}`);
    } else text.value = (await api('/api/manage/logs/' + tab.value)).text;
  } catch (error) { notify(error.message, 'error'); }
  finally { busy.value = false; }
}
watch([tab, component, level], load);
onMounted(() => { if (props.mode === 'logs') { load(); timer = setInterval(() => { if (!document.hidden) load(); }, 5000); } else refresh('diag'); });
onUnmounted(() => clearInterval(timer));
const levelColor = {ok: 'success', warning: 'warning', error: 'error', info: 'info'};
</script>

<template>
  <section v-if="mode === 'checks'" class="v4h-panel">
    <div class="v4h-panel-head"><h3>Traffic path checks</h3><v-btn size="x-small" variant="text" href="/api/manage/diagnostics" download="vpn4hound-server-diagnostics.json">Download report</v-btn></div>
    <p v-if="!live.diag" class="v4h-muted">Loading diagnostics…</p>
    <div v-for="check in live.diag?.checks" :key="check.code" class="v4h-check"><v-chip size="x-small" :color="levelColor[check.level]" variant="tonal">{{ check.level }}</v-chip><span>{{ check.message }}</span></div>
  </section>
  <section v-else class="v4h-panel">
    <div class="v4h-panel-head"><h3>Logs &amp; events</h3></div>
    <v-tabs v-model="tab" density="compact" color="primary"><v-tab value="vpn">VPN log</v-tab><v-tab value="mitm">MITM log</v-tab><v-tab value="events">Events</v-tab></v-tabs>
    <div v-if="tab === 'events'" class="v4h-fields v4h-row2">
      <v-select v-model="component" label="Component" :items="[{title: 'All', value: 'all'}, {title: 'Web', value: 'web'}, {title: 'VPN server', value: 'vpn'}, {title: 'Capture', value: 'capture'}, {title: 'MITM', value: 'mitm'}]" />
      <v-select v-model="level" label="Minimum level" :items="[{title: 'Info', value: 'INFO'}, {title: 'Warning', value: 'WARNING'}, {title: 'Error', value: 'ERROR'}]" />
    </div>
    <pre class="v4h-pre">{{ tab === 'events' ? events.join('\n') || 'No events at this level yet.' : text || 'No log yet.' }}</pre>
  </section>
</template>
