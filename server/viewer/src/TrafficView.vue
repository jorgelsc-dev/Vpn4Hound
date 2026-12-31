<script setup>
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { mdiDownload, mdiMagnify, mdiPause, mdiPlay, mdiRefresh, mdiTableColumn, mdiTune, mdiHelpCircleOutline } from '@mdi/js';
import { SOURCES, bytes, csv, filterRows, hasToken, keyedTokens, normalize, packetParams, parseQuery, removeToken, setToken, sortRows, toggleToken } from './model.js';
import { api, live, prefs, resetPrefs, trafficRequest } from './store.js';
import ConfigForm from './ConfigForm.vue';
import RecordDetail from './RecordDetail.vue';
import OpenAllPanel from './OpenAllPanel.vue';

const t = prefs.traffic;
const query = ref(t.query), page = ref(1), sort = ref([{key: 'created_at', order: 'desc'}]);
const rows = ref([]), total = ref(0), totalBytes = ref(0), loading = ref(false), paused = ref(false), error = ref(''), warning = ref(''), updated = ref(''), loadMs = ref(0);
const selected = ref([]), detail = ref(null), detailSrc = ref('packets'), detailBusy = ref(false), settings = ref(false), fingerprint = ref('');
let timer, debounce, request, detailRequest, generation = 0, detailGeneration = 0, inFlight = false;

const parsed = computed(() => parseQuery(query.value));
const source = computed(() => parsed.value.source || t.source);
const serverPaged = computed(() => source.value === 'packets');
const sourceInfo = computed(() => SOURCES.find(item => item.value === source.value));
const tokens = computed(() => keyedTokens(query.value));
const TYPE_COLOR = {packets: 'secondary', mitm: 'primary', flows: 'info', http: 'warning'};
const SERVER_SORTABLE = ['created_at', 'protocol', 'source', 'destination', 'length'];
const ALL_COLUMNS = [
  {title: 'Time', key: 'created_at', width: 124}, {title: 'Type', key: 'kind', width: 84}, {title: 'Protocol', key: 'protocol', width: 108},
  {title: 'Host', key: 'host', width: 190}, {title: 'Source', key: 'source', width: 170}, {title: 'Destination', key: 'destination', width: 200}, {title: 'Size', key: 'length', width: 92, align: 'end'},
  {title: 'Status', key: 'status', width: 88}, {title: 'State', key: 'state', width: 130}, {title: 'Info', key: 'summary', sortable: false},
];
const headers = computed(() => ALL_COLUMNS.filter(column => t.columns.includes(column.key)).map(column => ({...column, sortable: column.sortable === false ? false : !serverPaged.value || SERVER_SORTABLE.includes(column.key)})));
const selectedRows = computed(() => selected.value.length ? rows.value.filter(row => selected.value.includes(row.uid)) : rows.value);
const detailIndex = computed(() => selectedRows.value.findIndex(row => row.uid === detail.value?.uid));
const canPrev = computed(() => !detailBusy.value && (detailIndex.value > 0 || !selected.value.length && page.value > 1));
const canNext = computed(() => !detailBusy.value && (detailIndex.value >= 0 && detailIndex.value < selectedRows.value.length - 1 || !selected.value.length && page.value * t.pageSize < total.value));

const counts = computed(() => live.inspection?.coverage?.counts || {});
const CARDS = [
  {id: 'matching', title: 'Matching', value: () => total.value.toLocaleString(), sub: () => bytes(totalBytes.value), query: '', color: 'primary'},
  {id: 'stored', title: 'Packets stored', value: () => (live.packets?.total ?? 0).toLocaleString(), sub: () => bytes(live.packets?.totalBytes), query: 'in:packets', color: 'secondary'},
  {id: 'decrypted', title: 'Decrypted TLS', value: () => (counts.value.tlsDecrypted ?? 0).toLocaleString(), sub: () => 'MITM opened', query: 'in:mitm state:decrypted', color: 'success'},
  {id: 'encrypted', title: 'Encrypted pass-through', value: () => (counts.value.tlsEncrypted ?? 0).toLocaleString(), sub: () => 'scope / bypass / TLS 1.2', query: 'in:flows state:encrypted', color: 'info'},
  {id: 'failed', title: 'Failed', value: () => (counts.value.failed ?? 0).toLocaleString(), sub: () => 'connect / TLS errors', query: 'in:flows state:failed', color: 'error'},
  {id: 'rawTcp', title: 'Raw TCP', value: () => (counts.value.rawTcp ?? 0).toLocaleString(), sub: () => 'not TLS', query: 'in:flows', color: 'warning'},
];
const QUICK = [
  ['DNS', 'proto', 'dns'], ['TLS', 'proto', 'tls'], ['TCP', 'proto', 'tcp'], ['ICMP', 'proto', 'icmp'], ['Opened', 'state', 'opened'], ['Failed', 'state', 'failed'],
  ['HTTP ≥ 400', 'status', '>=400'], ['Last 15 min', 'last', '15m'], ['Last hour', 'last', '1h'], ['Last 24 h', 'last', '24h'],
];
const SYNTAX = [['proto:dns,tls', 'protocol or HTTP method'], ['ip:10.77.0.2', 'either address'], ['src:/dst:', 'exact source / destination IP'], ['port:443', 'either port'],
  ['host:example.com', 'domain or URL part'], ['size:>500  size:100-900', 'bytes (max 65535)'], ['status:404  status:>=400  status:5xx', 'HTTP status'],
  ['state:opened|decrypted|encrypted|failed|success', 'inspection outcome'], ['last:15m  last:2h  last:1d', 'time window'], ['in:packets|mitm|flows|http', 'one source'], ['-proto:dns  -ip:1.2.3.4  -port:53  -host:x.com  -status:5xx  -word', 'exclude (prefix with a minus)'], ['any other word', 'free text search']];

const tone = value => /dns|get|success|decrypted/i.test(value || '') ? 'success' : /tls|encrypted/i.test(value || '') ? 'secondary' : /error|fail|4\d\d|5\d\d/i.test(value || '') ? 'error' : 'primary';
const rowProps = ({item}) => ({class: ['v4h-row', 'type-' + item.src, {'selected-record': detail.value?.uid === item.uid}], tabindex: 0, 'aria-label': 'Inspect record ' + item.id, onKeydown: event => { if (event.key === 'Enter') inspect(item); }});

// Packets are paged by the server over all of SQLite; every other source is a bounded retained sample filtered here.
async function fetchPart(name, filters, signal) {
  if (name === 'packets') {
    const data = await api('/api/packets?' + packetParams(filters, 1, 200, [{key: 'created_at', order: 'desc'}]), undefined, signal);
    return {rows: data.rows.map(row => normalize(row, 'packets')), message: data.message};
  }
  const data = await api('/api/' + {mitm: 'mitm-requests', flows: 'flows', http: 'requests'}[name], undefined, signal);
  return {rows: filterRows(data.rows.map(row => normalize(row, name)), filters)};
}
async function load({quiet = false} = {}) {
  if (document.hidden) return;
  const started = performance.now(), current = ++generation, filters = parsed.value.filters;
  request?.abort(); request = new AbortController(); inFlight = true; loading.value = !quiet; error.value = warning.value = '';
  try {
    let visible, count, size;
    if (serverPaged.value) {
      if (filters.status || filters.state !== 'all') {
        rows.value = []; total.value = totalBytes.value = 0; fingerprint.value = '';
        warning.value = 'Raw packets have no HTTP status or TLS inspection outcome. Select MITM HTTP, TCP / TLS or Recent mix for these filters.';
        return;
      }
      const data = await api('/api/packets?' + packetParams(filters, page.value, t.pageSize, sort.value), undefined, request.signal);
      if (typeof data.total !== 'number') throw new Error('Restart the panel once to load the updated history/filter API.');
      if (current !== generation) return;
      visible = data.rows.map(row => normalize(row, 'packets')); count = data.total; size = data.totalBytes || 0;
      warning.value = data.message || '';
    } else {
      const names = source.value === 'all' ? ['packets', 'mitm', 'flows', 'http'] : [source.value];
      // Outcome filters do not exist for raw packets; leaving them in would show unrelated rows.
      const wanted = names.filter(name => name !== 'packets' || source.value !== 'all' || !(filters.status || filters.state !== 'all'));
      const results = await Promise.allSettled(wanted.map(name => fetchPart(name, filters, request.signal)));
      if (current !== generation) return;
      const failed = results.filter(result => result.status === 'rejected' && result.reason?.name !== 'AbortError');
      if (failed.length === results.length && failed.length) throw failed[0].reason;
      if (failed.length) warning.value = `${failed.length} source(s) unavailable: ${failed.map(result => result.reason.message).join('; ')}`;
      const merged = sortRows(results.flatMap(result => result.status === 'fulfilled' ? result.value.rows : []), sort.value);
      count = merged.length; size = merged.reduce((sum, row) => sum + row.length, 0);
      visible = merged.slice((page.value - 1) * t.pageSize, page.value * t.pageSize);
      warning.value ||= results.map(result => result.status === 'fulfilled' && result.value.message).find(Boolean) || '';
    }
    const print = source.value + JSON.stringify(visible);
    if (print !== fingerprint.value) { rows.value = visible; fingerprint.value = print; }
    total.value = count; totalBytes.value = size;
    if (page.value > 1 && count && !visible.length) { page.value = Math.ceil(count / t.pageSize); return; }
    updated.value = new Date().toLocaleTimeString(); loadMs.value = Math.round(performance.now() - started);
    const kept = selected.value.filter(uid => rows.value.some(row => row.uid === uid));
    if (kept.length !== selected.value.length) selected.value = kept;
  } catch (failure) {
    if (failure.name !== 'AbortError' && current === generation) { error.value = failure.message; rows.value = []; total.value = totalBytes.value = 0; fingerprint.value = ''; }
  } finally { if (current === generation) { loading.value = false; inFlight = false; } }
}
async function inspect(row) {
  paused.value = true;
  const current = ++detailGeneration;
  detailRequest?.abort(); detailRequest = new AbortController(); detailBusy.value = true; detail.value = null; detailSrc.value = row.src;
  try {
    const data = await api(`/api/${{packets: 'packets', http: 'requests', mitm: 'mitm-requests', flows: 'flows'}[row.src]}/${row.id}`, undefined, detailRequest.signal);
    if (current === detailGeneration) { detail.value = {...data, uid: row.uid}; await nextTick(); }
  } catch (failure) { if (failure.name !== 'AbortError') error.value = failure.message; }
  finally { if (current === detailGeneration) detailBusy.value = false; }
}
function closeDetail() { ++detailGeneration; detailRequest?.abort(); detail.value = null; detailBusy.value = false; }
async function step(delta) {
  const index = detailIndex.value + delta;
  if (index >= 0 && index < selectedRows.value.length) return inspect(selectedRows.value[index]);
  if (selected.value.length || delta < 0 && page.value <= 1 || delta > 0 && page.value * t.pageSize >= total.value) return;
  page.value += delta;
  await nextTick(); clearTimeout(debounce); await load();
  const target = delta > 0 ? rows.value[0] : rows.value.at(-1);
  if (target) await inspect(target);
}

// The query text is the single source of truth; controls rewrite it.
const setQuery = text => { query.value = text; };
const quickOn = ([, key, value]) => hasToken(query.value, key, value);
const quick = ([, key, value]) => setQuery(toggleToken(query.value, key, value));
function pickSource(value) { setQuery(setToken(query.value, 'in', '')); t.source = value; }
function drill(item, side) {
  if (item.src === 'packets') setQuery(setToken(query.value, 'ip', side === 'source' ? item.src_ip : item.dst_ip));
  else if (side === 'destination' && item.destination !== '—') setQuery(setToken(query.value, 'host', item.destination));
  else if (item.client) setQuery(setToken(query.value, 'ip', item.client));
}
const applyCard = card => { if (card.source) t.source = card.source; setQuery(card.query); };
function toggleColumn(key) { t.columns = t.columns.includes(key) ? t.columns.length > 1 ? t.columns.filter(column => column !== key) : t.columns : [...t.columns, key]; }
function toggleCard(id) { t.cards = t.cards.includes(id) ? t.cards.filter(card => card !== id) : [...t.cards, id]; }

function save(content, format, name) {
  const url = URL.createObjectURL(new Blob([content], {type: format === 'csv' ? 'text/csv;charset=utf-8' : 'application/json'}));
  const link = document.createElement('a'); link.href = url; link.download = `${name}.${format}`; link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
const exportRows = format => save(format === 'csv' ? csv(selectedRows.value) : JSON.stringify({source: source.value, query: query.value, exportedAt: new Date().toISOString(), scope: 'current page metadata', rows: selectedRows.value}, null, 2), format, `traffic-${source.value}-${Date.now()}`);
const downloadRecord = () => save(JSON.stringify({source: detailSrc.value, note: 'Retained data only; absent bytes cannot be recovered from history.', record: detail.value}, null, 2), 'json', `record-${detailSrc.value}-${detail.value.id}`);

function schedule() { clearInterval(timer); if (t.refreshMs) timer = setInterval(() => { if (!document.hidden && !paused.value && !inFlight) load({quiet: true}); }, t.refreshMs); }
function keydown(event) {
  if (!detail.value || /INPUT|TEXTAREA|SELECT/.test(event.target.tagName) || event.target.closest('[role="combobox"]')) return;
  if (event.key === 'Escape') closeDetail();
  else if (event.altKey && ['ArrowLeft', 'ArrowRight'].includes(event.key)) { event.preventDefault(); const delta = event.key === 'ArrowLeft' ? -1 : 1; if (delta < 0 ? canPrev.value : canNext.value) step(delta); }
}
function consume() {
  const wanted = trafficRequest.value;
  if (!wanted) return;
  trafficRequest.value = null; t.source = wanted.source; setQuery(wanted.query);
}
watch(query, text => { t.query = text; closeDetail(); page.value = 1; selected.value = []; clearTimeout(debounce); debounce = setTimeout(load, 220); });
watch(source, () => { closeDetail(); rows.value = []; fingerprint.value = ''; selected.value = []; page.value = 1; clearTimeout(debounce); debounce = setTimeout(load, 30); });
watch([page, () => t.pageSize, sort], () => { clearTimeout(debounce); debounce = setTimeout(load, 30); }, {deep: true});
watch(() => t.pageSize, () => { page.value = 1; });
watch(() => t.refreshMs, schedule);
watch(trafficRequest, consume);
onMounted(() => { consume(); schedule(); load(); window.addEventListener('keydown', keydown); document.addEventListener('visibilitychange', visibility); });
function visibility() { if (!document.hidden && !paused.value) load({quiet: true}); }
onUnmounted(() => { clearInterval(timer); clearTimeout(debounce); request?.abort(); detailRequest?.abort(); window.removeEventListener('keydown', keydown); document.removeEventListener('visibilitychange', visibility); });
</script>

<template>
  <div class="v4h-traffic">
    <div v-if="t.cards.length" class="v4h-cards">
      <button v-for="card in CARDS.filter(item => t.cards.includes(item.id))" :key="card.id" type="button" class="v4h-stat" :class="'tone-' + card.color" @click="applyCard(card)">
        <span class="v4h-stat-title">{{ card.title }}</span><strong>{{ card.value() }}</strong><span class="v4h-muted">{{ card.sub() }}</span>
      </button>
    </div>

    <div class="v4h-toolbar">
      <v-text-field v-model="query" class="v4h-query" placeholder='Search or query: proto:dns ip:10.77.0.2 port:443 host:example.com size:>500 state:failed last:15m' :prepend-inner-icon="mdiMagnify" clearable hide-details spellcheck="false" aria-label="Traffic query" @keyup.enter="() => { clearTimeout(debounce); load(); }" />
      <v-menu :close-on-content-click="false" location="bottom end">
        <template #activator="{props}"><v-btn v-bind="props" icon variant="text" aria-label="Query syntax"><v-icon :icon="mdiHelpCircleOutline" /></v-btn></template>
        <v-card class="v4h-syntax" title="Query syntax"><v-card-text><dl class="v4h-kv"><template v-for="[token, hint] in SYNTAX" :key="token"><dt class="v4h-mono">{{ token }}</dt><dd>{{ hint }}</dd></template></dl><p class="v4h-muted">Tokens combine with AND. Click cells, cards and quick filters to write them for you.</p></v-card-text></v-card>
      </v-menu>
      <v-btn-toggle :model-value="source" mandatory density="compact" variant="outlined" divided color="primary" aria-label="Traffic source" @update:model-value="pickSource"><v-btn v-for="item in SOURCES" :key="item.value" :value="item.value" size="small">{{ item.title }}</v-btn></v-btn-toggle>
      <v-btn :prepend-icon="paused ? mdiPlay : mdiPause" :color="paused ? 'warning' : undefined" @click="paused = !paused">{{ paused ? 'Resume' : 'Pause' }}</v-btn>
      <v-btn icon variant="text" :loading="loading" aria-label="Refresh" @click="load"><v-icon :icon="mdiRefresh" /></v-btn>
      <v-menu :close-on-content-click="false">
        <template #activator="{props}"><v-btn v-bind="props" icon variant="text" aria-label="Columns"><v-icon :icon="mdiTableColumn" /></v-btn></template>
        <v-list density="compact"><v-list-item v-for="column in ALL_COLUMNS" :key="column.key" :title="column.title" @click="toggleColumn(column.key)"><template #prepend><v-checkbox-btn :model-value="t.columns.includes(column.key)" :aria-label="column.title + ' column'" /></template></v-list-item></v-list>
      </v-menu>
      <v-menu><template #activator="{props}"><v-btn v-bind="props" icon variant="text" :disabled="!selectedRows.length" aria-label="Export"><v-icon :icon="mdiDownload" /></v-btn></template>
        <v-list density="compact"><v-list-item :title="`Export ${selected.length ? selected.length + ' selected' : 'page'} · JSON`" @click="exportRows('json')" /><v-list-item :title="`Export ${selected.length ? selected.length + ' selected' : 'page'} · CSV`" @click="exportRows('csv')" /></v-list></v-menu>
      <v-btn color="primary" :prepend-icon="mdiTune" @click="settings = true">Configure</v-btn>
    </div>

    <div class="v4h-chips v4h-quick" role="group" aria-label="Quick filters">
      <v-btn v-if="source === 'all'" size="x-small" variant="outlined" @click="pickSource('packets')">Full packet history</v-btn>
      <v-chip v-for="item in QUICK" :key="item[0]" size="small" :variant="quickOn(item) ? 'flat' : 'tonal'" :color="quickOn(item) ? 'primary' : undefined" @click="quick(item)">{{ item[0] }}</v-chip>
      <v-chip v-for="token in tokens" :key="token.raw" size="small" closable color="primary" variant="outlined" @click:close="setQuery(removeToken(query, token.raw))">{{ token.neg ? 'not ' : '' }}{{ token.key }}: {{ token.value }}</v-chip>
      <v-btn v-if="query" size="x-small" variant="text" @click="setQuery('')">Clear</v-btn>
    </div>
    <v-alert v-for="issue in parsed.issues" :key="issue" type="warning" variant="tonal" density="compact" class="v4h-issue">{{ issue }}</v-alert>
    <v-alert v-if="error" type="error" variant="tonal" density="compact" class="v4h-issue" role="alert">{{ error }}</v-alert>
    <v-alert v-else-if="warning" type="info" variant="tonal" density="compact" class="v4h-issue">{{ warning }}</v-alert>

    <div class="v4h-resultbar"><span class="v4h-live" :class="{paused}"></span><strong>{{ total.toLocaleString() }}</strong> records<span class="v4h-sep">/</span><strong>{{ bytes(totalBytes) }}</strong>
      <span class="v4h-muted">{{ sourceInfo.hint }} {{ updated ? `Updated ${updated} · ${loadMs} ms` : '' }}{{ paused ? ' · paused (capture continues)' : '' }}</span></div>

    <div class="v4h-split" :class="{'with-detail': detail || detailBusy, wide: t.wide && (detail || detailBusy)}">
      <div class="v4h-tablewrap">
        <v-data-table-server v-model="selected" v-model:page="page" v-model:items-per-page="t.pageSize" v-model:sort-by="sort" :headers="headers" :items="rows" :items-length="total" :loading="loading"
          :items-per-page-options="[25, 50, 100, 200]" :density="t.density" show-select select-strategy="page" item-value="uid" hover fixed-header height="calc(100vh - 360px)" :row-props="rowProps" @click:row="(_event, {item}) => inspect(item)">
          <template #item.created_at="{item}"><span class="v4h-time" :title="item.dateLabel">{{ item.clock }}</span><span class="v4h-day">{{ item.day }}</span></template>
          <template #item.kind="{item}"><v-chip size="x-small" :color="TYPE_COLOR[item.src]" variant="flat">{{ item.kind }}</v-chip></template>
          <template #item.protocol="{item}"><v-chip size="x-small" variant="tonal" :color="tone(item.protocol)">{{ item.protocol?.toUpperCase() }}</v-chip></template>
          <template #item.host="{item}"><span class="v4h-mono" :title="item.host">{{ item.host || '—' }}</span></template>
          <template #item.source="{item}"><button type="button" class="v4h-link v4h-mono" :title="'Filter ' + item.source" @click.stop="drill(item, 'source')">{{ item.source }}</button></template>
          <template #item.destination="{item}"><button type="button" class="v4h-link v4h-mono" :title="'Filter ' + item.destination" @click.stop="drill(item, 'destination')">{{ item.destination }}</button></template>
          <template #item.length="{item}"><span class="v4h-mono">{{ bytes(item.length) }}</span></template>
          <template #item.status="{item}"><v-chip v-if="item.status" size="x-small" variant="tonal" :color="item.status >= 400 ? 'error' : 'success'">{{ item.status }}</v-chip><span v-else class="v4h-muted">—</span></template>
          <template #item.state="{item}"><v-chip v-if="item.state" size="x-small" variant="tonal" :color="tone(item.state)">{{ item.state }}</v-chip><span v-else class="v4h-muted">—</span></template>
          <template #item.summary="{item}"><span class="v4h-summary" :title="item.summary">{{ item.summary }}</span></template>
          <template #no-data><div class="v4h-empty"><strong>{{ query ? 'No traffic matches this query.' : 'No traffic records yet.' }}</strong><p>Start the listener on the map and connect a client. Raw packets appear as soon as capture writes them; decoded HTTP needs the MITM scope.</p><v-btn v-if="query" size="small" @click="setQuery('')">Clear query</v-btn></div></template>
        </v-data-table-server>
      </div>
      <RecordDetail v-if="detail || detailBusy" :record="detail" :busy="detailBusy" :src="detailSrc" :wide="t.wide" :can-prev="canPrev" :can-next="canNext"
        :position="`${selected.length ? 'Selection' : 'Page ' + page} · ${Math.max(0, detailIndex + 1)} / ${selectedRows.length}`" @close="closeDetail" @step="step" @wide="t.wide = !t.wide" @download="downloadRecord" />
    </div>

    <v-navigation-drawer v-model="settings" location="right" temporary width="520" class="v4h-side">
      <div class="v4h-drawer">
        <header class="v4h-drawer-head"><div class="v4h-grow"><h2>Configure traffic</h2><div class="v4h-muted">Table settings stay in this browser · server settings apply immediately</div></div><v-btn variant="text" @click="settings = false">Close</v-btn></header>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Table</h3></div>
          <div class="v4h-fields v4h-row2">
            <v-select v-model="t.density" label="Row density" :items="[{title: 'Compact', value: 'compact'}, {title: 'Default', value: 'default'}, {title: 'Comfortable', value: 'comfortable'}]" />
            <v-select v-model="t.pageSize" label="Rows per page" :items="[25, 50, 100, 200]" />
            <v-select v-model="t.refreshMs" label="Live refresh" :items="[{title: 'Off', value: 0}, {title: '1 s', value: 1000}, {title: '2.5 s', value: 2500}, {title: '5 s', value: 5000}, {title: '10 s', value: 10000}]" />
            <v-select v-model="t.source" label="Default source" :items="SOURCES.map(item => ({title: item.title, value: item.value}))" />
          </div>
          <v-switch v-model="t.wide" label="Detail takes the full width" color="primary" inset hide-details />
        </section>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Columns</h3></div>
          <div class="v4h-chips v4h-wrap"><v-chip v-for="column in ALL_COLUMNS" :key="column.key" :variant="t.columns.includes(column.key) ? 'flat' : 'tonal'" :color="t.columns.includes(column.key) ? 'primary' : undefined" @click="toggleColumn(column.key)">{{ column.title }}</v-chip></div></section>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Summary cards</h3></div>
          <div class="v4h-chips v4h-wrap"><v-chip v-for="card in CARDS" :key="card.id" :variant="t.cards.includes(card.id) ? 'flat' : 'tonal'" :color="t.cards.includes(card.id) ? 'primary' : undefined" @click="toggleCard(card.id)">{{ card.title }}</v-chip></div></section>
        <OpenAllPanel />
        <ConfigForm group="mitm" :fields="['domains', 'all_domains', 'bypass_domains', 'all_tcp', 'retain_bodies', 'body_limit', 'record_limit']" title="What gets opened (MITM scope & retention)" />
        <ConfigForm group="web" :fields="['request_limit', 'body_limit', 'packets_quota_mb']" title="Proxy retention & packet database" />
        <div class="v4h-actions"><v-btn variant="text" @click="resetPrefs('traffic'); query = ''">Reset table preferences</v-btn></div>
      </div>
    </v-navigation-drawer>
  </div>
</template>
