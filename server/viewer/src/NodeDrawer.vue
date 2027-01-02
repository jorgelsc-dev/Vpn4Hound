<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { mdiClose, mdiOpenInNew } from '@mdi/js';
import { HOST_TAG, statusOf } from './graph.js';
import { act, api, live, notify, openTraffic, refresh } from './store.js';
import ConfigForm from './ConfigForm.vue';
import PeersPanel from './PeersPanel.vue';
import LogsPanel from './LogsPanel.vue';
import OpenAllPanel from './OpenAllPanel.vue';
import CaPanel from './CaPanel.vue';
import KeylogPanel from './KeylogPanel.vue';
import DocPanel from './DocPanel.vue';
import OpsPanel from './OpsPanel.vue';
import SecurityPanel from './SecurityPanel.vue';
import DnsPanel from './DnsPanel.vue';
import AnalystPanel from './AnalystPanel.vue';
import PrivatePanel from './PrivatePanel.vue';
import SnifferPanel from './SnifferPanel.vue';
import InterfaceChoice from './InterfaceChoice.vue';

const props = defineProps({node: Object});
defineEmits(['close']);
const ctx = computed(() => ({state: live.state, diag: live.diag, inspection: live.inspection, packets: live.packets}));
const info = computed(() => statusOf(props.node.id, ctx.value));
const LABEL = {on: 'Active', off: 'Stopped', warn: 'Attention', error: 'Error', idle: 'Idle'};
const init = reactive({listen: '0.0.0.0:51821', subnet: '10.77.0.0/24', subnet6: ''}), fetchUrl = ref(''), fetching = ref(false), store = ref(null);

function serviceState(name) { return live.state?.services?.[name]; }
function disabled(name, action) {
  const service = serviceState(name), vpn = serviceState('vpn');
  if (!live.state?.initialized || !service) return true;
  if (name === 'vpn' && service.external && !service.running) return action === 'start' || !service.controllable;
  if (name === 'mitm' && action !== 'stop' && !vpn.networkNamespace) return true;
  return action === 'stop' && !service.running || action === 'start' && service.running;
}
const stateText = name => { const service = serviceState(name); return !service ? 'Loading…' : service.running ? 'Running' : service.external ? 'External process' : service.exitCode ? `Exit ${service.exitCode}` : 'Stopped'; };
const service = (name, action) => act(`/api/manage/services/${name}/${action}`);
const initialize = () => act('/api/manage/init', {listen: init.listen.trim(), subnet: init.subnet.trim(), ...(init.subnet6.trim() ? {subnet6: init.subnet6.trim()} : {})});
async function loadStore() { try { store.value = await api('/api/manage/datastore'); } catch (error) { notify(error.message, 'error'); } }
async function clearMemory() {
  if (!window.confirm('Clear all in-memory HTTP proxy captures? Packet history on disk is unchanged.')) return;
  await api('/api/clear', {confirm: 'clear'});
  notify('HTTP memory cleared. The packet database is unchanged.', 'success');
  loadStore();
}
async function fetchSample() {
  fetching.value = true;
  try {
    const url = new URL(fetchUrl.value);
    if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) throw new Error('Use an HTTP(S) URL without credentials.');
    const result = await api('/api/fetch', {url: url.href});
    notify(`Fetched through the proxy: HTTP ${result.status}${result.sampleTruncated ? ' · sample stopped at 1 MiB' : ''}.`, 'success');
  } catch (error) { notify(error.message, 'error'); }
  fetching.value = false;
}
watch(() => props.node.id, () => { if (props.node.panels.some(panel => panel.t === 'datastore')) loadStore(); refresh('state'); }, {immediate: true});
</script>

<template>
  <div class="v4h-drawer">
    <header class="v4h-drawer-head">
      <span class="v4h-badge">{{ node.id }}</span>
      <div class="v4h-grow"><h2>{{ node.title }}</h2><div class="v4h-muted">{{ node.sub }}</div></div>
      <v-btn icon variant="text" aria-label="Close card" @click="$emit('close')"><v-icon :icon="mdiClose" /></v-btn>
    </header>
    <div class="v4h-statusline">
      <v-chip size="small" variant="tonal" :class="'v4h-chip-' + info.status"><span class="v4h-dot" :class="info.status"></span>{{ LABEL[info.status] }}</v-chip>
      <v-chip size="small" variant="outlined">{{ HOST_TAG[node.host] }}</v-chip>
      <span class="v4h-muted v4h-mono">{{ info.metric }}</span>
    </div>
    <div v-if="live.error" class="v4h-alert-line"><v-alert type="error" variant="tonal" density="compact">{{ live.error }}</v-alert></div>

    <template v-for="(panel, index) in node.panels" :key="node.id + index">
      <ConfigForm v-if="panel.t === 'form'" :group="panel.group" :fields="panel.fields" :title="panel.title" />
      <PeersPanel v-else-if="panel.t === 'peers'" />
      <LogsPanel v-else-if="panel.t === 'logs'" mode="logs" />
      <LogsPanel v-else-if="panel.t === 'checks'" mode="checks" />

      <section v-else-if="panel.t === 'service'" class="v4h-panel">
        <div class="v4h-panel-head"><h3>{{ panel.name === 'vpn' ? 'Server listener' : 'Transparent MITM' }}</h3><v-chip size="x-small" variant="tonal">{{ stateText(panel.name) }}</v-chip></div>
        <div class="v4h-actions">
          <v-btn color="primary" :disabled="disabled(panel.name, 'start')" @click="service(panel.name, 'start')">Start</v-btn>
          <v-btn :disabled="disabled(panel.name, 'stop')" @click="service(panel.name, 'stop')">Stop</v-btn>
          <v-btn :disabled="disabled(panel.name, 'restart')" @click="service(panel.name, 'restart')">Restart</v-btn>
        </div>
        <p class="v4h-muted v4h-note">{{ panel.name === 'vpn' ? 'Accepts vpn4hound-cli connections. The server TUN stays in an isolated network; host routes and DNS stay unchanged. Only panel-owned services can be stopped here.' : 'Needs the listener running. Inspects selected client traffic in the isolated network; clients must trust the public CA. Restart after changing the scope.' }}</p>
      </section>

      <section v-else-if="panel.t === 'info'" class="v4h-panel">
        <div class="v4h-panel-head"><h3>{{ panel.title }}</h3></div>
        <dl class="v4h-kv"><template v-for="[key, value] in panel.rows(ctx)" :key="key"><dt>{{ key }}</dt><dd>{{ value }}</dd></template></dl>
      </section>

      <section v-else-if="panel.t === 'peerstatus'" class="v4h-panel">
        <div class="v4h-panel-head"><h3>Connected peers</h3></div>
        <p v-if="!live.state?.services?.vpn?.peers?.length" class="v4h-muted">No peer connection status yet. Start the listener and connect a client.</p>
        <dl class="v4h-kv"><template v-for="peer in live.state?.services?.vpn?.peers" :key="peer.name"><dt>{{ peer.online ? '● ' : '○ ' }}{{ peer.name }}</dt><dd>{{ peer.ip }} · {{ peer.endpoint || '—' }}</dd></template></dl>
      </section>

      <CaPanel v-else-if="panel.t === 'ca'" />
      <OpenAllPanel v-else-if="panel.t === 'preset'" />
      <KeylogPanel v-else-if="panel.t === 'keylog'" />
      <DocPanel v-else-if="panel.t === 'doc'" :kind="panel.kind" />
      <SecurityPanel v-else-if="panel.t === 'security'" />
      <DnsPanel v-else-if="panel.t === 'dnsops'" />
      <AnalystPanel v-else-if="panel.t === 'analyst'" />
      <PrivatePanel v-else-if="panel.t === 'privatepanel'" />
      <SnifferPanel v-else-if="panel.t === 'sniffer'" />
      <InterfaceChoice v-else-if="panel.t === 'interfaces'" :service="panel.service" />
      <OpsPanel v-else-if="panel.t === 'ops'" :kind="panel.kind" />

      <form v-else-if="panel.t === 'init' && live.state && !live.state.initialized" class="v4h-panel" @submit.prevent="initialize">
        <div class="v4h-panel-head"><h3>Initialize server</h3></div>
        <div class="v4h-fields"><v-text-field v-model="init.listen" label="UDP listen" /><v-text-field v-model="init.subnet" label="VPN subnet" /><v-text-field v-model="init.subnet6" label="IPv6 subnet (optional)" placeholder="fd00:77::/64" hint="Gives peers dual-stack addresses" persistent-hint /></div>
        <div class="v4h-actions"><v-btn color="primary" type="submit">Initialize</v-btn></div>
        <p class="v4h-muted v4h-note">Creates keys only when no configuration exists.</p>
      </form>

      <section v-else-if="panel.t === 'datastore'" class="v4h-panel">
        <div class="v4h-panel-head"><h3>Datastore</h3><v-btn size="x-small" variant="text" @click="loadStore">Refresh</v-btn></div>
        <pre class="v4h-pre">{{ store ? JSON.stringify(store, null, 2) : 'Loading…' }}</pre>
        <div class="v4h-actions"><v-btn href="/api/manage/export" download="http-captures.json">Download proxy JSON</v-btn><v-btn @click="clearMemory">Clear proxy memory</v-btn></div>
        <p class="v4h-muted v4h-note">Proxy captures live in memory. Packet history is read-only here; nothing on disk is deleted.</p>
      </section>

      <form v-else-if="panel.t === 'fetch'" class="v4h-panel" @submit.prevent="fetchSample">
        <div class="v4h-panel-head"><h3>Sample fetch</h3></div>
        <v-text-field v-model="fetchUrl" label="URL to fetch through the proxy" type="url" placeholder="https://example.com" />
        <div class="v4h-actions"><v-btn color="primary" type="submit" :loading="fetching" :disabled="!fetchUrl">Fetch &amp; inspect</v-btn></div>
      </form>

      <div v-else-if="panel.t === 'open'" class="v4h-panel v4h-open"><v-btn block variant="tonal" color="secondary" :prepend-icon="mdiOpenInNew" @click="openTraffic(panel.source)">{{ panel.label }}</v-btn></div>
    </template>
  </div>
</template>
