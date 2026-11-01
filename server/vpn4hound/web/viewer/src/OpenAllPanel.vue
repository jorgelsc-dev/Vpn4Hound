<script setup>
import { computed, ref } from 'vue';
import { act, live, notify, openNode } from './store.js';

const mitm = computed(() => live.state?.mitm), services = computed(() => live.state?.services);
const opened = computed(() => !!(mitm.value?.all_domains && mitm.value?.all_tcp && mitm.value?.retain_bodies));
const busy = ref(false);
// The client runs on this same PC when a peer connects to the server's own LAN address or loopback.
const samePc = computed(() => {
  const own = live.state?.endpointHint?.suggestedHost;
  return (live.state?.peers || []).some(peer => { const host = String(peer.endpoint).replace(/:\d+$/, ''); return host === own || host === '127.0.0.1' || host === 'localhost'; });
});
// One click: widen the scope, then (re)start MITM when the listener's network exists.
async function openEverything() {
  busy.value = true;
  if (await act('/api/manage/mitm', {all_domains: true, all_tcp: true, retain_bodies: true})) {
    if (services.value?.vpn?.networkNamespace)
      await act(`/api/manage/services/mitm/${services.value.mitm.running ? 'restart' : 'start'}`);
    else { notify('TLS scope saved. The listener is not ready; start/check node 03, then start MITM. No TLS traffic is being opened yet.', 'warning'); openNode('03'); }
  }
  busy.value = false;
}
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Inspect compatible traffic</h3><v-chip size="x-small" variant="tonal" :color="opened ? 'info' : 'warning'">{{ opened ? 'scope configured' : 'scope limited' }}</v-chip></div>
    <p class="v4h-muted">Requests inspection of compatible TLS on selected TCP ports and keeps bounded bodies. Scope is not proof of decryption: clients must trust the public CA, and the never-decrypt list still applies. QUIC (see Gateway node), pinning and app-level encryption can remain closed.</p>
    <v-alert v-if="samePc" type="warning" variant="tonal" density="compact" class="mb-3">The client runs on <strong>this same PC</strong>: its browser, Claude Code and this panel's proxy are decrypted too, and fail until they trust the public CA. Trust it first (CA card below), or keep their domains in the never-decrypt list.</v-alert>
    <div class="v4h-statusline">
      <v-chip size="small" variant="tonal" :color="mitm?.all_domains ? 'success' : undefined">all domains</v-chip>
      <v-chip size="small" variant="tonal" :color="mitm?.all_tcp ? 'success' : undefined">all TCP ports</v-chip>
      <v-chip size="small" variant="tonal" :color="mitm?.retain_bodies ? 'success' : undefined">bodies kept</v-chip>
      <v-chip size="small" variant="tonal" :color="services?.mitm?.running ? 'success' : undefined">MITM {{ services?.mitm?.running ? 'running' : 'stopped' }}</v-chip>
    </div>
    <div class="v4h-actions"><v-btn color="primary" :loading="busy" :disabled="!live.state?.initialized" @click="openEverything">{{ services?.mitm?.running ? 'Apply and restart MITM' : 'Apply and start MITM' }}</v-btn></div>
    <p class="v4h-muted v4h-note">Bodies may contain passwords and tokens. Only use this with clients you operate. Starting MITM needs the listener running; otherwise only the scope is saved.</p>
  </section>
</template>
