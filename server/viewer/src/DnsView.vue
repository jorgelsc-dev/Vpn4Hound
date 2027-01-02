<script setup>
import { computed, onUnmounted, reactive, ref, watch } from 'vue';
import { mdiCached, mdiCancel, mdiCheck, mdiDelete, mdiPlus } from '@mdi/js';
import { STATE, REST, HUES, ago, ms, percent, plural, span } from './charts.js';
import { act, api, notify, openTraffic, prefs } from './store.js';
import { pace, paused, useViews } from './views.js';
import DataGrid from './DataGrid.vue';
import FindingsPanel from './FindingsPanel.vue';
import FlowChart from './FlowChart.vue';
import ShareBars from './ShareBars.vue';
import StatTiles from './StatTiles.vue';
import ViewBar from './ViewBar.vue';

const TABS = [{value: 'overview', title: 'Overview'}, {value: 'history', title: 'History'}, {value: 'names', title: 'Names'}, {value: 'cache', title: 'Cache'}, {value: 'rules', title: 'Rules and records'}];
const tab = ref('overview'), search = ref(''), wanted = ref('');
const {data, state, load} = useViews({
  dns: query => '/api/views/dns?' + query({search: wanted.value}), server: () => '/api/manage/dns',
  around: query => tab.value === 'overview' && '/api/views/traffic?' + query({protocol: 'dns,tls,tcp,quic'}),
});
let debounce;
watch(search, text => { clearTimeout(debounce); debounce = setTimeout(() => { wanted.value = (text || '').trim(); load(true); }, 300); });
const seen = computed(() => data.dns?.available ? data.dns : null), totals = computed(() => seen.value?.totals || {}), active = computed(() => data.server?.active || {});
const LINE = {answered: HUES[0], failed: STATE.critical, silent: REST};
const lines = computed(() => (seen.value?.series || []).map(line => ({...line, color: LINE[line.key]})).filter(line => line.down.some(Boolean)));
const findings = computed(() => (data.around?.findings || []).filter(item => /^(resolver|dot|doh):/.test(item.id)));
const tiles = computed(() => {
  const asked = active.value.queries || 0, blocked = (active.value.blocklisted || 0) + (active.value.denied || 0);
  return [
    {title: 'Questions', value: (totals.value.queries || 0).toLocaleString(), note: plural(totals.value.names, 'name')},
    {title: 'Failed', value: percent(totals.value.failed, totals.value.queries), note: `${(totals.value.failed || 0).toLocaleString()} without the name or with an error`, tone: totals.value.failed > totals.value.queries / 4 ? 'warning' : 'primary'},
    {title: 'Time to answer', value: ms(totals.value.msMedian), note: `95 % under ${ms(totals.value.ms95)}`},
    {title: 'From the cache', value: percent(active.value.cacheHits, asked), note: active.value.cache ? `${(active.value.cacheHits || 0).toLocaleString()} since the server started` : 'the DNS of the server is off', tone: 'secondary'},
    {title: 'Blocked', value: blocked.toLocaleString(), note: 'by lists and rules since the start', tone: 'secondary'},
  ];
});
const result = row => row.result || 'no answer seen';
const HISTORY = [{title: 'Time', key: 'at', mono: true}, {title: 'Device', key: 'deviceName'}, {title: 'Name', key: 'name'}, {title: 'Type', key: 'type', mono: true}, {title: 'Answer', key: 'result'}, {title: 'Took', key: 'ms', end: true, mono: true}, {title: 'Asked to', key: 'resolver', mono: true}, {title: '', key: 'do', sort: false, end: true}];
const NAMES = [{title: 'Name', key: 'name'}, {title: 'Questions', key: 'queries', end: true, mono: true}, {title: 'Failed', key: 'failed', end: true, mono: true}, {title: 'Devices', key: 'devices', sort: false}, {title: 'Types', key: 'types', sort: false}, {title: 'Last answer', key: 'answer'}, {title: 'Last', key: 'last', end: true}, {title: '', key: 'do', sort: false, end: true}];
const CACHE = [{title: 'Name', key: 'name'}, {title: 'Type', key: 'type', mono: true}, {title: 'Answers', key: 'answers', sort: false}, {title: 'Used', key: 'hits', end: true, mono: true}, {title: 'Kept for', key: 'age', end: true}, {title: 'Expires in', key: 'ttl', end: true}, {title: '', key: 'do', sort: false, end: true}];

// The server writes its cache when somebody asks, and answers at its next round (every 3 s).
const cache = ref(null), reading = ref(false);
let timer;
async function readCache() {
  if (reading.value) return;
  reading.value = true;
  const before = cache.value?.at || 0;
  try {
    await api('/api/manage/dns/cache', {});
    for (let turn = 0; turn < 8 && tab.value === 'cache'; turn++) {
      await new Promise(resolve => setTimeout(resolve, 800));
      const shown = await api('/api/views/dns-cache');
      if (shown.available && shown.at > before) { cache.value = {...shown, receivedAt: Date.now()}; break; }
    }
  } catch (error) { cache.value = {error: error.message}; }
  finally { reading.value = false; }
}
watch(tab, value => { clearInterval(timer); if (value === 'overview') load(true); if (value === 'cache') { readCache(); timer = setInterval(() => { if (!paused.value && !document.hidden) readCache(); }, 10000); } });
onUnmounted(() => { clearInterval(timer); clearTimeout(debounce); });
const cached = computed(() => (cache.value?.entries || []).filter(entry => entry.name.includes(wanted.value.toLowerCase())));
async function forget(name) { if (await act('/api/manage/dns/forget', {name})) setTimeout(readCache, 3200); }
async function flush() { if (await act('/api/manage/dns/flush')) setTimeout(readCache, 3200); }

const rules = computed(() => data.server?.document?.rules || []), records = computed(() => data.server?.document?.records || []);
const ACTION = {allow: 'Always allowed', deny: 'Blocked', local: 'Only here', upstream: 'Own upstream', no_cache: 'Never cached'};
const isSimple = rule => ['allow', 'deny', 'no_cache'].includes(rule.action) && rule.upstream == null && rule.priority == null && rule.ttl == null;
const rule = reactive({suffix: '', action: 'deny', device: ''}), record = reactive({name: '', type: 'A', value: ''}), saving = ref(false);
const peers = computed(() => [{title: 'Every device', value: ''}, ...(data.dns?.devices || []).filter(device => device.name !== device.ip).map(device => ({title: device.name, value: device.name}))]);
async function save(path, body) { saving.value = true; const done = await act(path, body); saving.value = false; if (done) await load(true); return done; }
const setRule = (suffix, action, device = '') => save('/api/manage/dns/rule', {suffix, action, ...(device ? {device} : {})});
async function addRule() { if (!rule.suffix.trim()) return notify('Write a domain, such as ads.example.', 'warning'); if (await setRule(rule.suffix, rule.action, rule.device)) rule.suffix = ''; }
async function addRecord() { if (await save('/api/manage/dns/record', {...record})) Object.assign(record, {name: '', value: ''}); }
const ruleOf = name => rules.value.find(item => !item.device && (name === item.suffix || name.endsWith('.' + item.suffix)))?.action;
</script>

<template>
  <div class="v4h-traffic">
    <ViewBar v-model:tab="tab" v-model:search="search" title="DNS" about="What the devices ask, what they get, and what the server remembers" :tabs="TABS" search-label="Filter by name" :busy="state.busy" :error="state.error" @refresh="load()" />
    <template v-if="tab === 'overview'">
      <StatTiles :tiles="tiles" />
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Questions per point</h3><span class="v4h-muted">{{ seen ? `each point is ${span(seen.step)}` : '' }}</span></div><FlowChart :data="seen" :lines="lines" dimension="outcome" counts :poll-ms="pace(prefs.views.seconds)" :paused="paused" :height="210" label="DNS questions over time" /></section>
      <div class="v4h-columns three">
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Most asked</h3></div><ShareBars :rows="(seen?.names || []).slice(0, 8).map(item => ({name: item.name, count: item.queries}))" pick @pick="name => { search = name; tab = 'history'; }" /></section>
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Who asks</h3></div><ShareBars :rows="(seen?.devices || []).slice(0, 8).map(item => ({name: item.name, count: item.queries}))" /></section>
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Results and types</h3></div><ShareBars :rows="seen?.results" /><hr class="v4h-rule"><ShareBars :rows="seen?.types" /></section>
      </div>
      <div class="v4h-columns">
        <FindingsPanel :findings="findings" :seconds="prefs.views.seconds" clean="No device asks another DNS server in this window." />
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Servers that answer</h3></div>
          <DataGrid :columns="[{title: 'Server', key: 'ip', mono: true}, {title: 'Questions', key: 'queries', end: true, mono: true}, {title: 'No answer seen', key: 'unanswered', end: true, mono: true}]" :rows="seen?.resolvers" label="DNS servers"><template #ip="{row}">{{ row.ip }} <v-chip v-if="row.isServer" size="x-small" color="success">this server</v-chip></template></DataGrid>
          <p class="v4h-muted v4h-note">Upstreams of this server: <span class="v4h-mono">{{ Object.entries(active.upstreams || {}).map(([name, count]) => `${name} (${count.ok} answered, ${count.failed} failed)`).join(', ') || '—' }}</span></p></section>
      </div>
    </template>

    <section v-else-if="tab === 'history'" class="v4h-card-box"><div class="v4h-panel-head"><h3>History</h3><span class="v4h-muted">the latest 300 questions, read from the packet capture</span></div>
      <DataGrid :columns="HISTORY" :rows="seen?.history" :page="50" label="DNS history" empty="No questions in this window.">
        <template #at="{row}">{{ new Date(row.at * 1000).toLocaleTimeString(undefined, {hour12: false}) }}</template><template #name="{row}"><strong>{{ row.name }}</strong></template>
        <template #result="{row}"><span class="v4h-answer" :class="{bad: row.failed, none: !row.result}">{{ result(row) }}</span></template><template #ms="{row}">{{ ms(row.ms) }}</template>
        <template #do="{row}"><v-btn size="x-small" variant="text" @click="openTraffic('packets', `proto:dns host:${row.name} ip:${row.device}`)">Packets</v-btn></template>
      </DataGrid></section>

    <section v-else-if="tab === 'names'" class="v4h-card-box"><div class="v4h-panel-head"><h3>Names</h3><span class="v4h-muted">the 100 most asked; a rule also covers the names under it</span></div>
      <DataGrid :columns="NAMES" :rows="seen?.names" :page="50" label="Names" empty="No names in this window.">
        <template #name="{row}"><strong>{{ row.name }}</strong> <v-chip v-if="ruleOf(row.name)" size="x-small">{{ ACTION[ruleOf(row.name)] }}</v-chip></template><template #devices="{row}">{{ row.devices.join(', ') }}</template><template #types="{row}">{{ row.types.join(', ') }}</template>
        <template #answer="{row}"><span class="v4h-answer">{{ row.answer || '—' }}</span></template><template #last="{row}">{{ ago(row.last, seen.now) }}</template>
        <template #do="{row}"><v-btn v-if="ruleOf(row.name) !== 'deny'" size="x-small" variant="text" :prepend-icon="mdiCancel" :disabled="saving" @click="setRule(row.name, 'deny')">Block</v-btn><v-btn v-else size="x-small" variant="text" :prepend-icon="mdiCheck" :disabled="saving" @click="setRule(row.name, 'allow')">Allow</v-btn></template>
      </DataGrid></section>

    <template v-else-if="tab === 'cache'">
      <StatTiles :tiles="[{title: 'Answers kept', value: (cache?.total ?? 0).toLocaleString(), note: `of ${(cache?.size ?? active.cache?.size ?? 0).toLocaleString()} at most`}, {title: 'From the cache', value: percent(active.cacheHits, active.queries), note: `${(active.cacheHits || 0).toLocaleString()} of ${(active.queries || 0).toLocaleString()} questions`, tone: 'secondary'}, {title: 'Kept for', value: active.cache ? `${active.cache.minTtl}–${active.cache.maxTtl} s` : '—', note: active.cache ? `names that do not exist: ${active.cache.negativeTtl} s` : ''}]" />
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Cached answers</h3><div class="v4h-actions flat"><v-btn :prepend-icon="mdiCached" :loading="reading" @click="readCache">Read again</v-btn><v-btn color="warning" :disabled="!cache?.total" @click="flush">Empty the cache</v-btn></div></div>
        <v-alert v-if="cache?.error" type="info" variant="tonal" density="compact">{{ cache.error }}</v-alert>
        <DataGrid v-else :columns="CACHE" :rows="cached" :page="50" label="Cached DNS answers" :empty="reading ? 'Asking the server…' : 'The cache is empty.'">
          <template #name="{row}"><strong>{{ row.name }}</strong> <span v-if="row.upstream" class="v4h-muted v4h-mono">via {{ row.upstream }}</span></template><template #answers="{row}"><span class="v4h-answer" :class="{bad: row.missing}">{{ row.missing ? 'NXDOMAIN' : row.answers.join(', ') || 'no addresses' }}</span></template>
          <template #hits="{row}">{{ row.hits }}×</template><template #age="{row}">{{ span(row.age) }}</template><template #ttl="{row}">{{ span(row.ttl) }}</template>
          <template #do="{row}"><v-btn size="x-small" variant="text" @click="forget(row.name)">Forget</v-btn><v-btn size="x-small" variant="text" :disabled="saving" @click="setRule(row.name, 'no_cache')">Never cache</v-btn></template>
        </DataGrid>
        <p class="v4h-muted v4h-note">The server writes these names only while this page asks for them, and deletes the copy a minute later. Size and times are in "cache" of dns.json (Map, node 04).</p></section>
    </template>

    <div v-else class="v4h-columns">
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Rules by domain</h3></div>
        <form class="v4h-inline" @submit.prevent="addRule"><v-text-field v-model="rule.suffix" label="Domain" placeholder="ads.example" spellcheck="false" /><v-select v-model="rule.action" label="What to do" :items="[{title: 'Block', value: 'deny'}, {title: 'Always allow', value: 'allow'}, {title: 'Never cache', value: 'no_cache'}]" /><v-select v-model="rule.device" label="For" :items="peers" /><v-btn type="submit" color="primary" :prepend-icon="mdiPlus" :loading="saving">Add</v-btn></form>
        <DataGrid :columns="[{title: 'Domain', key: 'suffix'}, {title: 'What it does', key: 'action'}, {title: 'For', key: 'device'}, {title: '', key: 'do', sort: false, end: true}]" :rows="rules" label="DNS rules" empty="No rules yet.">
          <template #suffix="{row}"><strong>{{ row.suffix }}</strong></template><template #action="{row}">{{ ACTION[row.action] || row.action }} <span v-if="row.upstream" class="v4h-mono v4h-muted">{{ row.upstream }}</span></template><template #device="{row}">{{ row.device || 'every device' }}</template>
          <template #do="{row}"><v-btn v-if="isSimple(row)" icon size="x-small" variant="text" :aria-label="'Remove the rule of ' + row.suffix" @click="setRule(row.suffix, 'remove', row.device)"><v-icon :icon="mdiDelete" /></v-btn><span v-else class="v4h-muted">edit in dns.json</span></template>
        </DataGrid></section>
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Own records</h3></div>
        <form class="v4h-inline" @submit.prevent="addRecord"><v-text-field v-model="record.name" label="Name" placeholder="nas.home.arpa" spellcheck="false" /><v-select v-model="record.type" label="Type" :items="['A', 'AAAA', 'CNAME', 'TXT', 'MX', 'SRV', 'PTR']" /><v-text-field v-model="record.value" label="Value" placeholder="10.0.0.5" spellcheck="false" /><v-btn type="submit" color="primary" :prepend-icon="mdiPlus" :loading="saving">Add</v-btn></form>
        <DataGrid :columns="[{title: 'Name', key: 'name'}, {title: 'Type', key: 'type', mono: true}, {title: 'Value', key: 'value', mono: true}, {title: '', key: 'do', sort: false, end: true}]" :rows="records" label="DNS records" empty="No records of your own. Each device already has its name.">
          <template #name="{row}"><strong>{{ row.name }}</strong></template><template #type="{row}">{{ row.type || 'A' }}</template><template #do="{row}"><v-btn icon size="x-small" variant="text" :aria-label="'Remove ' + row.name" @click="save('/api/manage/dns/record', {name: row.name, type: row.type || 'A', value: row.value, remove: true})"><v-icon :icon="mdiDelete" /></v-btn></template>
        </DataGrid></section>
    </div>
  </div>
</template>
