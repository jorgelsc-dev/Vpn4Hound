<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { mdiDelete, mdiPencil, mdiPlus } from '@mdi/js';
import { bytes } from './model.js';
import { ago, ms, percent, plural, span } from './charts.js';
import { act, api, notify, openNode, openTraffic, prefs } from './store.js';
import { pace, paused, useViews } from './views.js';
import DataGrid from './DataGrid.vue';
import FindingsPanel from './FindingsPanel.vue';
import FlowChart from './FlowChart.vue';
import ShareBars from './ShareBars.vue';
import StatTiles from './StatTiles.vue';
import ViewBar from './ViewBar.vue';

const TABS = [{value: 'overview', title: 'Overview'}, {value: 'requests', title: 'Requests'}, {value: 'sites', title: 'Sites'}, {value: 'cache', title: 'Cache'}];
const tab = ref('overview'), search = ref(''), wanted = ref('');
const {data, state, load} = useViews({http: query => '/api/views/http?' + query({search: wanted.value}), traffic: query => tab.value === 'overview' && '/api/views/traffic?' + query({protocol: 'http,http-proxy'})});
let debounce;
watch(search, text => { clearTimeout(debounce); debounce = setTimeout(() => { wanted.value = (text || '').trim(); load(true); }, 300); });
watch(tab, value => { if (value === 'overview') load(true); });
const seen = computed(() => data.http), cache = computed(() => seen.value?.cache || {}), stats = computed(() => cache.value.stats || {}), plan = computed(() => cache.value.plan || {rules: []});
const requests = computed(() => seen.value?.requests || []), sites = computed(() => seen.value?.sites || []);
const sum = (rows, key) => rows.reduce((total, row) => total + (row[key] || 0), 0);
const tiles = computed(() => {
  const all = sum(sites.value, 'requests'), errors = sum(sites.value, 'errors'), plain = seen.value?.plain || [];
  return [
    {title: 'Requests read', value: all.toLocaleString(), note: plural(sites.value.length, 'site')}, {title: 'Errors', value: percent(errors, all), note: plural(errors, 'request'), tone: errors > all / 10 ? 'warning' : 'primary'},
    {title: 'Without encryption', value: sum(plain, 'requests').toLocaleString(), note: plural(plain.length, 'site') + ' through the VPN', tone: plain.length ? 'warning' : 'success'},
    {title: 'From the cache', value: percent(stats.value.hits, (stats.value.hits || 0) + (stats.value.misses || 0)), note: `${bytes(stats.value.savedBytes)} not downloaded again`, tone: 'secondary'},
  ];
});
const REQUESTS = [{title: 'Time', key: 'at', mono: true}, {title: 'Method', key: 'method', mono: true}, {title: 'Status', key: 'status', mono: true}, {title: 'Address', key: 'url'}, {title: 'Device', key: 'device'}, {title: 'Type', key: 'type'}, {title: 'Size', key: 'bytes', end: true, mono: true}, {title: 'Took', key: 'ms', end: true, mono: true}, {title: 'May a cache keep it?', key: 'cacheable'}];
const SITES = [{title: 'Site', key: 'host'}, {title: 'Requests', key: 'requests', end: true, mono: true}, {title: 'Errors', key: 'errors', end: true, mono: true}, {title: 'Data', key: 'bytes', end: true, mono: true}, {title: 'Average', key: 'ms', end: true, mono: true}, {title: 'Protection', key: 'missing', sort: false}, {title: 'Last', key: 'last', end: true}, {title: '', key: 'do', sort: false, end: true}];
const PAGES = [{title: 'Address', key: 'url'}, {title: 'Status', key: 'status', mono: true}, {title: 'Type', key: 'type'}, {title: 'Size', key: 'bytes', end: true, mono: true}, {title: 'Used', key: 'hits', end: true, mono: true}, {title: 'Kept for', key: 'age', end: true}, {title: 'Expires in', key: 'ttl', end: true}, {title: 'Cache', key: 'rule'}, {title: '', key: 'do', sort: false, end: true}];
const CACHES = [{title: 'Name', key: 'name'}, {title: 'Applies to', key: 'host'}, {title: 'What it does', key: 'action'}, {title: 'Now', key: 'now', sort: false}, {title: '', key: 'do', sort: false, end: true}];

// The first cache that fits an address decides, so their order matters.
const editor = reactive({open: false, was: null, name: '', host: '', path: '', action: 'keep', ttl: 3600, stale: 86400, enabled: true}), saving = ref(false), quota = ref(64), address = ref('');
watch(() => plan.value.quota_mb, value => { if (value) quota.value = value; }, {immediate: true});
const TIMES = [{title: '1 minute', value: 60}, {title: '5 minutes', value: 300}, {title: '1 hour', value: 3600}, {title: '1 day', value: 86400}, {title: '1 week', value: 604800}, {title: '30 days', value: 2592000}];
const times = (value, none) => [...(none ? [{title: none, value: 0}] : []), ...TIMES, ...(value && !TIMES.some(time => time.value === value) ? [{title: span(value), value}] : [])];
function edit(rule, host = '') { Object.assign(editor, {open: true, was: rule?.name ?? null, name: host, host, path: '', action: 'keep', ttl: 3600, stale: 86400, enabled: true}, rule || {}); }
async function savePlan(rules, size = plan.value.quota_mb) { saving.value = true; const done = await act('/api/manage/http-cache', {quota_mb: Number(size), rules}); saving.value = false; if (done) await load(true); return done; }
async function saveRule() {
  const {name, host, path, action, ttl, stale, enabled} = editor;
  const rule = {name: name.trim(), host: (host || '').trim(), path: (path || '').trim(), action, enabled, ...(action === 'keep' ? {ttl: Number(ttl), stale: Number(stale)} : {})};
  const rules = editor.was == null ? [...plan.value.rules, rule] : plan.value.rules.map(item => item.name === editor.was ? rule : item);
  if (await savePlan(rules)) editor.open = false;
}
const inRule = name => (cache.value.entries || []).filter(entry => entry.rule === name);
async function forget(body) { if (await act('/api/manage/http-cache/forget', body)) await load(true); }
async function warm() { const url = (address.value || '').trim(); if (!url) return; saving.value = true; try { await api('/api/fetch', {url: url.includes('://') ? url : 'http://' + url}); notify('The page was fetched. It is below if it may be kept.', 'success'); address.value = ''; setTimeout(() => load(true), 400); } catch (error) { notify(error.message, 'error'); } finally { saving.value = false; } }
const open = row => openTraffic(row.source, `host:${new URL(row.url).hostname}`);
</script>

<template>
  <div class="v4h-traffic">
    <ViewBar v-model:tab="tab" v-model:search="search" title="HTTP" about="Requests that could be read: plain HTTP, and HTTPS of the domains you chose to inspect" :tabs="TABS" search-label="Filter by address" :busy="state.busy" :error="state.error" @refresh="load()" />
    <template v-if="tab === 'overview'">
      <StatTiles :tiles="tiles" />
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>HTTP without encryption through the VPN</h3></div><FlowChart :data="data.traffic?.available ? data.traffic : null" :lines="data.traffic?.series?.device" :poll-ms="pace(prefs.views.seconds)" :paused="paused" :height="210" label="Plain HTTP over time" /></section>
      <div class="v4h-columns three">
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Results</h3></div><ShareBars :rows="seen?.statuses" /></section><section class="v4h-card-box"><div class="v4h-panel-head"><h3>Methods</h3></div><ShareBars :rows="seen?.methods" /></section><section class="v4h-card-box"><div class="v4h-panel-head"><h3>Content</h3></div><ShareBars :rows="seen?.types" /></section>
      </div>
      <div class="v4h-columns">
        <FindingsPanel :findings="data.traffic?.findings" :seconds="prefs.views.seconds" clean="No plain HTTP leaves for the Internet in this window." />
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Sites without encryption</h3></div>
          <DataGrid :columns="[{title: 'Site', key: 'host'}, {title: 'Requests', key: 'requests', end: true, mono: true}, {title: 'Devices', key: 'devices', sort: false}, {title: 'Latest', key: 'latest'}]" :rows="seen?.plain" :page="8" label="Sites without encryption" empty="None in this window."><template #host="{row}"><strong>{{ row.host }}</strong></template><template #devices="{row}">{{ row.devices.join(', ') }}</template><template #latest="{row}"><span class="v4h-answer v4h-mono">{{ row.latest }}</span></template></DataGrid></section>
      </div>
    </template>

    <section v-else-if="tab === 'requests'" class="v4h-card-box"><div class="v4h-panel-head"><h3>Requests</h3><span class="v4h-muted">the latest 300; click one to see its headers and content in Traffic</span></div>
      <DataGrid :columns="REQUESTS" :rows="requests" :page="50" label="HTTP requests" clickable empty="No requests were read in this window. Start MITM and choose domains (Map, node 05), or use the browser proxy." @open="open">
        <template #at="{row}">{{ new Date(row.at * 1000).toLocaleTimeString(undefined, {hour12: false}) }}</template><template #status="{row}"><v-chip size="x-small" variant="tonal" :color="!row.status || row.status >= 400 ? 'error' : 'success'">{{ row.status || 'no answer' }}</v-chip></template>
        <template #url="{row}"><span class="v4h-answer v4h-mono" :title="row.url">{{ row.url }}</span></template><template #bytes="{row}">{{ bytes(row.bytes) }}</template><template #ms="{row}">{{ ms(row.ms) }}</template>
        <template #cacheable="{row}"><v-chip v-if="row.fromCache" size="x-small" color="secondary">came from the cache ({{ row.fromCache }})</v-chip><span v-else class="v4h-muted">{{ row.cacheable || '—' }}</span></template>
      </DataGrid></section>

    <section v-else-if="tab === 'sites'" class="v4h-card-box"><div class="v4h-panel-head"><h3>Sites</h3><span class="v4h-muted">protection: what their HTTPS pages tell the browser</span></div>
      <DataGrid :columns="SITES" :rows="sites" :page="50" label="Sites" empty="No sites in this window.">
        <template #host="{row}"><strong>{{ row.host }}</strong></template><template #bytes="{row}">{{ bytes(row.bytes) }}</template><template #ms="{row}">{{ ms(row.ms) }}</template><template #last="{row}">{{ ago(row.last, seen.now) }}</template>
        <template #missing="{row}"><v-chip v-if="row.plain" size="x-small" color="warning">not encrypted</v-chip><v-chip v-for="name in row.missing" :key="name" size="x-small" color="warning" variant="outlined">no {{ name }}</v-chip><span v-if="!row.plain && !row.missing.length" class="v4h-muted">{{ row.checked ? 'nothing missing' : 'no page seen yet' }}</span></template>
        <template #do="{row}"><v-btn v-if="row.plain" size="x-small" variant="text" :prepend-icon="mdiPlus" @click="edit(null, row.host)">Cache</v-btn><v-btn size="x-small" variant="text" @click="openTraffic('all', `host:${row.host}`)">Traffic</v-btn></template>
      </DataGrid></section>

    <template v-else>
      <StatTiles :tiles="[{title: 'Pages kept', value: (stats.objects || 0).toLocaleString(), note: `${bytes(stats.bytes)} of ${bytes(stats.quotaBytes)}`}, {title: 'From the cache', value: percent(stats.hits, (stats.hits || 0) + (stats.misses || 0)), note: `${(stats.hits || 0).toLocaleString()} used, ${(stats.misses || 0).toLocaleString()} asked to the site`, tone: 'secondary'}, {title: 'Not downloaded again', value: bytes(stats.savedBytes), note: 'since the panel started', tone: 'secondary'}, {title: 'Dropped for space', value: (stats.evictions || 0).toLocaleString(), note: 'the least used go first', tone: stats.evictions ? 'warning' : 'primary'}]" />
      <v-alert type="info" variant="tonal" density="compact" class="v4h-issue">This cache serves the plain HTTP pages of the browser proxy ({{ seen?.proxy }}) to browsers of this computer. HTTPS passes from end to end and cannot be kept, and neither is the traffic of the VPN. Answers with cookies, private or for one person are never kept, whatever a cache says.</v-alert>
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Your caches</h3><div class="v4h-actions flat"><v-btn color="primary" :prepend-icon="mdiPlus" @click="edit(null)">New cache</v-btn><v-btn variant="text" @click="openNode('15')">Proxy settings</v-btn></div></div>
        <DataGrid :columns="CACHES" :rows="plan.rules" label="Caches" empty="None yet. Without one, pages are kept only as long as their site says.">
          <template #name="{row}"><strong>{{ row.name }}</strong> <v-chip v-if="!row.enabled" size="x-small">off</v-chip></template><template #host="{row}"><span class="v4h-mono">{{ row.host ? `${row.host} and under it` : 'every site' }}{{ row.path ? ` · ${row.path}…` : '' }}</span></template>
          <template #action="{row}">{{ row.action === 'skip' ? 'Never keeps its pages' : `Keeps pages for ${span(row.ttl)}` }}<span v-if="row.stale" class="v4h-muted"> · {{ span(row.stale) }} more if the site fails</span></template>
          <template #now="{row}"><span class="v4h-muted">{{ row.action === 'keep' ? `${plural(inRule(row.name).length, 'page')}, ${bytes(sum(inRule(row.name), 'bytes'))}` : '—' }}</span></template>
          <template #do="{row}"><v-btn v-if="inRule(row.name).length" size="x-small" variant="text" @click="forget({rule: row.name})">Empty</v-btn><v-btn icon size="x-small" variant="text" :aria-label="'Edit ' + row.name" @click="edit(row)"><v-icon :icon="mdiPencil" /></v-btn><v-btn icon size="x-small" variant="text" :aria-label="'Delete ' + row.name" @click="savePlan(plan.rules.filter(item => item.name !== row.name))"><v-icon :icon="mdiDelete" /></v-btn></template>
        </DataGrid>
        <form class="v4h-inline" @submit.prevent="savePlan(plan.rules, quota)"><v-text-field v-model="quota" type="number" min="1" max="512" label="Memory for all pages (MiB)" /><v-btn type="submit" :loading="saving" :disabled="Number(quota) === plan.quota_mb">Save size</v-btn></form></section>
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Kept pages</h3><div class="v4h-actions flat"><v-btn color="warning" :disabled="!stats.objects" @click="forget({all: true})">Empty the cache</v-btn></div></div>
        <form class="v4h-inline" @submit.prevent="warm"><v-text-field v-model="address" label="Get a page now, so that it is ready" placeholder="http://example.com/page" spellcheck="false" /><v-btn type="submit" :loading="saving">Get</v-btn></form>
        <DataGrid :columns="PAGES" :rows="(cache.entries || []).filter(entry => entry.url.toLowerCase().includes(wanted.toLowerCase()))" label="Kept pages" empty="No pages yet. They appear when a browser asks for them through the proxy.">
          <template #url="{row}"><span class="v4h-answer v4h-mono" :title="row.url">{{ row.url }}</span></template><template #bytes="{row}">{{ bytes(row.bytes) }}</template><template #hits="{row}">{{ row.hits }}×</template><template #age="{row}">{{ span(row.age) }}</template><template #ttl="{row}">{{ row.ttl ? span(row.ttl) : 'checked each time' }}</template><template #rule="{row}">{{ row.rule || 'as the site says' }}</template>
          <template #do="{row}"><v-btn size="x-small" variant="text" @click="forget({url: row.url})">Forget</v-btn></template>
        </DataGrid></section>
    </template>

    <v-dialog v-model="editor.open" max-width="560"><v-card :title="editor.was == null ? 'New cache' : 'Edit cache'"><v-card-text><form id="v4h-cache" class="v4h-fields" @submit.prevent="saveRule">
      <v-text-field v-model="editor.name" label="Name" placeholder="News" maxlength="40" />
      <div class="v4h-fields v4h-row2"><v-text-field v-model="editor.host" label="Site" placeholder="example.com" hint="With the names under it. Empty: every site." persistent-hint spellcheck="false" /><v-text-field v-model="editor.path" label="Path starts with" placeholder="/images/" hint="Empty: the whole site." persistent-hint spellcheck="false" /></div>
      <v-select v-model="editor.action" label="What to do with its pages" :items="[{title: 'Keep them for a time', value: 'keep'}, {title: 'Never keep them', value: 'skip'}]" />
      <div v-if="editor.action === 'keep'" class="v4h-fields v4h-row2"><v-select v-model="editor.ttl" label="Keep for" :items="times(editor.ttl)" /><v-select v-model="editor.stale" label="If the site fails, use them for" :items="times(editor.stale, 'No longer')" /></div>
      <v-switch v-model="editor.enabled" label="In use" color="primary" inset hide-details /></form></v-card-text>
      <v-card-actions><v-spacer /><v-btn variant="text" @click="editor.open = false">Cancel</v-btn><v-btn color="primary" type="submit" form="v4h-cache" :loading="saving" :disabled="!editor.name.trim()">Save</v-btn></v-card-actions></v-card></v-dialog>
  </div>
</template>
