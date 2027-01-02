<script setup>
import { computed, ref, watch } from 'vue';
import { bytes } from './model.js';
import { ago, plural } from './charts.js';
import { openTraffic, prefs, view } from './store.js';
import { pace, paused, useViews } from './views.js';
import DataGrid from './DataGrid.vue';
import FindingsPanel from './FindingsPanel.vue';
import FlowChart from './FlowChart.vue';
import ShareBars from './ShareBars.vue';
import StatTiles from './StatTiles.vue';
import ViewBar from './ViewBar.vue';

// What each protocol is for, and which view knows more about it.
const ABOUT = {
  tcp: 'Connections whose content no decoder recognised', udp: 'Datagrams whose content no decoder recognised', icmp: 'Ping and network errors', icmp6: 'Ping and network errors of IPv6', dns: 'Names', http: 'Pages without encryption', tls: 'Encrypted connections', quic: 'HTTP/3',
  ssh: 'Remote terminals; the text is the program of each side', ntp: 'Clocks', mdns: 'Services that devices announce nearby', llmnr: 'Names of Windows computers nearby', nbns: 'Old names of Windows computers', smb: 'Windows shared files', stun: 'Calls and games finding their way out', sip: 'Calls', mqtt: 'Sensors and home automation',
  redis: 'A database', ldap: 'Company directories', kerberos: 'Company sign-in', snmp: 'Network devices', syslog: 'Logs', tftp: 'Files without a password', radius: 'Network sign-in', dhcp: 'Addresses for new devices', wireguard: 'Another VPN', isakmp: 'An IPsec VPN', modbus: 'Industrial machines', dnp3: 'Electric and water networks',
  ftp: 'Files', smtp: 'Outgoing mail', imap: 'Mail', pop3: 'Mail', irc: 'Chat', ssdp: 'Devices announcing themselves nearby', bgp: 'Internet routes', vxlan: 'Networks inside networks',
};
const OWN = {dns: ['dns', 'DNS'], http: ['http', 'HTTP'], tls: ['tls', 'TLS'], quic: ['tls', 'TLS']};
const chosen = ref(''), search = ref(''), wanted = ref('');
const {data, state, load} = useViews({
  all: query => '/api/views/traffic?' + query(), one: query => chosen.value && '/api/views/traffic?' + query({protocol: chosen.value}), messages: query => '/api/views/messages?' + query({protocol: chosen.value, search: wanted.value}),
});
let debounce;
watch(search, text => { clearTimeout(debounce); debounce = setTimeout(() => { wanted.value = (text || '').trim(); load(true); }, 300); });
const all = computed(() => data.all?.available ? data.all : null), one = computed(() => !chosen.value ? all.value : data.one?.available ? data.one : null);
function choose(name) { chosen.value = chosen.value === name ? '' : name; delete data.one; delete data.messages; load(true); }
const row = computed(() => all.value?.protocols.find(item => item.name === chosen.value));
const tiles = computed(() => { const now = row.value || one.value?.totals || {}; return [{title: 'Received', value: bytes(now.down), note: 'by devices'}, {title: 'Sent', value: bytes(now.up), note: 'by devices'}, {title: 'Packets', value: (now.packets || 0).toLocaleString(), note: now.last && all.value ? ago(now.last, all.value.now) : ''}, {title: 'Devices', value: (one.value?.devices.length || 0).toLocaleString(), note: plural(now.destinations, 'destination'), tone: 'secondary'}]; });
const LATEST = [{title: 'Time', key: 'at', mono: true}, {title: 'Protocol', key: 'protocol', mono: true}, {title: 'Device', key: 'deviceName'}, {title: '', key: 'sent', sort: false}, {title: 'Other side', key: 'remote'}, {title: 'What it says', key: 'summary'}, {title: 'Size', key: 'length', end: true, mono: true}];
const LINKS = [{title: 'Device', key: 'deviceName'}, {title: 'Destination', key: 'destination'}, {title: 'Port', key: 'port', end: true, mono: true}, {title: 'Received', key: 'down', end: true, mono: true}, {title: 'Sent', key: 'up', end: true, mono: true}];
</script>

<template>
  <div class="v4h-traffic">
    <ViewBar v-model:search="search" title="Protocols" about="Everything that the decoders recognise. Choose one to see its traffic, its messages and its risks" search-label="Filter messages" :busy="state.busy" :error="state.error" @refresh="load()" />
    <div class="v4h-protocols" role="group" aria-label="Protocols">
      <button v-for="item in all?.protocols || []" :key="item.name" type="button" :class="{chosen: chosen === item.name}" :aria-pressed="chosen === item.name" @click="choose(item.name)"><strong>{{ item.name.toUpperCase() }}</strong><span>{{ bytes(item.up + item.down) }}</span><small>{{ ABOUT[item.name] || 'Seen in the capture' }}</small></button>
      <div v-if="all && !all.protocols.length" class="v4h-muted v4h-pad">No traffic in this window.</div>
    </div>
    <StatTiles :tiles="tiles" />
    <section class="v4h-card-box"><div class="v4h-panel-head"><h3>{{ chosen ? chosen.toUpperCase() + ' by device' : 'Traffic by protocol' }}</h3><v-btn v-if="OWN[chosen]" size="x-small" variant="text" @click="view = OWN[chosen][0]">Open the {{ OWN[chosen][1] }} view</v-btn></div>
      <FlowChart :data="one" :lines="one?.series?.[chosen ? 'device' : 'protocol']" :dimension="chosen ? 'device' : 'protocol'" :poll-ms="pace(prefs.views.seconds)" :paused="paused" :height="240" label="Traffic over time" /></section>
    <div class="v4h-columns">
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>What they say most</h3></div><ShareBars :rows="(data.messages?.messages || []).slice(0, 12)" empty="These packets carry no message that a decoder reads." /></section>
      <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Conversations</h3></div><DataGrid :columns="LINKS" :rows="one?.links" :page="10" label="Conversations" clickable @open="link => openTraffic('packets', `ip:${link.ip} proto:${link.protocol}`)"><template #destination="{row: link}"><strong>{{ link.destination }}</strong></template><template #port="{row: link}">{{ link.port || '—' }}</template><template #down="{row: link}">{{ bytes(link.down) }}</template><template #up="{row: link}">{{ bytes(link.up) }}</template></DataGrid></section>
    </div>
    <FindingsPanel :findings="one?.findings" :seconds="prefs.views.seconds" :clean="chosen ? `Nothing to warn about in the ${chosen.toUpperCase()} of this window.` : undefined" />
    <section class="v4h-card-box"><div class="v4h-panel-head"><h3>Latest packets</h3><v-btn size="x-small" variant="text" @click="openTraffic('packets', chosen ? `proto:${chosen}` : '')">All in Traffic</v-btn></div>
      <DataGrid :columns="LATEST" :rows="data.messages?.latest" label="Latest packets" :row-key="item => item.id"><template #at="{row: item}">{{ new Date(item.at * 1000).toLocaleTimeString(undefined, {hour12: false}) }}</template><template #sent="{row: item}"><span :title="item.sent ? 'sent by the device' : 'received by the device'">{{ item.sent ? '→' : '←' }}</span></template><template #remote="{row: item}">{{ item.name || item.remote }}<span class="v4h-muted v4h-mono">{{ item.port ? ' :' + item.port : '' }}</span></template><template #summary="{row: item}"><span class="v4h-answer" :title="item.summary">{{ item.summary }}</span></template><template #length="{row: item}">{{ bytes(item.length) }}</template></DataGrid></section>
  </div>
</template>
