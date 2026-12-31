<script setup>
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue';
import { api, notify } from './store.js';

// Decoders, signatures and the honeypot (sniffer.json). Findings arrive as alerts of the Security card.
const view = ref(null), busy = ref(false);
const form = reactive({decoders: true, signatures: true, honeypot: false, tcp: '', udp: ''});
const active = computed(() => view.value?.active || null);
const honeypot = computed(() => active.value?.honeypotStatus || null);
const ports = text => text.split(/[\s,]+/).filter(Boolean).map(Number);

function fill(settings) {
  if (!settings) return;
  Object.assign(form, {decoders: settings.decoders, signatures: settings.signatures, honeypot: settings.honeypot.enabled,
    tcp: settings.honeypot.tcp.join(', '), udp: settings.honeypot.udp.join(', ')});
}
async function load(refill = false) {
  try {
    view.value = await api('/api/manage/sniffer');
    if (refill) fill(view.value.settings);
  } catch (exc) { notify(exc.message, 'error'); }
}
async function save() {
  busy.value = true;
  const document = {...(view.value?.document || {}), decoders: form.decoders, signatures: form.signatures,
    honeypot: {enabled: form.honeypot, tcp: ports(form.tcp), udp: ports(form.udp)}};
  try { notify((await api('/api/manage/sniffer', {document})).message, 'success'); setTimeout(() => load(true), 3500); }
  catch (exc) { notify(exc.message, 'error'); }
  finally { busy.value = false; }
}
let timer;
onMounted(() => { load(true); timer = setInterval(() => { if (!document.hidden) load(); }, 5000); });
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Sniffer and honeypot</h3><v-btn size="x-small" variant="text" @click="load(true)">Refresh</v-btn></div>
    <v-alert v-if="active?.error" type="error" variant="tonal" density="compact">{{ active.error }}</v-alert>
    <dl class="v4h-kv">
      <dt>Decoders</dt><dd>{{ active ? (active.decoders ? 'on: SSH, SMB, SIP, QUIC, Kerberos, MQTT and 25 more named in the packet list' : 'off') : 'starts with the listener' }}</dd>
      <dt>Signatures</dt><dd>{{ active ? (active.signatures ? `${active.signatureCount} attack strings (${active.extraSignatures} of yours)` : 'off') : '—' }}</dd>
      <dt>Honeypot</dt><dd v-if="honeypot?.running">{{ honeypot.listening.length }} decoys · {{ honeypot.sessions }} probes · {{ honeypot.refused }} refused
        <div class="v4h-muted v4h-mono">{{ honeypot.listening.join(' · ') }}</div>
        <div v-if="honeypot.errors.length" class="v4h-muted">{{ honeypot.errors.join(' · ') }}</div></dd>
      <dd v-else>off</dd>
    </dl>
    <form class="v4h-fields v4h-subform" @submit.prevent="save">
      <v-switch v-model="form.decoders" label="Name application protocols in the copy of the traffic" density="compact" hide-details color="primary" />
      <v-switch v-model="form.signatures" label="Look for attack strings sent by devices" density="compact" hide-details color="primary" />
      <v-switch v-model="form.honeypot" label="Decoys on the address of the server in the tunnel" density="compact" hide-details color="primary" />
      <v-text-field v-model="form.tcp" label="Decoy TCP ports" :disabled="!form.honeypot" hint="Not 53 or 443: the server serves them" persistent-hint />
      <v-text-field v-model="form.udp" label="Decoy UDP ports" :disabled="!form.honeypot" />
      <div class="v4h-actions"><v-btn color="primary" type="submit" :loading="busy">Save</v-btn></div>
    </form>
    <details v-if="view?.signatures?.length" class="v4h-note"><summary>Built-in signatures</summary>
      <dl class="v4h-kv"><template v-for="signature in view.signatures" :key="signature.name">
        <dt>{{ signature.name }}</dt><dd class="v4h-muted">{{ signature.category }} · {{ signature.severity }}</dd>
      </template></dl>
    </details>
    <p class="v4h-muted v4h-note">Each finding is an alert of the device (kinds "signature" and "honeypot") with what it sent, and follows the responses of security.json.
      No device has a reason to open a decoy: whoever does is probing the server. Signatures of your own go in "extra_signatures" of sniffer.json.</p>
  </section>
</template>
