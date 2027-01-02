<script setup>
import { onMounted, reactive, ref } from 'vue';
import { api, live, notify, refresh } from './store.js';

// Operations that have their own API but no settings form: one `kind` per card section.
const props = defineProps({kind: String});
const TITLES = {changes: 'Staged changes & watchdog', evidence: 'Evidence (PCAP)', snapshots: 'Configuration snapshots',
  sessions: 'Sessions & invites', audit: 'Audit log', ca: 'CA rotation'};
const data = ref(null), busy = ref(false), invite = ref(''), role = ref('analyst');
const ev = reactive({reason: '', peer: '', format: 'pcapng', redaction: 'payload', alert_id: ''});
const when = ts => ts ? new Date((typeof ts === 'number' ? ts * 1000 : Date.parse(ts))).toLocaleString() : '—';
const size = bytes => bytes >= 1048576 ? (bytes / 1048576).toFixed(1) + ' MiB' : ((bytes || 0) / 1024).toFixed(1) + ' KiB';
const PATHS = {changes: '/api/manage/changes', evidence: '/api/manage/evidence', snapshots: '/api/manage/snapshots',
  sessions: '/api/manage/sessions', audit: '/api/manage/audit?limit=100', ca: '/api/manage/ca'};

async function load() { try { data.value = await api(PATHS[props.kind]); } catch (error) { data.value = null; notify(error.message, 'error'); } }
async function post(path, body, question) {
  if (question && !window.confirm(question)) return null;
  busy.value = true;
  try { const result = await api(path, body); notify(result.message || 'Done.', 'success'); await load(); refresh('state'); return result; }
  catch (error) { notify(error.message, 'error'); return null; }
  finally { busy.value = false; }
}
const activate = id => post('/api/manage/changes/activate', {id, confirm: 'activate'}, `Activate ${id}? The watchdog rolls it back if health checks fail within 30 s.`);
const restore = id => post('/api/manage/snapshots/restore', {id, confirm: 'restore'}, `Restore snapshot ${id}? The current state is snapshotted first; restart services afterwards.`);
const removeEvidence = id => post('/api/manage/evidence/delete', {id, confirm: 'delete'}, `Delete evidence ${id}? This cannot be undone.`);
const revoke = id => post('/api/manage/sessions/revoke', {id, confirm: 'revoke'}, id === 'others' ? 'Revoke every other session and pending invite?' : 'Revoke this session?');
const rotate = step => post('/api/manage/ca', {step, confirm: 'rotate'}, `CA rotation: ${step}? Clients must trust the new CA before activation.`);
async function capture() {
  const body = {reason: ev.reason, format: ev.format, redaction: ev.redaction};
  if (ev.peer) body.peer = ev.peer;
  if (ev.alert_id) body.alert_id = ev.alert_id;
  await post('/api/manage/evidence', body);
}
async function makeInvite() {
  const result = await post('/api/manage/sessions', {role: role.value});
  if (result) invite.value = location.origin + result.path;
}
onMounted(load);
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>{{ TITLES[kind] }}</h3><v-btn size="x-small" variant="text" @click="load">Refresh</v-btn></div>

    <template v-if="kind === 'changes'">
      <v-alert v-if="data?.window" :type="data.window.state === 'rolled_back' ? 'error' : data.window.state === 'passed' ? 'success' : 'info'" variant="tonal" density="compact" class="mb-3">
        {{ data.window.file }} · {{ data.window.state }}{{ data.window.reason_failed ? ' — ' + data.window.reason_failed : '' }} · snapshot {{ data.window.snapshot }}
      </v-alert>
      <p v-if="!data?.staged?.length" class="v4h-muted">Nothing staged. Use “Stage + watchdog” in the Security policy or Server DNS cards.</p>
      <dl class="v4h-kv"><template v-for="item in data?.staged" :key="item.id"><dt>{{ item.file }}</dt><dd>{{ item.id }} · {{ item.reason || 'no reason' }} <v-btn size="x-small" color="primary" :loading="busy" @click="activate(item.id)">Activate</v-btn></dd></template></dl>
      <details><summary class="v4h-muted">History ({{ data?.history?.length || 0 }})</summary><pre class="v4h-pre">{{ (data?.history || []).map(e => `${when(e.time)}  ${e.event}  ${e.file || ''}  ${e.id || ''}  ${e.result || ''}`).join('\n') }}</pre></details>
      <p class="v4h-muted v4h-note">Optional probes: watchdog.json in the configuration home, {"tcp": ["host:port"], "https": ["https://host/"]}. Only probes that passed before activation count.</p>
    </template>

    <template v-else-if="kind === 'evidence'">
      <div class="v4h-fields">
        <v-text-field v-model="ev.reason" label="Reason" />
        <v-select v-model="ev.peer" :items="['', ...(live.state?.peers || []).map(p => p.name)]" label="Peer (blank = all)" />
        <v-select v-model="ev.format" :items="['pcapng', 'pcap']" label="Format" />
        <v-select v-model="ev.redaction" :items="['payload', 'none']" label="Redaction" hint="payload zeroes transport data, keeps headers" persistent-hint />
        <v-text-field v-model="ev.alert_id" label="Alert id (optional)" />
      </div>
      <div class="v4h-actions"><v-btn color="primary" :loading="busy" :disabled="!live.state?.services?.vpn?.running" @click="capture">Seal 30 s before + 60 s after</v-btn></div>
      <p v-if="!data?.evidence?.length" class="v4h-muted">No evidence sealed yet.</p>
      <dl class="v4h-kv"><template v-for="item in data?.evidence" :key="item.id"><dt>{{ when(item.trigger) }}</dt><dd>
        {{ item.packets }} pkts · {{ size(item.bytes) }} · {{ item.format || 'pcap' }}{{ item.truncated ? ' · truncated' : '' }} · {{ item.reason }}
        <v-btn size="x-small" variant="text" :href="`/api/manage/evidence/${item.id}.${item.format || 'pcap'}`" :download="`${item.id}.${item.format || 'pcap'}`">Download</v-btn>
        <v-btn size="x-small" variant="text" color="error" @click="removeEvidence(item.id)">Delete</v-btn></dd></template></dl>
      <p class="v4h-muted v4h-note">Needs the listener running. Files are hashed (SHA-256 in the manifest); downloads are re-verified and audited. When the quota is full new captures are refused, never rotated.</p>
    </template>

    <template v-else-if="kind === 'snapshots'">
      <p v-if="!data?.snapshots?.length" class="v4h-muted">No snapshots yet; one is taken before every configuration change.</p>
      <dl class="v4h-kv"><template v-for="item in data?.snapshots" :key="item.id"><dt>{{ when(item.created) }}</dt><dd>{{ item.reason }} · {{ item.author }} · {{ Object.keys(item.files || {}).length }} files <v-btn size="x-small" variant="text" :loading="busy" @click="restore(item.id)">Restore</v-btn></dd></template></dl>
      <p class="v4h-muted v4h-note">Without the panel: vpn4hound-server snapshots list | restore ID. The CA and the TLS key log are never snapshotted.</p>
    </template>

    <template v-else-if="kind === 'sessions'">
      <div class="v4h-fields"><v-select v-model="role" :items="['analyst', 'operator', 'auditor', 'admin']" label="Invite role" /></div>
      <div class="v4h-actions"><v-btn color="primary" :loading="busy" @click="makeInvite">Create one-time invite (10 min)</v-btn><v-btn @click="revoke('others')">Revoke all others</v-btn></div>
      <v-text-field v-if="invite" :model-value="invite" label="Invite URL (shown once)" readonly class="v4h-mono" />
      <dl class="v4h-kv"><template v-for="item in data?.sessions" :key="item.id"><dt>{{ item.role }}{{ item.current ? ' (you)' : '' }}</dt><dd>{{ item.id }}{{ item.via ? ' · by ' + item.via : '' }} · seen {{ when(item.seen) }} <v-btn v-if="!item.current" size="x-small" variant="text" @click="revoke(item.id)">Revoke</v-btn></dd></template></dl>
      <p class="v4h-muted v4h-note">operator: telemetry, evidence, start/stop · analyst: telemetry, evidence · auditor: telemetry, audit log. Optional MFA: set VPN4HOUND_MFA_SECRET before launching. Root can open an admin session with the one-time link of vpn4hound-server code.</p>
    </template>

    <template v-else-if="kind === 'audit'">
      <pre class="v4h-pre">{{ (data?.events || []).slice().reverse().map(e => `${e.ts}  ${e.role || '-'}  ${e.result}  ${e.action}${e.reason ? '  ' + e.reason : ''}`).join('\n') || 'No audit events.' }}</pre>
    </template>

    <template v-else-if="kind === 'ca'">
      <pre class="v4h-pre">{{ data ? JSON.stringify(data, null, 2) : 'Loading…' }}</pre>
      <div class="v4h-actions"><v-btn :loading="busy" @click="rotate('prepare')">1 · Prepare next CA</v-btn><v-btn href="/ca-next.pem" download="vpn4hound-server-ca-next.pem">Download next CA</v-btn><v-btn :loading="busy" @click="rotate('activate')">2 · Activate</v-btn><v-btn :loading="busy" @click="rotate('retire')">3 · Retire previous</v-btn></div>
      <p class="v4h-muted v4h-note">Install the next CA on clients before activating it. Restart MITM and this panel after each step. Expired or mismatched CAs fail closed.</p>
    </template>
  </section>
</template>
