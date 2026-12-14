<script setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { mdiArrowUpBoldCircleOutline, mdiOpenInNew } from '@mdi/js';
import { api, notify } from './store.js';

const info = ref(null), dialog = ref(false), progress = ref(''), error = ref(''), working = ref(false);
const STATES = {downloading: 'Downloading and verifying the package…', stopping: 'Stopping VPN and MITM…',
                installing: 'Installing with apt…', restarting: 'Restarting the panel with the new version…'};
let timer = null;

async function load(refresh = false) {
  try { info.value = await api(`/api/manage/update${refresh ? '?refresh=1' : ''}`); } catch { /* keep the last answer */ }
}
const label = computed(() => info.value?.current ? (info.value.current === 'dev' ? 'dev' : `v${info.value.current}`) : '');
const newer = computed(() => info.value?.available ? `v${info.value.latest}` : '');

async function install() {
  const target = info.value.latest;
  working.value = true; error.value = ''; progress.value = STATES.downloading;
  try {
    await api('/api/manage/update', {confirm: 'install', version: target});
  } catch (e) { working.value = false; error.value = e.message; return; }
  const deadline = Date.now() + 10 * 60 * 1000;
  const poll = async () => {
    try {
      const now = await api('/api/manage/update');
      if (now.current === target) {
        info.value = now; working.value = false; dialog.value = false;
        notify(`Updated to v${target}. Services that were running are starting again.`, 'success');
        return;
      }
      if (now.job?.state === 'failed') { working.value = false; error.value = now.job.error; return; }
      progress.value = STATES[now.job?.state] || progress.value;
    } catch { progress.value = STATES.restarting; }  // the panel is restarting: keep waiting
    if (Date.now() < deadline) setTimeout(poll, 2000);
    else { working.value = false; error.value = 'The panel did not come back in time; check the terminal where it runs.'; }
  };
  setTimeout(poll, 1500);
}

onMounted(() => { load(); timer = setInterval(() => load(), 30 * 60 * 1000); });
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <span v-if="label" class="v4h-pill" :title="info?.error ? `Update check failed: ${info.error}` : `Latest release: ${info?.latest ? 'v' + info.latest : 'unknown'}`">{{ label }}</span>
  <v-btn v-if="newer" size="small" color="primary" variant="flat" class="v4h-update" :prepend-icon="mdiArrowUpBoldCircleOutline"
         @click="dialog = true; error = ''">Update to {{ newer }}</v-btn>
  <v-dialog v-model="dialog" max-width="620" :persistent="working">
    <v-card :title="`Vpn4Hound ${newer}`" :subtitle="`Installed: ${label}`">
      <v-card-text>
        <pre class="v4h-notes">{{ info?.notes || 'No release notes.' }}</pre>
        <v-alert v-if="info?.installable" type="warning" variant="tonal" density="compact" class="mt-3">
          The panel downloads the package, checks its SHA-256, stops the VPN listener and MITM, installs it with apt and
          restarts itself on the same URL. Services that are running now start again; clients reconnect on their own.
        </v-alert>
        <v-alert v-else type="info" variant="tonal" density="compact" class="mt-3">{{ info?.reason || info?.error }}</v-alert>
        <v-alert v-if="error" type="error" variant="tonal" density="compact" class="mt-3">{{ error }}</v-alert>
        <div v-if="working" class="mt-3"><v-progress-linear indeterminate color="primary" class="mb-2" />{{ progress }}</div>
      </v-card-text>
      <v-card-actions>
        <v-btn :href="info?.releaseUrl" target="_blank" rel="noopener noreferrer" :append-icon="mdiOpenInNew" variant="text">Release page</v-btn>
        <v-spacer />
        <v-btn variant="text" :disabled="working" @click="dialog = false">Close</v-btn>
        <v-btn v-if="info?.installable" color="primary" variant="flat" :loading="working" @click="install">Install update</v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>
