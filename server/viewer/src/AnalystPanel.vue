<script setup>
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue';
import { api, notify, openTraffic } from './store.js';
import ModelFiles from './ModelFiles.vue';

// A local GGUF model (analyst.json) that turns questions into traffic searches, ranks what to look at and explains
// alerts. It only suggests: searches open in Traffic and nothing is applied.
const data = ref(null), busy = ref(false), job = ref(null), alerts = ref([]), hidden = ref(false);
const form = reactive({model: '', fast: true, max_context: 4096, max_tokens: 384, autoload: false});
const ask = reactive({task: 'search', question: '', minutes: 15, alert: ''});
const TASKS = [{value: 'search', title: 'Question → search'}, {value: 'ask', title: 'Question about the last minutes'}];
const SEVERITY = {high: 'error', medium: 'warning', low: 'info', info: undefined};
const status = computed(() => data.value?.status || {});
const result = computed(() => job.value?.result || null);
const waiting = computed(() => job.value && ['queued', 'running'].includes(job.value.state));
const modelState = computed(() => {
  const s = status.value;
  if (!s.configured) return 'no model chosen';
  if (s.loading) return 'loading…';
  if (s.loaded) return `loaded: ${s.loaded}${s.running ? ' · thinking' : ''}${s.queued ? ` · ${s.queued} queued` : ''}`;
  return s.exists ? `not loaded (${s.sizeMb} MiB, opens at the first question)` : 'file not found';
});

async function load() {
  try {
    data.value = await api('/api/manage/analyst');
    Object.assign(form, {fast: true, max_context: 4096, max_tokens: 384, autoload: false, model: ''}, data.value.document || {});
  } catch (error) { notify(error.message, 'error'); }
  try { alerts.value = (await api('/api/manage/alerts?limit=20')).alerts; hidden.value = false; } catch { hidden.value = true; }
}
async function refreshStatus() {
  try { const fresh = await api('/api/manage/analyst'); data.value = {...data.value, status: fresh.status, files: fresh.files}; } catch { /* next tick */ }
}
async function post(path, body) {
  busy.value = true;
  try { const answer = await api(path, body); notify(answer.message || 'Sent.', 'success'); if (answer.status) data.value = {...data.value, status: answer.status}; return answer; }
  catch (error) { notify(error.message, 'error'); return null; }
  finally { busy.value = false; }
}
const useModel = path => { form.model = path; save(); };
const save = () => post('/api/manage/analyst', {document: {model: form.model.trim(), fast: !!form.fast, max_context: Number(form.max_context), max_tokens: Number(form.max_tokens), autoload: !!form.autoload}});
async function question(body) {
  const answer = await post('/api/manage/analyst/ask', body);
  if (answer?.job) { job.value = answer.job; follow(); }
}
const submit = () => question({task: ask.task, question: ask.question, minutes: Number(ask.minutes)});
const triage = () => question({task: 'triage', minutes: Number(ask.minutes)});
const explain = id => question({task: 'explain', alert: id});
const open = search => search?.query !== undefined && openTraffic(search.source || 'packets', search.query);

let following;
function follow() {
  clearTimeout(following);
  following = setTimeout(async () => {
    if (!job.value) return;
    try { job.value = await api(`/api/manage/analyst/jobs/${job.value.id}`); } catch (error) { notify(error.message, 'error'); return; }
    if (waiting.value) follow(); else refreshStatus();
  }, 1500);
}
let timer;
// Every 5 s, or every 1.5 s while a model downloads.
let ticks = 0;
onMounted(() => { load(); timer = setInterval(() => { ticks += 1; const fast = data.value?.files?.download?.state === 'running'; if (!document.hidden && (fast || ticks % 3 === 0)) refreshStatus(); }, 1500); });
onUnmounted(() => { clearInterval(timer); clearTimeout(following); });
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Analyst · local model</h3><v-btn size="x-small" variant="text" @click="load">Refresh</v-btn></div>
    <p class="v4h-muted">A GGUF model on this computer helps to read the traffic: questions become searches, alerts are ranked and explained.
      It runs at low priority in the panel, reads totals, names and alerts (never payloads) and only suggests: nothing is applied.</p>
    <dl class="v4h-kv">
      <dt>Model</dt><dd>{{ modelState }}</dd>
      <dt v-if="status.error">Error</dt><dd v-if="status.error" style="color: rgb(var(--v-theme-error))">{{ status.error }}</dd>
    </dl>
    <v-text-field v-model="form.model" label="GGUF file (absolute path)" placeholder="/var/lib/vpn4hound/models/model.gguf" density="compact" class="v4h-mono" />
    <div class="v4h-actions">
      <v-text-field v-model="form.max_context" label="Context tokens" type="number" density="compact" style="max-width: 150px" />
      <v-text-field v-model="form.max_tokens" label="Answer tokens" type="number" density="compact" style="max-width: 150px" />
      <v-switch v-model="form.fast" label="Fast int8" density="compact" hide-details color="primary" />
      <v-switch v-model="form.autoload" label="Load at start" density="compact" hide-details color="primary" />
    </div>
    <div class="v4h-actions">
      <v-btn :loading="busy" @click="save">Save</v-btn>
      <v-btn :loading="busy" :disabled="!status.configured || status.loading" @click="post('/api/manage/analyst/load', {})">Load</v-btn>
      <v-btn variant="text" :loading="busy" :disabled="!status.loaded" @click="post('/api/manage/analyst/unload', {})">Unload</v-btn>
    </div>
    <ModelFiles :files="data?.files" @changed="refreshStatus" @use="useModel" />

    <div class="v4h-panel-head"><h3>Ask</h3></div>
    <div class="v4h-actions">
      <v-select v-model="ask.task" :items="TASKS" label="Task" density="compact" style="max-width: 260px" hide-details />
      <v-text-field v-model="ask.minutes" label="Minutes" type="number" density="compact" style="max-width: 110px" hide-details />
    </div>
    <v-text-field v-model="ask.question" label="Question" placeholder="DNS of the phone to unknown names in the last hour" density="compact" counter="500"
      @keyup.enter="submit" />
    <div class="v4h-actions">
      <v-btn color="primary" :loading="busy || waiting" :disabled="!status.configured || !ask.question.trim()" @click="submit">Ask</v-btn>
      <v-btn :loading="busy || waiting" :disabled="!status.configured" @click="triage">Triage the last {{ ask.minutes }} min</v-btn>
    </div>
    <v-alert v-if="!status.configured" type="info" variant="tonal" density="compact">Choose a .gguf file first, such as a small instruct model (Qwen 2.5 1.5B, Llama 3.2 3B, Phi-3 mini).</v-alert>

    <template v-if="job">
      <div class="v4h-panel-head"><h3>Answer</h3><span class="v4h-muted">{{ job.state }}<span v-if="result"> · {{ result.model }} · {{ result.seconds }} s</span></span></div>
      <v-progress-linear v-if="waiting" indeterminate color="primary" class="mb-2" />
      <v-alert v-if="job.state === 'failed'" type="error" variant="tonal" density="compact">{{ job.error }}</v-alert>
      <template v-if="result">
        <p v-if="result.why || result.answer || result.summary || result.explanation">{{ result.why || result.answer || result.summary || result.explanation }}</p>
        <div v-for="search in [result.query !== undefined ? result : result.search].filter(item => item && item.query)" :key="search.query" class="v4h-actions">
          <code class="v4h-mono">{{ search.query }}</code>
          <v-btn size="x-small" color="primary" variant="tonal" @click="open(search)">Open in Traffic</v-btn>
          <span v-if="search.dropped?.length" class="v4h-muted">dropped: {{ search.dropped.join(' ') }}</span>
        </div>
        <template v-for="name in ['benign', 'risky', 'check', 'next']" :key="name">
          <ul v-if="result[name]?.length"><li v-for="line in result[name]" :key="line"><b>{{ name }}:</b> {{ line }}</li></ul>
        </template>
        <dl v-if="result.findings?.length" class="v4h-kv"><template v-for="(item, at) in result.findings" :key="at">
          <dt><v-chip size="x-small" :color="SEVERITY[item.severity]">{{ item.severity }}</v-chip> {{ item.device }}</dt>
          <dd><b>{{ item.title }}</b> · {{ item.why }}
            <v-btn v-if="item.search?.query" size="x-small" variant="text" @click="open(item.search)">{{ item.search.query }}</v-btn></dd>
        </template></dl>
        <template v-if="result.leads?.length">
          <div class="v4h-panel-head"><h3>From the alerts</h3></div>
          <dl class="v4h-kv"><template v-for="lead in result.leads" :key="lead.alert">
            <dt><v-chip size="x-small" :color="SEVERITY[lead.severity]">{{ lead.severity }}</v-chip></dt>
            <dd>{{ lead.title }} <v-btn size="x-small" variant="text" @click="open(lead.search)">{{ lead.search.query }}</v-btn>
              <v-btn size="x-small" variant="text" @click="explain(lead.alert)">Explain</v-btn></dd>
          </template></dl>
        </template>
      </template>
    </template>

    <template v-if="!hidden && alerts.length">
      <div class="v4h-panel-head"><h3>Explain an alert</h3></div>
      <dl class="v4h-kv"><template v-for="alert in alerts.slice(0, 8)" :key="alert.id">
        <dt><v-chip size="x-small" :color="SEVERITY[alert.severity]">{{ alert.severity }}</v-chip></dt>
        <dd>{{ alert.message }} <v-btn size="x-small" variant="text" :disabled="!status.configured" @click="explain(alert.id)">Explain</v-btn></dd>
      </template></dl>
    </template>
  </section>
</template>
