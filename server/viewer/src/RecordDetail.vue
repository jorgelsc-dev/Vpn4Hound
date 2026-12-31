<script setup>
import { computed, ref, watch } from 'vue';
import { mdiChevronLeft, mdiChevronRight, mdiClose, mdiContentCopy, mdiDownload, mdiArrowExpandHorizontal } from '@mdi/js';
import { bytes, hexdump, normalize } from './model.js';
import { api, notify } from './store.js';

const props = defineProps({record: Object, busy: Boolean, src: String, position: String, canPrev: Boolean, canNext: Boolean, wide: Boolean});
const emit = defineEmits(['close', 'step', 'wide', 'download']);
const packet = computed(() => props.src === 'packets');
const side = ref('request'), format = ref('text'), opened = ref(null), opening = ref(false);
const canKeylog = computed(() => props.src === 'flows' && /passthrough/i.test(props.record?.mode || ''));
async function openWithKeylog() {
  opening.value = true;
  try { opened.value = await api('/api/keylog/flow/' + props.record.id); } catch (error) { notify(error.message, 'error'); }
  opening.value = false;
}
const lines = rows => (rows || []).map(([key, value]) => `${key}: ${value}`).join('\n');
const body = computed(() => props.record?.[side.value + 'Body'] || {});
const text = computed(() => (packet.value ? props.record?.payload_text : body.value.text) || '');
const hex = computed(() => (packet.value ? props.record?.payload_hex : body.value.hex) || '');
const headers = computed(() => props.record?.[side.value + 'Headers'] || []);
const row = computed(() => props.record ? normalize(props.record, props.src) : null);
const pretty = computed(() => { try { return JSON.stringify(JSON.parse(text.value), null, 2); } catch { return null; } });
const shown = computed(() => format.value === 'hex' ? hexdump(hex.value) : format.value === 'json' ? pretty.value ?? 'Not valid JSON.\n\n' + text.value : text.value);
const metadata = computed(() => {
  if (!props.record) return [];
  const keys = packet.value ? ['id', 'created_at', 'src_ip', 'src_port', 'dst_ip', 'dst_port', 'proto', 'length', 'interface', 'direction', 'ttl', 'tcp_flags', 'icmp_type', 'domain', 'domain_source', 'tls_version', 'tls_ja4', 'tls_alpn', 'dns_answer', 'http_host']
    : ['id', 'url', 'sni', 'method', 'status', 'mode', 'client', 'durationMs', 'upBytes', 'downBytes', 'alpn', 'error', 'errorStage', 'errorNumber'];
  return keys.filter(key => props.record[key] !== undefined && props.record[key] !== '' && props.record[key] !== null).map(key => [key, props.record[key]]);
});
// Why a packet still shows no content, and the exact next step to open it.
const hint = computed(() => {
  if (!packet.value) return 'No body retained. Enable body retention on the MITM SQLite node for future records.';
  if (props.record?.proto === 'quic') return 'QUIC / HTTP3 cannot be decrypted by the MITM. Turn on "Block QUIC" in the Gateway node so the app falls back to TCP + TLS, then open it with MITM.';
  if (props.record?.proto === 'tls') return 'Encrypted TLS. Use "Open everything" on the MITM node (client must trust the public CA; only TLS 1.3 is opened), or the client key log for pinned apps. Host, JA4 and ALPN above are still visible.';
  return 'No payload was retained for this packet.';
});
const color = value => /dns|get|success|decrypted/i.test(value || '') ? 'success' : /tls|encrypted/i.test(value || '') ? 'secondary' : /error|fail|4\d\d|5\d\d/i.test(value || '') ? 'error' : 'primary';
// Open on the most readable form of whatever was retained.
watch(() => props.record?.id + props.src, () => {
  side.value = 'request'; opened.value = null;
  format.value = pretty.value ? 'json' : text.value || !hex.value ? 'text' : 'hex';
});
async function copy() { try { await navigator.clipboard.writeText(shown.value); notify('Copied.', 'success'); } catch { notify('Clipboard unavailable here.', 'error'); } }
</script>

<template>
  <section class="v4h-detail" :aria-busy="busy" aria-label="Traffic record detail">
    <div class="v4h-detail-top">
      <span class="v4h-eyebrow">RECORD {{ record?.id ?? '…' }}</span>
      <div class="v4h-actions">
        <v-btn icon size="small" variant="text" :disabled="!canPrev" aria-label="Previous record" title="Alt + Left" @click="emit('step', -1)"><v-icon :icon="mdiChevronLeft" /></v-btn>
        <span class="v4h-muted">{{ position }}</span>
        <v-btn icon size="small" variant="text" :disabled="!canNext" aria-label="Next record" title="Alt + Right" @click="emit('step', 1)"><v-icon :icon="mdiChevronRight" /></v-btn>
        <v-btn icon size="small" variant="text" :color="wide ? 'primary' : undefined" aria-label="Toggle wide view" @click="emit('wide')"><v-icon :icon="mdiArrowExpandHorizontal" /></v-btn>
        <v-btn icon size="small" variant="text" aria-label="Close detail" @click="emit('close')"><v-icon :icon="mdiClose" /></v-btn>
      </div>
    </div>
    <v-progress-linear v-if="busy" indeterminate color="primary" />
    <template v-if="record">
      <div class="v4h-statusline"><v-chip size="small" :color="packet ? color(record.proto) : color(row.state)" variant="tonal">{{ packet ? record.proto?.toUpperCase() + ' packet' : row.state }}</v-chip><v-chip v-if="row.status" size="small" :color="row.status >= 400 ? 'error' : 'success'" variant="tonal">HTTP {{ row.status }}</v-chip><span class="v4h-muted">{{ bytes(row.length) }}</span></div>
      <h2 class="v4h-detail-title">{{ packet ? row.source + ' → ' + row.destination : record.url }}</h2>
      <p class="v4h-muted">{{ packet ? record.summary : record.mode }}</p>
      <v-alert v-if="record.error" type="warning" variant="tonal" density="compact">{{ record.errorStage || 'Connection failure' }} · {{ record.error }}{{ record.errorNumber ? ' · code ' + record.errorNumber : '' }}<div v-if="record.note" class="v4h-muted">{{ record.note }}</div></v-alert>
      <v-alert v-else-if="record.closeReason" type="info" variant="tonal" density="compact">Closed ({{ record.closeReason }}) · not a failure</v-alert>
      <section v-if="canKeylog" class="v4h-panel">
        <div class="v4h-panel-head"><h3>Encrypted · open with key log</h3><v-btn color="primary" :loading="opening" @click="openWithKeylog">Decrypt with key log</v-btn></div>
        <v-alert v-if="opened?.error" type="warning" variant="tonal" density="compact">{{ opened.error }}</v-alert>
        <template v-if="opened && !opened.error">
          <div class="v4h-statusline"><v-chip size="small" color="success" variant="tonal">{{ opened.version }}</v-chip><v-chip size="small" variant="outlined">{{ opened.suite }}</v-chip><span class="v4h-muted">{{ bytes(opened.clientBytes) }} sent · {{ bytes(opened.serverBytes) }} received{{ opened.truncated ? ' · retained prefix only' : '' }}</span></div>
          <v-alert v-if="opened.decoderNote" type="info" variant="tonal" density="compact">Decoder stopped: {{ opened.decoderNote }}</v-alert>
          <div v-for="(exchange, index) in opened.exchanges" :key="index" class="v4h-exchange">
            <strong class="v4h-mono">{{ exchange.method }} {{ exchange.url }}</strong><v-chip v-if="exchange.status" size="x-small" :color="exchange.status >= 400 ? 'error' : 'success'" variant="tonal">{{ exchange.status }}</v-chip>
            <pre class="v4h-pre">{{ lines(exchange.requestHeaders) }}</pre>
            <pre class="v4h-pre">{{ lines(exchange.responseHeaders) }}</pre>
            <pre v-if="exchange.responseBody?.text" class="v4h-pre">{{ exchange.responseBody.text }}</pre>
          </div>
          <pre v-if="!opened.exchanges.length && opened.preview" class="v4h-pre">{{ opened.preview }}</pre>
        </template>
      </section>
      <v-expansion-panels variant="accordion" class="mt-3"><v-expansion-panel title="Metadata"><template #text><dl class="v4h-kv"><template v-for="[key, value] in metadata" :key="key"><dt>{{ key }}</dt><dd>{{ value }}</dd></template></dl></template></v-expansion-panel></v-expansion-panels>
      <v-tabs v-if="!packet" v-model="side" density="compact" color="primary" class="mt-3"><v-tab value="request">Request</v-tab><v-tab value="response">Response</v-tab></v-tabs>
      <div v-if="!packet" class="v4h-headers"><h3>Headers</h3><dl v-if="headers.length" class="v4h-kv"><template v-for="([key, value], index) in headers" :key="index"><dt>{{ key }}</dt><dd>{{ value }}</dd></template></dl><p v-else class="v4h-muted">No headers retained.</p></div>
      <div class="v4h-body-bar">
        <h3>{{ packet ? 'Packet payload' : 'Body' }}</h3>
        <v-btn-toggle v-model="format" mandatory density="compact" variant="outlined" divided color="primary"><v-btn value="text" size="small">Text</v-btn><v-btn value="json" size="small" :disabled="!pretty">JSON</v-btn><v-btn value="hex" size="small" :disabled="!hex">Hex</v-btn></v-btn-toggle>
        <v-btn icon size="small" variant="text" :disabled="!shown" aria-label="Copy" @click="copy"><v-icon :icon="mdiContentCopy" /></v-btn>
      </div>
      <p v-if="!packet" class="v4h-muted">{{ bytes(body.capturedBytes) }} retained / {{ bytes(body.bytes) }} transferred{{ body.truncated ? ' · truncated' : '' }}</p>
      <pre v-if="shown" class="v4h-pre v4h-payload">{{ shown }}</pre>
      <v-alert v-else type="info" variant="tonal" density="compact">{{ hint }}</v-alert>
      <div class="v4h-actions mt-3"><v-btn size="small" :prepend-icon="mdiDownload" @click="emit('download')">Record JSON</v-btn></div>
    </template>
  </section>
</template>
