<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { api, notify } from './store.js';

// Cache and block lists of the DNS of the server; dns.json itself is edited in the Server DNS card.
const dns = ref(null), lists = ref(null), busy = ref(false);
const when = ts => ts ? new Date(ts * 1000).toLocaleString() : 'never';
const active = computed(() => dns.value?.active || null);
const hitRate = computed(() => {
  const queries = active.value?.queries || 0;
  return queries ? `${Math.round(100 * (active.value.cacheHits || 0) / queries)} %` : '—';
});
const loaded = id => active.value?.blocklists?.domains?.[id];
const hits = id => active.value?.blocklists?.hits?.[id] || 0;
const error = id => active.value?.blocklists?.errors?.[id];

async function load() {
  try { [dns.value, lists.value] = await Promise.all([api('/api/manage/dns'), api('/api/manage/dns/blocklists')]); }
  catch (exc) { notify(exc.message, 'error'); }
}
async function post(path, body) {
  busy.value = true;
  try { notify((await api(path, body)).message || 'Sent.', 'success'); setTimeout(load, 3500); }
  catch (exc) { notify(exc.message, 'error'); }
  finally { busy.value = false; }
}
const flush = () => post('/api/manage/dns/flush', {});
const update = id => post('/api/manage/dns/blocklists/update', id ? {id} : {});
let timer;
onMounted(() => { load(); timer = setInterval(() => { if (!document.hidden) load(); }, 5000); });
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>DNS cache and block lists</h3><v-btn size="x-small" variant="text" @click="load">Refresh</v-btn></div>
    <v-alert v-if="!active?.enabled" type="info" variant="tonal" density="compact">The DNS of the server is off or not running. Turn it on in dns.json ("enabled": true).</v-alert>
    <template v-else>
      <dl class="v4h-kv">
        <dt>Queries</dt><dd>{{ active.queries }} · cache hits {{ active.cacheHits }} ({{ hitRate }}) · blocked {{ (active.blocklisted || 0) + (active.denied || 0) }}</dd>
        <dt>Cache</dt><dd>{{ active.cached }} / {{ active.cache?.size }} answers · TTL {{ active.cache?.minTtl }}–{{ active.cache?.maxTtl }} s · negative {{ active.cache?.negativeTtl }} s</dd>
        <dt>Only this resolver</dt><dd>{{ active.enforced ? 'yes: DNS and DNS over TLS to other servers are dropped' : 'no (enforce: false)' }}</dd>
        <dt>Upstreams</dt><dd class="v4h-mono">{{ Object.entries(active.upstreams || {}).map(([name, s]) => `${name} ${s.ok}✓ ${s.failed}✗`).join(' · ') }}</dd>
      </dl>
      <div class="v4h-actions"><v-btn :loading="busy" @click="flush">Flush cache</v-btn></div>
    </template>

    <div class="v4h-panel-head"><h3>Block lists</h3></div>
    <p v-if="!lists?.lists?.length" class="v4h-muted">No lists yet. Add them to "blocklists" in dns.json (Insert example shows the format), then download them here.</p>
    <dl class="v4h-kv"><template v-for="list in lists?.lists || []" :key="list.id">
      <dt>{{ list.id }} <span class="v4h-muted">{{ list.category }}</span></dt>
      <dd>
        <span v-if="!list.enabled" class="v4h-muted">disabled · </span>
        {{ loaded(list.id) ?? 0 }} domains loaded · {{ hits(list.id) }} blocked · stored {{ list.domains ?? 0 }}, {{ when(list.updated) }}
        <span v-if="list.alert"> · alert {{ list.alert }}</span>
        <span v-if="error(list.id)" class="v4h-muted"> · {{ error(list.id) }}</span>
        <v-btn v-if="list.url" size="x-small" :loading="busy || lists?.job?.running" @click="update(list.id)">Download</v-btn>
        <div class="v4h-muted v4h-mono">{{ list.url || list.file }}</div>
      </dd>
    </template></dl>
    <div class="v4h-actions"><v-btn color="primary" :disabled="!lists?.lists?.some(list => list.url)" :loading="busy || lists?.job?.running" @click="update()">Download all</v-btn></div>
    <v-alert v-if="lists?.job?.error" type="error" variant="tonal" density="compact">{{ lists.job.error }}</v-alert>
    <pre v-else-if="lists?.job?.report" class="v4h-pre">{{ lists.job.report.lists.map(item => `${item.id}: ${item.ok ? item.domains + ' domains' : item.error}`).join('\n') }}</pre>
    <p class="v4h-muted v4h-note">Lists are downloaded over HTTPS by this panel and loaded by the server in the background. A listed domain blocks its subdomains;
      an "allow" rule in dns.json is an exception. Devices that use another resolver skip the lists unless "enforce" is true (DNS over HTTPS cannot be stopped by port).</p>
  </section>
</template>
