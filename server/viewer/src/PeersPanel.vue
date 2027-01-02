<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { mdiDownload, mdiPencil, mdiTrashCanOutline } from '@mdi/js';
import { act, live } from './store.js';
import { bytes } from './model.js';

const create = reactive({name: '', endpoint: ''}), edit = reactive({name: '', endpoint: '', dns: ''}), editing = ref(false), removing = ref(null), busy = ref(false);
const peers = computed(() => live.state?.peers || []);
const status = name => live.state?.services?.vpn?.peers?.find(peer => peer.name === name);
const hint = computed(() => live.state?.endpointHint ? `${live.state.endpointHint.suggestedHost || ''}:${live.state.endpointHint.suggestedPort}`.replace(/^:/, '') : '');
watch(hint, value => { if (!create.endpoint && value) create.endpoint = value; }, {immediate: true});

async function add() {
  busy.value = true;
  if (await act('/api/manage/peers', {name: create.name.trim(), endpoint: create.endpoint.trim()})) create.name = '';
  busy.value = false;
}
function startEdit(peer) { Object.assign(edit, {name: peer.name, endpoint: peer.endpoint, dns: peer.dns.join(', ')}); editing.value = true; }
async function saveEdit() {
  if (await act(`/api/manage/peers/${encodeURIComponent(edit.name)}/edit`, {endpoint: edit.endpoint.trim(), dns: edit.dns.split(/[,\n]/).map(item => item.trim()).filter(Boolean)})) editing.value = false;
}
// Who signs in to https://panel.vpn4hound.internal by the tunnel address alone; "off" still asks for a sign-in code.
const ROLES = ['off', 'admin', 'operator', 'analyst', 'auditor'];
const setPanel = (peer, role) => act(`/api/manage/peers/${encodeURIComponent(peer.name)}/edit`, {panel: role});
async function remove() {
  const name = removing.value; removing.value = null;
  await act(`/api/manage/peers/${encodeURIComponent(name)}/remove`, {confirm: name});
}
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Peers</h3><v-chip size="x-small" variant="tonal">{{ peers.length }} profiles</v-chip></div>
    <v-alert v-if="live.state && !live.state.initialized" type="warning" variant="tonal" density="compact">Initialize the server first (Config node).</v-alert>
    <div v-for="peer in peers" :key="peer.name" class="v4h-peer">
      <div class="v4h-peer-main">
        <span class="v4h-dot" :class="status(peer.name)?.online ? 'on' : 'off'"></span>
        <div><strong>{{ peer.name }}</strong><span class="v4h-muted"> · {{ peer.ip }}</span>
          <div class="v4h-muted v4h-mono">{{ peer.endpoint }} · full tunnel</div>
          <div v-if="status(peer.name)" class="v4h-muted v4h-mono">rx {{ bytes(status(peer.name).rx) }} · tx {{ bytes(status(peer.name).tx) }}</div>
          <v-chip v-if="status(peer.name)?.shared" size="x-small" color="error" variant="tonal">Profile in use on two computers: create one for each</v-chip>
          <v-chip v-if="status(peer.name)?.clockBehind" size="x-small" color="error" variant="tonal">Refused: its clock is behind its last connection</v-chip>
          <v-select class="v4h-peer-role" :model-value="peer.panel || 'off'" :items="ROLES" label="Panel in the tunnel" density="compact" :hide-details="peer.trustsPanel" persistent-hint
            :hint="peer.trustsPanel ? '' : 'Download the profile again so it carries the panel CA'" @update:model-value="role => setPanel(peer, role)" /></div>
      </div>
      <div class="v4h-peer-actions">
        <v-btn icon size="small" variant="text" :href="`/api/manage/peers/${encodeURIComponent(peer.name)}/download`" :download="`${peer.name}.json`" aria-label="Download peer profile" title="Download peer.json"><v-icon :icon="mdiDownload" /></v-btn>
        <v-btn icon size="small" variant="text" aria-label="Edit peer" @click="startEdit(peer)"><v-icon :icon="mdiPencil" /></v-btn>
        <v-btn icon size="small" variant="text" color="error" aria-label="Remove peer" @click="removing = peer.name"><v-icon :icon="mdiTrashCanOutline" /></v-btn>
      </div>
    </div>
    <p v-if="live.state && !peers.length" class="v4h-muted">No peers yet. Create one below.</p>
    <div v-if="editing" class="v4h-fields v4h-subform">
      <v-text-field v-model="edit.name" label="Peer" readonly />
      <v-text-field v-model="edit.endpoint" label="Server endpoint" />
      <v-text-field v-model="edit.dns" label="DNS servers" placeholder="1.1.1.1, 9.9.9.9" hint="Keys are preserved. Download the profile again after saving." persistent-hint />
      <div class="v4h-actions"><v-btn color="primary" @click="saveEdit">Save endpoint</v-btn><v-btn variant="text" @click="editing = false">Cancel</v-btn></div>
    </div>
    <form class="v4h-fields v4h-subform" @submit.prevent="add">
      <v-text-field v-model="create.name" label="New peer name" placeholder="phone" maxlength="64" hint="One profile for each computer" persistent-hint :disabled="!live.state?.initialized" />
      <v-text-field v-model="create.endpoint" label="Reachable server endpoint" placeholder="192.168.1.50:51821" hint="Server IP/domain and UDP port clients can reach" persistent-hint :disabled="!live.state?.initialized" />
      <div class="v4h-actions"><v-btn color="primary" type="submit" :loading="busy" :disabled="!create.name || !create.endpoint">Create full-tunnel peer</v-btn></div>
    </form>
    <v-dialog :model-value="!!removing" max-width="420" @update:model-value="removing = null">
      <v-card title="Remove peer?"><v-card-text>This revokes server access for <strong>{{ removing }}</strong>.</v-card-text>
        <v-card-actions><v-spacer /><v-btn variant="text" @click="removing = null">Cancel</v-btn><v-btn color="error" @click="remove">Remove</v-btn></v-card-actions></v-card>
    </v-dialog>
  </section>
</template>
