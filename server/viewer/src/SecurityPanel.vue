<script setup>
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue';
import { api, live, notify } from './store.js';

// Alerts, quarantines and bans of the running server; the rules themselves are edited in the security.json card.
const data = ref(null), alerts = ref([]), alertsHidden = ref(false), busy = ref(false);
const manual = reactive({peer: '', action: 'quarantine', seconds: 600, reason: ''});
const SEVERITY = {high: 'error', medium: 'warning', low: 'info'};
const when = ts => ts ? new Date(ts * 1000).toLocaleString() : '—';
const active = computed(() => data.value?.active || null);
const peers = computed(() => (live.state?.peers || []).map(peer => peer.name));
const details = alert => Object.entries(alert.details || {}).map(([key, value]) => `${key}: ${value}`).join(' · ');
const counts = computed(() => Object.entries(active.value?.counts || {}).map(([kind, count]) => `${kind} ${count}`).join(' · ') || 'none');
const dropped = computed(() => Object.entries(active.value?.dropped || {}).map(([reason, count]) => `${reason} ${count}`).join(' · ') || 'none');

async function load() {
  try { data.value = await api('/api/manage/security'); } catch (error) { notify(error.message, 'error'); }
  try { alerts.value = (await api('/api/manage/alerts?limit=50')).alerts; alertsHidden.value = false; }
  catch { alertsHidden.value = true; alerts.value = active.value?.alerts || []; } // roles without traffic access
}
async function post(path, body, question) {
  if (question && !window.confirm(question)) return;
  busy.value = true;
  try { notify((await api(path, body)).message || 'Sent.', 'success'); setTimeout(load, 3500); }
  catch (error) { notify(error.message, 'error'); }
  finally { busy.value = false; }
}
const release = peer => post('/api/manage/security/release', {peer});
const unban = ip => post('/api/manage/security/unban', {ip});
const hold = () => post(`/api/manage/security/${manual.action}`, {peer: manual.peer, seconds: Number(manual.seconds), reason: manual.reason},
  `${manual.action === 'quarantine' ? 'Quarantine' : 'Throttle'} ${manual.peer} for ${manual.seconds} s? It keeps only SSH and DNS of this server and the protected destinations.`);
let timer;
onMounted(() => { load(); timer = setInterval(() => { if (!document.hidden) load(); }, 10000); });
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Security · alerts and responses</h3><v-btn size="x-small" variant="text" @click="load">Refresh</v-btn></div>
    <v-alert v-if="!active" type="info" variant="tonal" density="compact">The VPN server is not running: rules apply when it starts.</v-alert>
    <template v-else>
      <v-alert v-if="active.error" type="error" variant="tonal" density="compact" class="mb-2">security.json was refused, the previous rules stay active: {{ active.error }}</v-alert>
      <dl class="v4h-kv">
        <dt>Rules</dt><dd class="v4h-mono">{{ active.version }} · {{ active.rateLimits }} rate limits · detection {{ active.detection ? 'on' : 'off' }}</dd>
        <dt>Automatic response</dt><dd>{{ active.response.enabled ? `${active.response.action} from ${active.response.minSeverity} severity, ${active.response.seconds} s, at most ${active.response.maxPeers} devices` : 'off (alerts only)' }}</dd>
        <dt>Alerts since start</dt><dd>{{ counts }}<span v-if="active.suppressed" class="v4h-muted"> · {{ active.suppressed }} repeated, not shown</span></dd>
        <dt>Dropped packets</dt><dd>{{ dropped }}</dd>
      </dl>

      <div class="v4h-panel-head"><h3>Held devices</h3></div>
      <p v-if="!active.holds.length" class="v4h-muted">No device is in quarantine or throttled.</p>
      <dl class="v4h-kv"><template v-for="item in active.holds" :key="item.peer">
        <dt>{{ item.peer }}</dt>
        <dd>{{ item.action }} · {{ item.reason }} · by {{ item.by }} · {{ item.secondsLeft }} s left
          <v-btn size="x-small" color="primary" :loading="busy" @click="release(item.peer)">Release</v-btn></dd>
      </template></dl>
      <template v-if="active.bans.length">
        <div class="v4h-panel-head"><h3>Banned handshake sources</h3></div>
        <dl class="v4h-kv"><template v-for="item in active.bans" :key="item.ip">
          <dt class="v4h-mono">{{ item.ip }}</dt><dd>{{ item.secondsLeft }} s left <v-btn size="x-small" :loading="busy" @click="unban(item.ip)">Unban</v-btn></dd>
        </template></dl>
      </template>

      <div class="v4h-panel-head"><h3>Hold a device by hand</h3></div>
      <div class="v4h-fields">
        <v-select v-model="manual.peer" :items="peers" label="Device" />
        <v-select v-model="manual.action" :items="['quarantine', 'throttle']" label="Action" />
        <v-text-field v-model="manual.seconds" type="number" min="30" label="Seconds" />
        <v-text-field v-model="manual.reason" label="Reason" />
      </div>
      <div class="v4h-actions"><v-btn color="warning" :disabled="!manual.peer" :loading="busy" @click="hold">Apply</v-btn></div>
    </template>

    <div class="v4h-panel-head"><h3>Latest alerts</h3></div>
    <p v-if="alertsHidden" class="v4h-muted">Your role does not see the full alert history (it names destinations); these are the newest ones of the running server.</p>
    <p v-if="!alerts.length" class="v4h-muted">No alerts.</p>
    <div v-for="alert in alerts" :key="alert.id" class="v4h-alert-line">
      <v-alert :type="SEVERITY[alert.severity] || 'info'" variant="tonal" density="compact">
        <strong>{{ alert.message }}</strong> · {{ when(alert.time) }}<span v-if="alert.action && alert.action !== 'none'"> · response: {{ alert.action }}</span>
        <div class="v4h-muted v4h-mono">{{ details(alert) }}</div>
      </v-alert>
    </div>
    <p class="v4h-muted v4h-note">Everything here is applied inside the tunnel: the host network, its firewall and this panel are never touched.
      A quarantined device still reaches SSH and DNS of this server and the protected destinations of security.json.</p>
  </section>
</template>
