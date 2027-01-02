<script setup>
import { computed, ref, watch } from 'vue';
import { ago, percent, plural } from './charts.js';
import { openNode, openTraffic, prefs } from './store.js';
import { pace, paused, useViews } from './views.js';
import DataGrid from './DataGrid.vue';
import FindingsPanel from './FindingsPanel.vue';
import FlowChart from './FlowChart.vue';
import ShareBars from './ShareBars.vue';
import StatTiles from './StatTiles.vue';
import ViewBar from './ViewBar.vue';

const TABS = [{value: 'overview', title: 'Overview'}, {value: 'sites', title: 'Sites'}, {value: 'programs', title: 'Programs'}];
const tab = ref('overview'), search = ref(''), wanted = ref('');
const {data, state, load} = useViews({tls: query => '/api/views/tls?' + query({search: wanted.value}), traffic: query => tab.value === 'overview' && '/api/views/traffic?' + query({protocol: 'tls,quic'})});
let debounce;
watch(search, text => { clearTimeout(debounce); debounce = setTimeout(() => { wanted.value = (text || '').trim(); load(true); }, 300); });
watch(tab, value => { if (value === 'overview') load(true); });
const seen = computed(() => data.tls?.available ? data.tls : null);
const tiles = computed(() => {
  const versions = seen.value?.versions || [], count = name => versions.find(item => item.name === name)?.count || 0, all = versions.reduce((sum, item) => sum + item.count, 0), old = all - count('TLS 1.3') - count('TLS 1.2') - count('QUIC') - count('TLS');
  const inspection = seen.value?.inspection || {};
  return [
    {title: 'Connections', value: all.toLocaleString(), note: plural(seen.value?.sitesTotal, 'site')}, {title: 'TLS 1.3 or QUIC', value: percent(count('TLS 1.3') + count('QUIC'), all), note: 'the newest that the device offers', tone: 'success'},
    {title: 'Withdrawn versions', value: old.toLocaleString(), note: 'TLS 1.1 or older', tone: old ? 'error' : 'success'}, {title: 'Inspected', value: (inspection.decrypted || 0).toLocaleString(), note: `${inspection.encrypted || 0} passed encrypted, ${(inspection.failed || 0) + (inspection['refused by the device'] || 0)} failed`, tone: 'secondary'},
  ];
});
const SITES = [{title: 'Site', key: 'name'}, {title: 'TLS', key: 'hellos', end: true, mono: true}, {title: 'QUIC', key: 'quic', end: true, mono: true}, {title: 'Offers up to', key: 'versions', sort: false}, {title: 'Speaks', key: 'alpn', sort: false}, {title: 'Devices', key: 'devices', sort: false}, {title: 'Inspection', key: 'inspection'}, {title: 'Last', key: 'last', end: true}];
const PROGRAMS = [{title: 'Fingerprint (JA4)', key: 'ja4', mono: true}, {title: 'Connections', key: 'hellos', end: true, mono: true}, {title: 'Devices', key: 'devices', sort: false}, {title: 'Goes to', key: 'sites', sort: false}, {title: 'Last', key: 'last', end: true}];
const TONE = {decrypted: 'success', encrypted: 'info', failed: 'error', 'refused by the device': 'warning'};
const isOld = name => /SSL|1\.[01]$/.test(name);
</script>

<template>
  <div class="v4h-traffic">
    <ViewBar v-model:tab="tab" v-model:search="search" title="TLS and QUIC" about="Encrypted connections: where they go, how well they are protected and which programs open them" :tabs="TABS" search-label="Filter by site" :busy="state.busy" :error="state.error" @refresh="load()" />
    <template v-if="tab === 'overview'">
      <StatTiles :tiles="tiles" />
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Encrypted traffic by destination</h3></div><FlowChart :data="data.traffic?.available ? data.traffic : null" :lines="data.traffic?.series?.destination" dimension="destination" :poll-ms="pace(prefs.views.seconds)" :paused="paused" :height="250" label="Encrypted traffic over time" /></section>
      <div class="v4h-columns three">
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Versions offered</h3></div><ShareBars :rows="seen?.versions" /></section><section class="v4h-card-box"><div class="v4h-panel-head"><h3>Protocols inside</h3></div><ShareBars :rows="seen?.alpn" /></section>
        <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Inspection</h3><v-btn size="x-small" variant="text" @click="openNode('05')">Choose domains</v-btn></div><ShareBars :rows="Object.entries(seen?.inspection || {}).map(([name, count]) => ({name, count}))" empty="No inspected connections in this window." /></section>
      </div>
      <FindingsPanel :findings="(data.traffic?.findings || [])" :seconds="prefs.views.seconds" clean="Every device offers a current version." />
    </template>
    <section v-else-if="tab === 'sites'" class="v4h-card-box"><div class="v4h-panel-head"><h3>Sites</h3><span class="v4h-muted">click one for its packets</span></div>
      <DataGrid :columns="SITES" :rows="seen?.sites" :page="50" label="TLS sites" clickable empty="No connections started in this window." @open="row => openTraffic('packets', `host:${row.name} proto:tls,quic`)">
        <template #name="{row}"><strong>{{ row.name }}</strong></template><template #versions="{row}"><v-chip v-for="name in row.versions" :key="name" size="x-small" :color="isOld(name) ? 'error' : undefined">{{ name }}</v-chip></template><template #alpn="{row}"><span class="v4h-mono">{{ row.alpn.join(', ') || '—' }}</span></template><template #devices="{row}">{{ row.devices.join(', ') }}</template>
        <template #inspection="{row}"><v-chip size="x-small" variant="tonal" :color="TONE[row.inspection]">{{ row.inspection }}</v-chip></template><template #last="{row}">{{ ago(row.last, seen.now) }}</template>
      </DataGrid></section>
    <section v-else class="v4h-card-box"><div class="v4h-panel-head"><h3>Programs</h3><span class="v4h-muted">the same program has the same fingerprint; one seen on a single device deserves a look</span></div>
      <DataGrid :columns="PROGRAMS" :rows="seen?.programs" :page="50" label="TLS fingerprints" empty="No connections started in this window."><template #devices="{row}">{{ row.devices.join(', ') }}</template><template #sites="{row}"><span class="v4h-answer">{{ row.sites.slice(0, 4).join(', ') }}{{ row.sitesTotal > 4 ? ` and ${row.sitesTotal - 4} more` : '' }}</span></template><template #last="{row}">{{ ago(row.last, seen.now) }}</template></DataGrid></section>
  </div>
</template>
