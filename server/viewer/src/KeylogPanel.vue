<script setup>
import { onMounted, ref } from 'vue';
import { api, notify, refresh } from './store.js';
import { keylogPieces } from './model.js';

const status = ref(null), busy = ref(false);
const COMMANDS = `# Export the session secrets of the app you want to read
SSLKEYLOGFILE=$HOME/v4h-keys.log firefox
SSLKEYLOGFILE=$HOME/v4h-keys.log curl https://example.com
chromium --ssl-key-log-file=$HOME/v4h-keys.log`;
async function load() { try { status.value = await api('/api/manage/keylog'); } catch (error) { notify(error.message, 'error'); } }
async function upload(event) {
  const file = event.target.files?.[0];
  event.target.value = '';
  if (!file) return;
  if (file.size > 5 * 1024 * 1024) return notify('The key log must be at most 5 MiB.', 'error');
  busy.value = true;
  try {
    const pieces = keylogPieces(await file.text());
    if (!pieces.length) throw new Error('No key log lines found.');
    // The server adds each piece to what it has.
    for (const text of pieces) status.value = await api('/api/manage/keylog', {text});
    notify(status.value.message, 'success');
    refresh('state');
  }
  catch (error) { notify(error.message, 'error'); }
  busy.value = false;
}
async function clear() { try { await api('/api/manage/keylog', {clear: true}); notify('Key log removed from the server.', 'success'); load(); } catch (error) { notify(error.message, 'error'); } }
onMounted(load);
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>TLS key log</h3><v-chip size="x-small" variant="tonal" :color="status?.secrets ? 'success' : undefined">{{ status ? `${status.secrets} secrets · ${status.connections} connections` : '…' }}</v-chip></div>
    <p class="v4h-muted">Opens encrypted connections that stay outside the MITM scope, even when the app pins its certificate: the app itself exports its session keys. TLS 1.2 / 1.3 over TCP only; QUIC is not covered.</p>
    <ol class="v4h-steps"><li>Leave the app's domain out of the MITM scope and keep <strong>Retain bounded bodies</strong> on with the largest limit (Retention card).</li><li>Run the app with the command below and use it.</li><li>Upload the key log here, then open the TCP / TLS row and press <strong>Decrypt with key log</strong>.</li></ol>
    <pre class="v4h-pre">{{ COMMANDS }}</pre>
    <div class="v4h-actions">
      <v-btn color="primary" :loading="busy" tag="label">Upload key log<input type="file" accept=".log,.txt,text/plain" hidden @change="upload"></v-btn>
      <v-btn :disabled="!status?.secrets" @click="clear">Remove from server</v-btn>
    </div>
    <p class="v4h-muted v4h-note">Secrets are stored 0600 on this server and are never sent back to the browser. Only connections whose bytes were retained can be opened.</p>
  </section>
</template>
