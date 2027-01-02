<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { act, api, live, notify } from './store.js';

// The panel inside the tunnel (https://vpn.internal), its private CA, and what the DNS of the server answers for it.
const dns = ref(null);
const tunnel = computed(() => live.state?.tunnelPanel || null);
const active = computed(() => dns.value?.active || null);
const catalog = computed(() => active.value?.catalog || null);
const groups = list => (list || []).join(', ') || '—';
const signed = computed(() => (tunnel.value?.peers || []).map(peer => `${peer.name} (${peer.role})`).join(', '));

async function load() {
  try { dns.value = await api('/api/manage/dns'); } catch (exc) { notify(exc.message, 'error'); }
}
let timer;
onMounted(() => { load(); timer = setInterval(() => { if (!document.hidden) load(); }, 10000); });
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Panel in the tunnel</h3>
      <v-chip size="x-small" variant="tonal" :color="tunnel?.listening ? 'success' : undefined">{{ tunnel?.listening ? 'Listening' : 'Off' }}</v-chip></div>
    <v-alert v-if="tunnel && !tunnel.listening" type="info" variant="tonal" density="compact">
      {{ tunnel.reason || 'Starts with the listener when tunnel_panel is on in the panel settings.' }}</v-alert>
    <dl v-if="tunnel?.listening" class="v4h-kv">
      <dt>Address</dt><dd class="v4h-mono">{{ tunnel.url }} · {{ groups(tunnel.addresses) }}</dd>
      <dt>Protocols</dt><dd>{{ groups(tunnel.protocols) }} · port {{ tunnel.port }}; TCP 80 leads there</dd>
      <dt>Key exchange</dt><dd class="v4h-mono">{{ groups(tunnel.keyExchange) }}</dd>
      <dt>Certificate</dt><dd>until {{ tunnel.certificateNotAfter || '—' }} (renewed by itself)</dd>
      <dt>Signed in by address</dt><dd>{{ signed || 'nobody: give a peer a panel role in Peers' }}</dd>
    </dl>
    <dl v-if="tunnel?.ca" class="v4h-kv">
      <dt>Private CA</dt>
      <dd v-if="tunnel.ca.exists"><span class="v4h-mono">{{ tunnel.ca.subject }}</span> · until {{ tunnel.ca.notAfter }}
        <div class="v4h-muted v4h-mono">SHA-256 {{ tunnel.ca.fingerprintSha256 }}</div></dd>
      <dd v-else class="v4h-muted">Created the first time the panel listens in the tunnel.</dd>
    </dl>
    <v-switch v-if="tunnel?.listening" :model-value="!tunnel.http2" label="HTTP/3 only: browsers that do not use it with a private CA (Chrome) cannot open the panel" color="primary" density="compact" inset hide-details
      @update:model-value="value => act('/api/manage/web', {tunnel_http3_only: value})" />
    <div class="v4h-actions"><v-btn v-if="tunnel?.ca?.exists" size="small" href="/panel-ca.pem" download="vpn4hound-panel-ca.pem">Download panel CA</v-btn></div>

    <div class="v4h-panel-head"><h3>Private DNS</h3></div>
    <p v-if="!active?.enabled" class="v4h-muted">The DNS of the server is off or the server is stopped: devices will not find {{ tunnel?.name || 'vpn.internal' }}. It is on unless dns.json has "enabled": false.</p>
    <dl v-else class="v4h-kv">
      <dt>Panel record</dt><dd class="v4h-mono">{{ active.panel || 'off ("panel": "")' }} → {{ groups(tunnel?.addresses) }} (A, AAAA, HTTPS h3)</dd>
      <dt>Local zones</dt><dd class="v4h-mono">{{ groups(active.zones) }}</dd>
      <dt>Records</dt><dd>{{ active.records }} · {{ active.rules }} block and allow rules</dd>
    </dl>

    <div class="v4h-panel-head"><h3>Private network catalog</h3>
      <v-chip size="x-small" variant="tonal">{{ catalog?.enabled ? `${catalog.services.length} services` : 'off' }}</v-chip></div>
    <p v-if="!catalog?.enabled" class="v4h-muted">Set "catalog": true in dns.json to publish what mDNS finds on the network of the server (printers, storage, TVs) as DNS-SD under {{ catalog?.domain || 'home.arpa' }}.</p>
    <p v-else-if="!catalog.services.length" class="v4h-muted">Nothing found yet; the network is browsed every 2 minutes.</p>
    <dl v-else class="v4h-kv"><template v-for="service in catalog.services" :key="service.instance + service.type">
      <dt>{{ service.instance }}</dt><dd class="v4h-mono">{{ service.type }} · {{ service.host }}:{{ service.port }} · {{ groups(service.addresses) }}</dd>
    </template></dl>
    <p class="v4h-muted v4h-note">Devices connected with the CLI resolve {{ tunnel?.name || 'vpn.internal' }} through the server and trust its CA after
      <span class="v4h-mono">vpn4hound-cli ca</span>. Only addresses of the VPN reach the panel there; peers without a role still sign in with a code.</p>
  </section>
</template>
