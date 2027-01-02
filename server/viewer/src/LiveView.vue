<script setup>
import { computed, ref } from 'vue';
import { bytes } from './model.js';
import { ago, plural, rate } from './charts.js';
import { openTraffic, prefs } from './store.js';
import { pace, paused, useViews } from './views.js';
import DataGrid from './DataGrid.vue';
import FindingsPanel from './FindingsPanel.vue';
import FlowChart from './FlowChart.vue';
import RibbonMap from './RibbonMap.vue';
import StatTiles from './StatTiles.vue';
import ViewBar from './ViewBar.vue';

const BY = [{value: 'device', title: 'Device'}, {value: 'destination', title: 'Destination'}, {value: 'protocol', title: 'Protocol'}];
const {data, state, load} = useViews({traffic: query => '/api/views/traffic?' + query()});
const search = ref('');
const seen = computed(() => data.traffic?.available ? data.traffic : null);
const lines = computed(() => seen.value?.series?.[prefs.views.by] || []);
const keys = computed(() => Object.fromEntries(BY.map(({value}) => [value, (seen.value?.series?.[value] || []).map(line => line.key)])));
const links = computed(() => { const text = (search.value || '').trim().toLowerCase(), all = seen.value?.links || []; return text ? all.filter(link => [link.deviceName, link.device, link.destination, link.ip, link.protocol, link.port].join(' ').toLowerCase().includes(text)) : all; });
// The speed of the last few complete points: one alone jumps too much.
const speed = side => { const now = seen.value; if (!now) return 0; const first = Math.max(0, now.slots - 6), last = now.slots - 1; let sum = 0; for (const line of now.series.device) for (let at = first; at < last; at++) sum += line[side][at] || 0; return sum * 8 / ((last - first) * now.step); };
const tiles = computed(() => {
  const totals = seen.value?.totals || {}, findings = seen.value?.findings || [], high = findings.filter(item => item.severity === 'high').length;
  return [
    {title: 'Receiving now', value: rate(speed('down')), note: `${bytes(totals.down)} in this window`, tone: 'primary'}, {title: 'Sending now', value: rate(speed('up')), note: `${bytes(totals.up)} in this window`, tone: 'primary'},
    {title: 'Devices', value: (seen.value?.devices.length || 0).toLocaleString(), note: 'with traffic', tone: 'secondary'}, {title: 'Destinations', value: (totals.destinations || 0).toLocaleString(), note: plural(totals.packets, 'packet'), tone: 'secondary'},
    {title: 'To review', value: findings.length.toLocaleString(), note: high ? `${high} of high severity` : findings.length ? 'none of high severity' : 'nothing found', tone: high ? 'error' : findings.length ? 'warning' : 'success'},
  ];
});
const COLUMNS = [{title: 'Device', key: 'deviceName'}, {title: 'Destination', key: 'destination'}, {title: 'Service', key: 'protocol'}, {title: 'Received', key: 'down', end: true, mono: true}, {title: 'Sent', key: 'up', end: true, mono: true}, {title: 'Packets', key: 'packets', end: true, mono: true}, {title: 'Last', key: 'last', end: true}];
const minutes = computed(() => Math.max(1, Math.round(prefs.views.seconds / 60)));
const open = link => openTraffic('packets', `ip:${link.ip}${link.port ? ` port:${link.port}` : ''} last:${minutes.value}m`);
function pick(ribbon) { const link = seen.value.links.find(item => item.destination === ribbon.to.key && (!ribbon.from.key || item.device === ribbon.from.key)); if (link) openTraffic('packets', `ip:${link.ip} last:${minutes.value}m`); }
</script>

<template>
  <div class="v4h-traffic">
    <ViewBar title="Live traffic" about="Who talks to what, as the capture sees it" :busy="state.busy" :error="state.error" @refresh="load()" />
    <StatTiles :tiles="tiles" />
    <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Speed by {{ prefs.views.by }}</h3>
      <v-btn-toggle v-model="prefs.views.by" mandatory density="compact" variant="outlined" divided color="primary" aria-label="Split by"><v-btn v-for="item in BY" :key="item.value" :value="item.value" size="x-small">{{ item.title }}</v-btn></v-btn-toggle></div>
      <FlowChart :data="seen" :lines="lines" :dimension="prefs.views.by" :poll-ms="pace(prefs.views.seconds)" :paused="paused" :height="300" label="Speed over time" />
      <p v-if="seen?.cutAt" class="v4h-muted">Only the newest 200,000 packets are read: this window starts {{ ago(seen.cutAt, seen.now) }}. Choose one device or a shorter window to see all of it.</p>
    </section>
    <div class="v4h-columns wide-left">
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Devices and destinations</h3><span class="v4h-muted">click a ribbon for its packets</span></div><RibbonMap :links="links" :by="prefs.views.by" :keys="keys" @pick="pick" /></section>
      <FindingsPanel :findings="seen?.findings" :seconds="prefs.views.seconds" />
    </div>
    <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Conversations</h3><v-text-field v-model="search" label="Filter devices, destinations, services" clearable class="v4h-viewsearch" spellcheck="false" /></div>
      <DataGrid :columns="COLUMNS" :rows="links" :row-key="row => [row.device, row.destination, row.port, row.protocol].join()" label="Conversations" clickable @open="open">
        <template #destination="{row}"><strong>{{ row.destination }}</strong> <span v-if="row.ip !== row.destination" class="v4h-muted v4h-mono">{{ row.ip }}</span><v-chip v-if="row.isServer" size="x-small" class="ml-1">this server</v-chip><v-chip v-if="row.isPeer" size="x-small" class="ml-1">device</v-chip></template>
        <template #protocol="{row}"><span class="v4h-mono">{{ row.protocol }}{{ row.port ? ' :' + row.port : '' }}</span></template>
        <template #down="{row}">{{ bytes(row.down) }}</template><template #up="{row}">{{ bytes(row.up) }}</template><template #packets="{row}">{{ row.packets.toLocaleString() }}</template><template #last="{row}">{{ ago(row.last, seen.now) }}</template>
      </DataGrid>
      <p v-if="seen && seen.linksTotal > seen.links.length" class="v4h-muted">The {{ seen.links.length }} largest of {{ seen.linksTotal.toLocaleString() }} conversations.</p>
    </section>
  </div>
</template>
