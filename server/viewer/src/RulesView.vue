<script setup>
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import { mdiCheck, mdiDelete, mdiPencil, mdiPlay, mdiPlus, mdiRefresh } from '@mdi/js';
import { ago } from './charts.js';
import { api, live, notify } from './store.js';
import { ACTIONS, DAYS, METHODS, PROTOCOLS, TEMPLATES, TONES, blank, exception, freeId, fromForm, ordered, put, setState, toForm, what, when } from './rules.js';
import DataGrid from './DataGrid.vue';
import StatTiles from './StatTiles.vue';

const TABS = [{value: 'rules', title: 'Rules'}, {value: 'try', title: 'Try'}, {value: 'blocked', title: 'Latest blocks'}];
const tab = ref('rules'), data = ref(null), error = ref(''), busy = ref(false);
const document_ = computed(() => data.value?.document || {}), active = computed(() => data.value?.active || null);
const rules = computed(() => ordered(document_.value.rules).map(rule => ({...rule, hits: active.value?.decisions?.[rule.id] || 0, last: active.value?.last?.[rule.id] || 0, slowed: active.value?.decisions?.[`${rule.id}:over-limit`] || 0})));
const peers = computed(() => [...Object.keys(document_.value.groups || {}).map(name => ({value: '@' + name, title: `Group ${name}`})), ...(live.state?.peers || []).map(peer => ({value: peer.name, title: peer.name}))]);
const blockedCount = computed(() => {
  const blocks = new Set(rules.value.filter(rule => ['drop', 'reject'].includes(rule.action)).map(rule => rule.id));
  return Object.entries(active.value?.decisions || {}).reduce((sum, [name, count]) => sum + (blocks.has(name) || name.startsWith('strict:') || name === 'default' && active.value.default === 'drop' ? count : 0), 0);
});
const tiles = computed(() => [
  {title: 'Active rules', value: rules.value.filter(rule => rule.state !== 'disabled').length, note: active.value?.outOfHours?.length ? `${active.value.outOfHours.length} out of their hours now` : 'of ' + rules.value.length},
  {title: 'Packets blocked', value: blockedCount.value.toLocaleString(), note: 'since the rules were last changed', tone: 'secondary'},
  {title: 'Connections', value: (active.value?.flows || 0).toLocaleString(), note: 'that the server follows now'},
  {title: 'Without a rule', value: document_.value.default === 'drop' ? 'Blocked' : 'Allowed', note: `incoming: ${document_.value.default_in === 'drop' ? 'blocked' : 'allowed'}`, tone: document_.value.default === 'drop' ? 'warning' : 'primary'},
]);
const COLUMNS = [{title: 'Order', key: 'priority', end: true, mono: true}, {title: 'Rule', key: 'id'}, {title: 'What it does', key: 'action'}, {title: 'Who', key: 'peers', sort: false}, {title: 'What', key: 'what', sort: false}, {title: 'When', key: 'when', sort: false}, {title: 'Packets', key: 'hits', end: true, mono: true}, {title: 'Last', key: 'last', end: true}, {title: '', key: 'do', sort: false, end: true}];

async function load() {
  try { data.value = await api('/api/manage/policy'); error.value = ''; } catch (problem) { error.value = problem.message; }
}
// Reads the document again before it changes it: somebody else may have saved meanwhile.
async function change(edit) {
  busy.value = true;
  try {
    const {document} = await api('/api/manage/policy');
    const result = await api('/api/manage/policy', {document: edit(document)});
    notify(result.message, 'success'); await load(); setTimeout(load, 3500);
    return true;
  } catch (problem) { notify(problem.message, 'error'); return false; }
  finally { busy.value = false; }
}
const setField = (name, value) => change(document => ({...document, [name]: value}));
const toggle = rule => change(document => setState(document, rule.id, rule.state === 'disabled' ? 'active' : 'disabled'));
const remove = rule => window.confirm(`Delete the rule ${rule.id}?`) && change(document => setState(document, rule.id, 'deleted'));

// ---- form
const open = ref(false), form = reactive(blank()), editing = ref(null), sample = ref(''), sampled = reactive({});
const isIn = computed(() => form.direction === 'in');
function start(values, old = null) { Object.assign(form, blank(), values); sample.value = ''; if (!old) form.id = freeId(document_.value.rules, form.id || 'rule'); editing.value = old; open.value = true; }
const edit = rule => { const old = document_.value.rules.find(item => item.id === rule.id); start(toForm(old), old); };
async function save() {
  let rule;
  try { rule = fromForm(form, editing.value || {}); } catch (problem) { return notify(problem.message, 'warning'); }
  if (Object.keys(rule).length === 2 && ['drop', 'reject'].includes(rule.action) && !window.confirm('This rule blocks everything for every device, also this panel inside the VPN. Save it?')) return;
  if (await change(document => put(document, rule, editing.value?.id))) open.value = false;
}
const PATTERNS = [{key: 'domain_regex', label: 'Regular expression for names', hint: '(^|\\.)ads?[0-9]*\\.example$'}, {key: 'url_regex', label: 'Regular expression for addresses', hint: '^site\\.example/private/'}, {key: 'payload_regex', label: 'Regular expression for contents', hint: 'the first 2 kB that are not encrypted'}];
let debounce;
watch(() => [open.value, sample.value, ...PATTERNS.map(item => form[item.key])], () => {
  clearTimeout(debounce);
  debounce = setTimeout(async () => {
    for (const {key} of PATTERNS) {
      if (!open.value || !form[key]) { delete sampled[key]; continue; }
      try { sampled[key] = await api('/api/manage/policy/regex', {pattern: form[key], samples: sample.value ? [sample.value] : []}); } catch { delete sampled[key]; }
    }
  }, 300);
});
const verdict = key => !sampled[key] ? '' : sampled[key].valid ? sample.value ? sampled[key].matches[0] ? 'It finds the example.' : 'It does not find the example.' : '' : sampled[key].error;

// ---- try
const question = reactive({peer: '', site: '', address: '', port: '', protocol: 'tcp', method: '', direction: 'out'}), answer = ref(null), impact = ref(null);
async function ask() {
  const site = question.site.trim(), isUrl = /\/|\?/.test(site.replace(/^\w+:\/\//, '')) || !!question.method;
  const query = {peer: question.peer || '', protocol: question.protocol, direction: question.direction, ...(question.address ? {address: question.address.trim()} : {}), ...(question.port ? {port: Number(question.port)} : {}),
    ...(site ? isUrl ? {url: site, method: question.method || 'GET'} : {name: site.replace(/^\w+:\/\//, '')} : {})};
  try { answer.value = await api('/api/manage/policy/test', {query}); } catch (problem) { answer.value = null; notify(problem.message, 'error'); }
}
async function simulate() {
  try { impact.value = await api('/api/manage/policy/simulate', {document: document_.value}); } catch (problem) { notify(problem.message, 'error'); }
}
const impacts = computed(() => Object.entries(impact.value?.impact || {}).map(([name, count]) => ({name, count})).sort((a, b) => b.count - a.count));

// ---- blocks: the server writes them when somebody asks, and answers at its next round (every 3 s).
const blocks = ref(null), reading = ref(false);
async function readBlocks() {
  if (reading.value) return;
  reading.value = true;
  const before = blocks.value?.at || 0;
  try {
    await api('/api/manage/policy/blocked', {});
    for (let turn = 0; turn < 8 && tab.value === 'blocked'; turn++) {
      await new Promise(resolve => setTimeout(resolve, 800));
      const shown = await api('/api/views/blocked');
      if (shown.available && shown.at > before) { blocks.value = shown; break; }
    }
  } catch (problem) { blocks.value = {error: problem.message}; }
  finally { reading.value = false; }
}
const BLOCKS = [{title: 'Time', key: 'time', mono: true}, {title: 'Device', key: 'peer'}, {title: 'Rule', key: 'rule'}, {title: 'Site', key: 'name'}, {title: 'Address', key: 'address', mono: true}, {title: 'Port', key: 'port', end: true, mono: true}, {title: 'Times', key: 'count', end: true, mono: true}, {title: '', key: 'do', sort: false, end: true}];
const allow = row => { tab.value = 'rules'; start(exception(row)); };

let timer;
watch(tab, value => { if (value === 'blocked') readBlocks(); });
onMounted(() => { load(); timer = setInterval(() => { if (document.hidden) return; if (tab.value === 'blocked') readBlocks(); else load(); }, 10000); });
onUnmounted(() => { clearInterval(timer); clearTimeout(debounce); });
</script>

<template>
  <div class="v4h-traffic v4h-rules">
    <header class="v4h-viewhead"><div><h2>Rules</h2><p class="v4h-muted">What each device may open, when, and how fast. The first rule that decides wins.</p></div>
      <v-btn-toggle v-model="tab" mandatory density="compact" variant="outlined" divided color="primary" aria-label="Rules sections"><v-btn v-for="item in TABS" :key="item.value" :value="item.value" size="small">{{ item.title }}</v-btn></v-btn-toggle></header>
    <v-alert v-if="error" type="error" variant="tonal" density="compact" class="v4h-issue" role="alert">{{ error }}</v-alert>
    <v-alert v-if="active?.error" type="error" variant="tonal" density="compact" class="v4h-issue">policy.json was refused, the previous rules stay active: {{ active.error }}</v-alert>
    <v-alert v-if="data && !active" type="info" variant="tonal" density="compact" class="v4h-issue">The VPN server is not running: the rules apply when it starts.</v-alert>

    <template v-if="tab === 'rules'">
      <StatTiles :tiles="tiles" />
      <section class="v4h-card-box">
        <div class="v4h-panel-head"><h3>Add a rule</h3><v-btn color="primary" :prepend-icon="mdiPlus" @click="start({})">New rule</v-btn></div>
        <div class="v4h-templates"><button v-for="item in TEMPLATES" :key="item.title" type="button" class="v4h-template" @click="start(item.form)"><strong>{{ item.title }}</strong><span class="v4h-muted">{{ item.about }}</span></button></div>
      </section>
      <section class="v4h-card-box">
        <div class="v4h-panel-head"><h3>Rules</h3><v-btn icon variant="text" size="x-small" :loading="busy" aria-label="Refresh" @click="load"><v-icon :icon="mdiRefresh" /></v-btn></div>
        <DataGrid :columns="COLUMNS" :rows="rules" :row-key="row => row.id" label="Rules" empty="No rules: every device may open everything.">
          <template #priority="{row}">{{ row.priority || 0 }}</template>
          <template #id="{row}"><strong>{{ row.id }}</strong><div v-if="row.reason" class="v4h-muted">{{ row.reason }}</div></template>
          <template #action="{row}"><v-chip size="x-small" :color="row.state === 'disabled' ? undefined : TONES[row.action]">{{ row.state === 'disabled' ? 'Off' : ACTIONS.find(item => item.value === row.action)?.title }}</v-chip> <v-chip v-if="row.alert" size="x-small" color="info">alert</v-chip></template>
          <template #peers="{row}">{{ row.peers?.join(', ') || 'every device' }}</template>
          <template #what="{row}"><span class="v4h-break">{{ row.direction === 'in' ? 'incoming · ' : '' }}{{ what(row) }}</span></template>
          <template #when="{row}">{{ when(row) }}<span v-if="active?.outOfHours?.includes(row.id)" class="v4h-muted"> (not now)</span></template>
          <template #hits="{row}">{{ row.action === 'limit' ? `${row.slowed.toLocaleString()} held` : row.hits.toLocaleString() }}</template>
          <template #last="{row}">{{ row.last ? ago(row.last, Date.now() / 1000) : '—' }}</template>
          <template #do="{row}"><span class="v4h-rowactions">
            <v-btn size="x-small" variant="text" :disabled="busy" @click="toggle(row)">{{ row.state === 'disabled' ? 'Turn on' : 'Turn off' }}</v-btn>
            <v-btn icon size="x-small" variant="text" :aria-label="'Edit ' + row.id" @click="edit(row)"><v-icon :icon="mdiPencil" /></v-btn>
            <v-btn icon size="x-small" variant="text" color="error" :disabled="busy" :aria-label="'Delete ' + row.id" @click="remove(row)"><v-icon :icon="mdiDelete" /></v-btn></span></template>
        </DataGrid>
      </section>
      <section class="v4h-card-box">
        <div class="v4h-panel-head"><h3>Without a rule</h3></div>
        <div class="v4h-fields">
          <v-select :model-value="document_.default || 'allow'" :items="[{value: 'allow', title: 'Allow'}, {value: 'drop', title: 'Block'}]" label="What devices open" :disabled="busy" @update:model-value="value => setField('default', value)" />
          <v-select :model-value="document_.default_in || 'allow'" :items="[{value: 'allow', title: 'Allow'}, {value: 'drop', title: 'Block'}]" label="What others open to the devices" :disabled="busy" @update:model-value="value => setField('default_in', value)" />
        </div>
        <v-switch :model-value="!!document_.strict" color="primary" density="compact" hide-details label="Close the ways around the rules by name" :disabled="busy" @update:model-value="value => setField('strict', value)" />
        <p class="v4h-muted v4h-note">It blocks encrypted DNS of others, private relays, and connections to the Internet that hide the name of the site. Some apps that connect without a name may stop working; a rule that allows their address is an exception.</p>
      </section>
    </template>

    <template v-else-if="tab === 'try'">
      <section class="v4h-card-box">
        <div class="v4h-panel-head"><h3>What would happen?</h3></div>
        <div class="v4h-fields">
          <v-select v-model="question.peer" :items="peers.filter(item => !item.value.startsWith('@'))" label="Device" />
          <v-text-field v-model="question.site" label="Site or address of a page" placeholder="www.example.com" spellcheck="false" @keyup.enter="ask" />
          <v-text-field v-model="question.address" label="IP address" spellcheck="false" />
          <v-text-field v-model="question.port" label="Port" placeholder="443" type="number" />
          <v-select v-model="question.protocol" :items="PROTOCOLS" label="Protocol" />
          <v-select v-model="question.method" :items="[{value: '', title: 'Any'}, ...METHODS.map(value => ({value, title: value}))]" label="Method" />
          <v-select v-model="question.direction" :items="[{value: 'out', title: 'The device opens it'}, {value: 'in', title: 'Others open it to the device'}]" label="Direction" />
        </div>
        <div class="v4h-actions"><v-btn color="primary" :prepend-icon="mdiPlay" @click="ask">Try</v-btn></div>
        <v-alert v-if="answer" :type="answer.allowed ? 'success' : 'error'" variant="tonal" density="compact" class="mt-3"><strong>{{ answer.allowed ? 'Allowed' : 'Blocked' }}</strong> · {{ answer.rule === 'default' ? 'no rule applies' : answer.rule }}<span v-if="answer.limits.length"> · slowed down by {{ answer.limits.join(', ') }}</span><span v-if="answer.watches.length"> · watched by {{ answer.watches.join(', ') }}</span></v-alert>
      </section>
      <section class="v4h-card-box">
        <div class="v4h-panel-head"><h3>With the latest traffic</h3><v-btn :prepend-icon="mdiPlay" @click="simulate">Check</v-btn></div>
        <p class="v4h-muted">What the saved rules decide about the connections that the server captured last.</p>
        <DataGrid v-if="impact" :columns="[{title: 'Result', key: 'name', mono: true}, {title: 'Connections', key: 'count', end: true, mono: true}]" :rows="impacts" label="Effect of the rules" empty="There are no captured connections of the devices." />
      </section>
    </template>

    <section v-else class="v4h-card-box">
      <div class="v4h-panel-head"><h3>Latest blocks</h3><v-btn icon variant="text" size="x-small" :loading="reading" aria-label="Refresh" @click="readBlocks"><v-icon :icon="mdiRefresh" /></v-btn></div>
      <v-alert v-if="blocks?.error" type="info" variant="tonal" density="compact">{{ blocks.error }}</v-alert>
      <DataGrid :columns="BLOCKS" :rows="blocks?.rows" :page="50" label="Latest blocks" :empty="reading ? 'Asking the server…' : 'Nothing was blocked since the server started.'">
        <template #time="{row}">{{ new Date(row.time * 1000).toLocaleTimeString() }}</template>
        <template #name="{row}"><span class="v4h-break">{{ row.direction === 'in' ? '(incoming) ' : '' }}{{ row.name || '—' }}</span></template>
        <template #do="{row}"><v-btn size="x-small" variant="text" :prepend-icon="mdiCheck" @click="allow(row)">Allow</v-btn></template>
      </DataGrid>
      <p class="v4h-muted v4h-note">The server keeps the last 200 in memory only.</p>
    </section>

    <v-dialog v-model="open" max-width="860" scrollable>
      <v-card><v-card-text class="v4h-ruleform">
        <div class="v4h-panel-head"><h3>{{ editing ? 'Change ' + editing.id : 'New rule' }}</h3></div>
        <div class="v4h-fields">
          <v-text-field v-model="form.id" label="Name" spellcheck="false" />
          <v-select v-model="form.action" :items="ACTIONS" label="What it does" />
          <v-select v-model="form.peers" :items="peers" multiple clearable label="Devices" placeholder="Every device" persistent-placeholder />
          <v-select v-model="form.direction" :items="[{value: 'out', title: 'What they open'}, {value: 'in', title: 'What others open to them'}]" label="Direction" />
        </div>
        <template v-if="!isIn">
          <h4>Sites</h4>
          <v-textarea v-model="form.domains" rows="2" auto-grow label="Sites, with all under them" placeholder="example.com" spellcheck="false" />
          <v-text-field v-for="item in PATTERNS" :key="item.key" v-model="form[item.key]" :label="item.label" :placeholder="item.hint" spellcheck="false" class="v4h-pattern" :messages="verdict(item.key)" :error="sampled[item.key]?.valid === false" />
          <div class="v4h-fields"><v-text-field v-model="sample" label="Example to try the expressions" placeholder="www.example.com" spellcheck="false" /><v-select v-model="form.methods" :items="METHODS" multiple clearable label="HTTP methods" /></div>
          <p class="v4h-muted v4h-note">Addresses and methods of HTTPS pages are only known for the sites that the inspection decrypts. Names are known always.</p>
        </template>
        <h4>Network</h4>
        <div class="v4h-fields">
          <v-text-field v-model="form.dst" :label="isIn ? 'From these networks' : 'To these networks'" placeholder="10.0.0.0/8" spellcheck="false" />
          <v-text-field v-model="form.ports" :label="isIn ? 'Ports of the device' : 'Ports'" placeholder="443, 8000-8100" />
          <v-select v-model="form.proto" :items="PROTOCOLS" multiple clearable label="Protocols" />
        </div>
        <template v-if="form.action === 'limit'">
          <h4>Speed of each device</h4>
          <div class="v4h-fields">
            <v-text-field v-model="form.down" type="number" min="0" label="Download, kB/s" /><v-text-field v-model="form.up" type="number" min="0" label="Upload, kB/s" />
            <v-text-field v-model="form.packets" type="number" min="0" label="Packets per second" /><v-text-field v-model="form.flows" type="number" min="0" label="New connections per second" />
          </div>
          <v-switch v-model="form.shared" color="primary" density="compact" hide-details label="Shared among all the devices of the rule" />
        </template>
        <h4>When</h4>
        <div class="v4h-fields">
          <v-select v-model="form.days" :items="DAYS" multiple clearable label="Days" placeholder="Every day" persistent-placeholder />
          <v-text-field v-model="form.from" type="time" label="From" /><v-text-field v-model="form.to" type="time" label="To" />
          <v-text-field v-model="form.until" type="datetime-local" label="Ends on" />
        </div>
        <h4>More</h4>
        <div class="v4h-fields">
          <v-text-field v-model="form.priority" type="number" label="Order (higher goes first)" />
          <v-select v-model="form.alert" :items="[{value: '', title: 'No'}, {value: 'low', title: 'Low'}, {value: 'medium', title: 'Medium'}, {value: 'high', title: 'High'}]" label="Alert" />
          <v-text-field v-model="form.reason" label="Note" />
        </div>
        <v-switch v-model="form.terminate" color="primary" density="compact" hide-details label="Also end the connections that are open" />
      </v-card-text>
      <v-card-actions><v-spacer /><v-btn variant="text" @click="open = false">Cancel</v-btn><v-btn color="primary" :loading="busy" :disabled="!form.id.trim()" @click="save">Save</v-btn></v-card-actions></v-card>
    </v-dialog>
  </div>
</template>
