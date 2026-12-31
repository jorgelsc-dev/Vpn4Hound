<script setup>
import { computed, reactive } from 'vue';
import { api, notify } from './store.js';
import { bytes } from './model.js';

// The GGUF files of the analyst on the server: download one over HTTPS, upload one from this computer in pieces,
// choose or delete them. A file only takes its name when it is complete and starts as a GGUF.
const props = defineProps({files: {type: Object, default: null}});
const emit = defineEmits(['changed', 'use']);
const PIECE = 4 * 1024 * 1024;
const SUGGESTED = [
  {title: 'Qwen2.5 1.5B Instruct · Q8_0 · ≈1.9 GB', value: 'https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q8_0.gguf'},
  {title: 'Qwen2.5 3B Instruct · Q4_K_M · ≈2.1 GB', value: 'https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf'},
  {title: 'Llama 3.2 3B Instruct · Q4_K_M · ≈2.0 GB', value: 'https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct-Q4_K_M.gguf'},
];
const fetchForm = reactive({url: '', name: '', sha256: '', use: true, busy: false});
const upload = reactive({file: null, sent: 0, running: false, cancel: false, use: true});
const job = computed(() => props.files?.download || null);
const downloading = computed(() => job.value?.state === 'running');
const percent = (done, total) => total ? Math.min(100, Math.round(done * 100 / total)) : 0;
const safeName = name => name.replace(/[^A-Za-z0-9._-]/g, '_');

async function post(path, body, question) {
  if (question && !window.confirm(question)) return null;
  try { const answer = await api(path, body); notify(answer.message || 'Done.', 'success'); emit('changed'); return answer; }
  catch (error) { notify(error.message, 'error'); return null; }
}
async function download() {
  fetchForm.busy = true;
  await post('/api/manage/analyst/download', {url: fetchForm.url.trim(), name: fetchForm.name.trim(), sha256: fetchForm.sha256.trim(), use: fetchForm.use});
  fetchForm.busy = false;
}
const cancelDownload = () => post('/api/manage/analyst/download/cancel', {});
const remove = name => post('/api/manage/analyst/models/delete', {name, confirm: 'delete'}, `Delete ${name} from the server?`);
const pick = event => { upload.file = event.target.files?.[0] || null; upload.sent = 0; };

async function send() {
  const file = upload.file;
  if (!file) return;
  const name = safeName(file.name);
  Object.assign(upload, {running: true, cancel: false, sent: 0});
  try {
    let offset = 0;
    while (offset < file.size) {
      if (upload.cancel) throw new Error('Upload cancelled; send it again to start over.');
      const response = await fetch(`/api/manage/analyst/upload?name=${encodeURIComponent(name)}&offset=${offset}&size=${file.size}`,
        {method: 'POST', headers: {'Content-Type': 'application/octet-stream'}, body: file.slice(offset, offset + PIECE)});
      const answer = await response.json().catch(() => ({}));
      if (!response.ok) throw new Error(answer.error || `HTTP ${response.status}`);
      offset = answer.received;
      upload.sent = offset;
    }
    const done = await api('/api/manage/analyst/upload/finish', {name, size: file.size, use: upload.use});
    notify(done.message || 'Uploaded.', 'success');
    upload.file = null;
  } catch (error) { notify(error.message, 'error'); }
  finally { upload.running = false; emit('changed'); }
}
</script>

<template>
  <div>
    <div class="v4h-panel-head"><h3>Models on the server</h3>
      <span v-if="files" class="v4h-muted v4h-mono">{{ files.dir }} · {{ files.freeMb ?? '?' }} MiB free</span></div>
    <p v-if="!files?.models?.length" class="v4h-muted">No model yet: download one or upload a .gguf file.</p>
    <dl class="v4h-kv"><template v-for="item in files?.models || []" :key="item.name">
      <dt class="v4h-mono">{{ item.name }}</dt>
      <dd>{{ bytes(item.bytes) }}
        <v-chip v-if="item.inUse" size="x-small" color="primary">in use</v-chip>
        <v-btn v-else size="x-small" color="primary" variant="tonal" @click="emit('use', item.path)">Use</v-btn>
        <v-btn v-if="!item.inUse" size="x-small" variant="text" @click="remove(item.name)">Delete</v-btn></dd>
    </template>
    <template v-for="item in files?.partial || []" :key="item.name + '.part'">
      <dt class="v4h-mono v4h-muted">{{ item.name }} (incomplete)</dt>
      <dd>{{ bytes(item.bytes) }} <v-btn size="x-small" variant="text" :disabled="upload.running || downloading" @click="remove(item.name)">Delete</v-btn></dd>
    </template></dl>

    <div class="v4h-panel-head"><h3>Download (HTTPS)</h3></div>
    <v-select v-model="fetchForm.url" :items="SUGGESTED" label="Suggested models" density="compact" hide-details class="mb-2" />
    <v-text-field v-model="fetchForm.url" label="Address of a .gguf file" placeholder="https://huggingface.co/…/resolve/main/model.gguf" density="compact" class="v4h-mono" />
    <div class="v4h-actions">
      <v-text-field v-model="fetchForm.name" label="File name (optional)" density="compact" style="max-width: 260px" />
      <v-text-field v-model="fetchForm.sha256" label="SHA-256 (optional, checked at the end)" density="compact" class="v4h-mono" />
    </div>
    <div class="v4h-actions">
      <v-switch v-model="fetchForm.use" label="Use when done" density="compact" hide-details color="primary" />
      <v-btn color="primary" :loading="fetchForm.busy" :disabled="downloading || !fetchForm.url.trim()" @click="download">Download</v-btn>
    </div>
    <template v-if="job">
      <div class="v4h-actions">
        <span class="v4h-mono">{{ job.name }} · {{ job.state }} · {{ bytes(job.bytes) }}{{ job.total ? ` of ${bytes(job.total)}` : '' }}</span>
        <v-btn v-if="downloading" size="x-small" variant="text" @click="cancelDownload">Cancel</v-btn>
      </div>
      <v-progress-linear v-if="downloading" :model-value="percent(job.bytes, job.total)" :indeterminate="!job.total" color="primary" class="mb-2" />
      <v-alert v-if="job.error" type="error" variant="tonal" density="compact">{{ job.error }}</v-alert>
    </template>

    <div class="v4h-panel-head"><h3>Upload from this computer</h3></div>
    <div class="v4h-actions">
      <input type="file" accept=".gguf" :disabled="upload.running" @change="pick">
      <v-switch v-model="upload.use" label="Use when done" density="compact" hide-details color="primary" />
      <v-btn color="primary" :loading="upload.running" :disabled="!upload.file" @click="send">Upload</v-btn>
      <v-btn v-if="upload.running" size="x-small" variant="text" @click="upload.cancel = true">Cancel</v-btn>
    </div>
    <template v-if="upload.file">
      <span class="v4h-muted">{{ safeName(upload.file.name) }} · {{ bytes(upload.sent) }} of {{ bytes(upload.file.size) }}</span>
      <v-progress-linear :model-value="percent(upload.sent, upload.file.size)" color="primary" class="mb-2" />
    </template>
  </div>
</template>
