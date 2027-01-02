<script setup>
import { mdiAlertCircleOutline, mdiAlertOutline, mdiInformationOutline, mdiShieldCheckOutline } from '@mdi/js';
import { openTraffic } from './store.js';
import { plural } from './charts.js';
defineProps({findings: {type: Array, default: () => []}, clean: {type: String, default: 'Nothing to warn about in this window.'}, seconds: {type: Number, default: 300}});
const LOOK = {high: [mdiAlertCircleOutline, 'error', 'High'], medium: [mdiAlertOutline, 'warning', 'Medium'], low: [mdiInformationOutline, 'info', 'Low']};
</script>
<template>
  <section class="v4h-card-box">
    <div class="v4h-panel-head"><h3>Security</h3><span class="v4h-muted">facts of the capture, not proof of an attack</span></div>
    <div v-if="!findings.length" class="v4h-clean"><v-icon :icon="mdiShieldCheckOutline" color="success" size="20" />{{ clean }}</div>
    <div v-for="item in findings" :key="item.id" class="v4h-finding">
      <v-icon :icon="LOOK[item.severity][0]" :color="LOOK[item.severity][1]" size="20" />
      <div class="v4h-grow"><strong>{{ item.title }}</strong> <span class="v4h-muted">{{ LOOK[item.severity][2] }}</span><div>{{ item.detail }}</div>
        <div class="v4h-muted">{{ item.devices.join(', ') }} → {{ item.targets.slice(0, 4).join(', ') }}{{ item.targetsTotal > 4 ? ` and ${item.targetsTotal - 4} more` : '' }} · {{ plural(item.packets, 'packet') }}</div></div>
      <v-btn size="x-small" variant="text" @click="openTraffic('packets', `${item.query} last:${Math.max(1, Math.round(seconds / 60))}m`)">Packets</v-btn>
    </div>
  </section>
</template>
