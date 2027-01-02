<script setup>
import { computed, onMounted, onUnmounted } from 'vue';
import { mdiChartAreaspline, mdiDnsOutline, mdiGraphOutline, mdiLockOutline, mdiLogout, mdiShapeOutline, mdiShieldLockOutline, mdiTable, mdiWeb } from '@mdi/js';
import { api, live, notify, running, startPolling, stopPolling, toast, view } from './store.js';
import MapView from './MapView.vue';
import TrafficView from './TrafficView.vue';
import LiveView from './LiveView.vue';
import DnsView from './DnsView.vue';
import HttpView from './HttpView.vue';
import TlsView from './TlsView.vue';
import ProtocolsView from './ProtocolsView.vue';
import RulesView from './RulesView.vue';
import TrafficHealth from './TrafficHealth.vue';
import UpdateControl from './UpdateControl.vue';

const PROTOCOLS = {live: LiveView, dns: DnsView, http: HttpView, tls: TlsView, protocols: ProtocolsView, rules: RulesView};
const logo = '/icon.svg'; // served by the server, not bundled
const vpn = computed(() => live.state?.services?.vpn), mitm = computed(() => running('mitm'));
const online = computed(() => (vpn.value?.peers || []).filter(peer => peer.online).length);
const listener = computed(() => !live.state ? ['Connecting…', 'idle'] : !live.state.initialized ? ['Not initialized', 'warn'] : vpn.value.running || vpn.value.external ? ['Listener running', 'on'] : ['Listener stopped', 'off']);
// Ends this browser's session; a used one-time code does not open it again.
async function signOut() {
  try { await api('/api/auth/logout', {}); stopPolling(); location.replace('/'); } catch (error) { notify(error.message, 'error'); }
}
onMounted(startPolling);
onUnmounted(stopPolling);
</script>

<template>
  <v-app class="v4h-app">
    <v-app-bar flat class="v4h-bar" height="56">
      <a class="v4h-brand" href="/" title="Vpn4Hound Server"><img class="v4h-logo" :src="logo" alt="" width="32" height="32"><span class="v4h-brand-text">V4H<span>SERVER</span></span></a>
      <v-tabs v-model="view" color="primary" class="v4h-tabs" show-arrows aria-label="Views">
        <v-tab value="map" :prepend-icon="mdiGraphOutline">Map</v-tab>
        <v-tab value="traffic" :prepend-icon="mdiTable">Traffic</v-tab>
        <v-tab value="live" :prepend-icon="mdiChartAreaspline">Live</v-tab>
        <v-tab value="dns" :prepend-icon="mdiDnsOutline">DNS</v-tab>
        <v-tab value="http" :prepend-icon="mdiWeb">HTTP</v-tab>
        <v-tab value="tls" :prepend-icon="mdiLockOutline">TLS</v-tab>
        <v-tab value="protocols" :prepend-icon="mdiShapeOutline">Protocols</v-tab>
        <v-tab value="rules" :prepend-icon="mdiShieldLockOutline">Rules</v-tab>
      </v-tabs>
      <v-spacer />
      <div class="v4h-pills">
        <UpdateControl />
        <span class="v4h-pill"><i class="v4h-dot" :class="listener[1]"></i>{{ listener[0] }}</span>
        <span class="v4h-pill"><i class="v4h-dot" :class="mitm ? 'on' : 'off'"></i>MITM {{ mitm ? 'on' : 'off' }}</span>
        <span class="v4h-pill"><i class="v4h-dot" :class="online ? 'on' : 'idle'"></i>{{ online }} peer{{ online === 1 ? '' : 's' }} online</span>
        <span class="v4h-pill v4h-pill-wide" :title="live.state?.web?.limits">{{ live.state?.web?.transport || '—' }}</span>
        <v-btn size="small" variant="text" :prepend-icon="mdiLogout" title="End this session" @click="signOut">Sign out</v-btn>
      </div>
    </v-app-bar>
    <v-main class="v4h-main">
      <TrafficHealth />
      <MapView v-show="view === 'map'" />
      <TrafficView v-if="view === 'traffic'" />
      <component :is="PROTOCOLS[view]" v-else-if="PROTOCOLS[view]" :key="view" />
    </v-main>
    <v-snackbar v-model="toast.show" :color="toast.color" timeout="6000" location="bottom start" multi-line>{{ toast.text }}<template #actions><v-btn variant="text" @click="toast.show = false">Close</v-btn></template></v-snackbar>
  </v-app>
</template>
