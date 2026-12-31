<script setup>
import { computed, onMounted, ref } from 'vue';
import { api, notify } from './store.js';

// Edits a whole JSON document (policy.json / dns.json / security.json): apply now, or stage it for the 30 s watchdog.
const props = defineProps({kind: String});
const SPECS = {
  policy: {path: '/api/manage/policy', file: 'policy.json', title: 'Security policy',
    note: 'Per-device rules enforced on peer egress within 3 s. New rules apply to new flows; terminate: true also cuts existing ones. Invalid documents never replace the active policy.',
    example: {default: 'allow', groups: {kids: ['phone']}, rules: [
      {id: 'no-smb', priority: 100, action: 'drop', peers: ['@kids'], proto: ['tcp'], ports: [[445, 445]], reason: 'block SMB'},
      {id: 'lan-ok', priority: 90, action: 'allow', peers: ['phone'], dst: ['192.168.0.0/16']}]}},
  dns: {path: '/api/manage/dns', file: 'dns.json', title: 'Server DNS',
    note: 'Answers UDP 53 on the server VPN address. Peers get <peer>.<suffix> records automatically; the private zone never goes upstream. Set Default client DNS to the server IP so new peers use it.',
    example: {enabled: true, suffix: 'vpn4hound.internal', upstreams: ['1.1.1.1', '9.9.9.9'], timeout: 2, block_rebinding: true, enforce: true,
      cache: {size: 4096, min_ttl: 0, max_ttl: 3600, negative_ttl: 30},
      records: [{name: 'nas.vpn4hound.internal', type: 'A', value: '10.77.0.50', ttl: 300}],
      rules: [{suffix: 'ads.example', action: 'deny', priority: 100}, {suffix: 'corp.example', action: 'upstream', upstream: '10.0.0.53'},
        {suffix: 'needed.example', action: 'allow', priority: 200}],
      blocklists: [{id: 'malware', url: 'https://urlhaus.abuse.ch/downloads/hostfile/', category: 'malware'},
        {id: 'ads', url: 'https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts', category: 'ads', alert: false},
        {id: 'own', file: '/etc/vpn4hound/own-blocklist.txt', category: 'custom', devices: ['phone']}]}},
  security: {path: '/api/manage/security', file: 'security.json', title: 'Rate limits, detection and responses',
    note: 'Applied by the server inside the tunnel within 3 s: per-device rate limits, anomaly detectors (port scans, floods, upload volume, DNS tunnels, beaconing, failed handshakes…) and the automatic response. The response is off until "enabled": true; SSH and DNS of this server are always reachable. ACL rules stay in the Security policy (policy.json).',
    example: null},
};
const spec = computed(() => SPECS[props.kind]);
const text = ref(''), active = ref(null), reason = ref(''), result = ref(null), busy = ref(false), error = ref(''), served = ref(null);

function parsed() {
  try { error.value = ''; return JSON.parse(text.value || '{}'); }
  catch (exc) { error.value = 'Invalid JSON: ' + exc.message; return null; }
}
async function load() {
  try {
    const data = await api(spec.value.path);
    text.value = JSON.stringify(data.document || {}, null, 2);
    active.value = data.active ?? null;
    if (data.example) served.value = data.example;
  } catch (exc) { notify(exc.message, 'error'); }
}
async function run(kind) {
  const document = parsed();
  if (!document) return;
  busy.value = true;
  try {
    if (kind === 'apply') { result.value = await api(spec.value.path, {document}); notify(result.value.message || 'Saved.', 'success'); }
    else if (kind === 'simulate') { result.value = await api('/api/manage/policy/simulate', {document}); }
    else { result.value = await api('/api/manage/changes', {file: spec.value.file, document, reason: reason.value}); notify(`Staged ${result.value.id}. Activate it in Staged changes.`, 'success'); }
  } catch (exc) { notify(exc.message, 'error'); }
  busy.value = false;
  if (kind === 'apply') load();
}
const example = () => { text.value = JSON.stringify(spec.value.example || served.value || {}, null, 2); };
onMounted(load);
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>{{ spec.title }}</h3><v-btn size="x-small" variant="text" @click="load">Reload</v-btn></div>
    <p class="v4h-muted">{{ spec.note }}</p>
    <v-textarea v-model="text" :label="spec.file" rows="10" auto-grow class="v4h-mono" spellcheck="false" :error-messages="error" @blur="parsed" />
    <v-text-field v-model="reason" label="Reason (recorded with staged changes)" density="compact" />
    <div class="v4h-actions">
      <v-btn color="primary" :loading="busy" @click="run('stage')">Stage + watchdog</v-btn>
      <v-btn :loading="busy" @click="run('apply')">Apply now</v-btn>
      <v-btn v-if="kind === 'policy'" :loading="busy" @click="run('simulate')">Simulate</v-btn>
      <v-btn variant="text" @click="example">Insert example</v-btn>
    </div>
    <p class="v4h-muted v4h-note">Stage + watchdog: validated, then activated manually with a 30 s health window that rolls back automatically. Apply now: snapshot only.</p>
    <template v-if="result"><div class="v4h-panel-head"><h3>Result</h3></div><pre class="v4h-pre">{{ JSON.stringify(result, null, 2) }}</pre></template>
    <template v-if="active"><div class="v4h-panel-head"><h3>Running server</h3></div><pre class="v4h-pre">{{ JSON.stringify(active, null, 2) }}</pre></template>
  </section>
</template>
