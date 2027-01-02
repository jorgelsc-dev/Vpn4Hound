<script setup>
import { computed, ref, watch } from 'vue';
import { act, live } from './store.js';

// Which network interfaces of this computer may reach one service. This computer itself always may.
const props = defineProps({service: String});
const SPEC = {
  panel: {title: 'Interfaces of this panel', path: '/api/manage/web', field: 'interfaces',
    note: 'The interface you use now cannot be removed from here. From another device, sign in with the one-time link of vpn4hound-server code. Plain HTTP: allow only networks you trust.'},
  proxy: {title: 'Interfaces of the browser proxy', path: '/api/manage/web', field: 'proxy_interfaces',
    note: 'No password: anyone on a chosen network may browse through it, and what they browse is captured here. Other computers cannot reach this one through it, nor use its cache.'},
  vpn: {title: 'Interfaces of the VPN listener', path: '/api/manage/server', field: 'interfaces',
    note: 'Datagrams from other interfaces are dropped without an answer (counter interfaceRefused). A running listener applies it within 3 s.'},
};
const spec = computed(() => SPEC[props.service]);
const info = computed(() => live.state?.access?.[props.service]);
const all = ref(true), chosen = ref([]), saving = ref(false);
const remote = computed(() => info.value ? JSON.stringify(info.value.choice) : '');
const wanted = computed(() => all.value ? 'all' : chosen.value);
const dirty = computed(() => !!info.value && JSON.stringify(wanted.value) !== remote.value);
const where = ip => info.value.port ? `${ip}:${info.value.port}` : ip;

function reset() {
  if (!info.value) return;
  all.value = info.value.choice === 'all';
  chosen.value = all.value ? info.value.interfaces.filter(row => !row.missing).map(row => row.name) : [...info.value.choice];
}
// Follow the server while nothing is being changed here.
watch(remote, (next, previous) => { if (!dirty.value || JSON.stringify(wanted.value) === previous) reset(); }, {immediate: true});

async function save() {
  saving.value = true;
  if (await act(spec.value.path, {[spec.value.field]: wanted.value})) reset();
  saving.value = false;
}
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>{{ spec.title }}</h3><v-chip v-if="dirty" size="x-small" color="warning" variant="tonal">unsaved</v-chip></div>
    <template v-if="info">
      <v-alert v-if="!info.everywhere" type="info" variant="tonal" density="compact" class="mb-3">It listens on {{ info.host || '—' }} only: this choice counts when it listens on every address (0.0.0.0).</v-alert>
      <v-switch v-model="all" label="Every interface, now and future ones" color="primary" inset hide-details />
      <v-checkbox v-for="row in info.interfaces" :key="row.name" v-model="chosen" :value="row.name" :disabled="all" density="compact" hide-details>
        <template #label><span class="v4h-mono">{{ row.name }}</span><span class="v4h-muted">&nbsp;· {{ row.missing ? 'not present now' : row.addresses.map(where).join(', ') }}</span></template>
      </v-checkbox>
      <div class="v4h-actions"><v-btn color="primary" :loading="saving" :disabled="!dirty" @click="save">Save</v-btn><v-btn variant="text" :disabled="!dirty" @click="reset">Revert</v-btn></div>
      <p class="v4h-muted v4h-note">Applies at once. This computer always gets in. {{ spec.note }}</p>
    </template>
    <p v-else class="v4h-muted">Loading…</p>
  </section>
</template>
