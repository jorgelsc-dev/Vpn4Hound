<script setup>
// Amounts by name, each with a bar. One measure, so one colour.
import { computed } from 'vue';
import { HUES, percent } from './charts.js';
const props = defineProps({rows: {type: Array, default: () => []}, format: {type: Function, default: value => Number(value).toLocaleString()}, empty: {type: String, default: 'Nothing yet.'}, pick: Boolean, chosen: {type: String, default: null}});
defineEmits(['pick']);
const most = computed(() => Math.max(1, ...props.rows.map(row => row.count))), total = computed(() => props.rows.reduce((sum, row) => sum + row.count, 0));
</script>
<template>
  <div v-if="rows.length" class="v4h-bars">
    <component :is="pick ? 'button' : 'div'" v-for="row in rows" :key="row.name" :type="pick ? 'button' : undefined" class="v4h-barrow" :class="{chosen: chosen === row.name}" :title="`${row.name}: ${format(row.count)} (${percent(row.count, total)})`" @click="pick && $emit('pick', row.name)">
      <span class="v4h-barname">{{ row.name || '—' }}</span><span class="v4h-bartrack"><i :style="{width: Math.max(1, 100 * row.count / most) + '%', background: HUES[0]}"></i></span><span class="v4h-barvalue">{{ format(row.count) }}</span>
    </component>
  </div>
  <div v-else class="v4h-muted">{{ empty }}</div>
</template>
