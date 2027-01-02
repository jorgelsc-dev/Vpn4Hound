<script setup>
// A plain table that sorts and grows on request. Cells are slots named like their column.
import { computed, ref } from 'vue';
const props = defineProps({columns: {type: Array, required: true}, rows: {type: Array, default: () => []}, rowKey: {type: Function, default: (row, index) => index}, empty: {type: String, default: 'Nothing yet.'}, page: {type: Number, default: 25}, label: {type: String, default: 'Table'}, clickable: Boolean});
defineEmits(['open']);
const sort = ref(null), shown = ref(props.page);
const ordered = computed(() => {
  if (!sort.value) return props.rows;
  const {key, down} = sort.value;
  const compare = (a, b) => typeof a === 'number' && typeof b === 'number' ? a - b : String(a ?? '').localeCompare(String(b ?? ''), undefined, {numeric: true});
  return [...props.rows].sort((a, b) => compare(a[key], b[key]) * (down ? -1 : 1));
});
function order(column) { if (column.sort === false) return; sort.value = sort.value?.key !== column.key ? {key: column.key, down: !!column.end} : sort.value.down === !!column.end ? {key: column.key, down: !column.end} : null; }
const mark = column => sort.value?.key !== column.key ? 'none' : sort.value.down ? 'descending' : 'ascending';
</script>
<template>
  <div class="v4h-gridwrap"><table class="v4h-grid" :aria-label="label">
    <thead><tr><th v-for="column in columns" :key="column.key" :class="{end: column.end}" :aria-sort="column.sort === false ? undefined : mark(column)"><button v-if="column.sort !== false" type="button" @click="order(column)">{{ column.title }}<span aria-hidden="true">{{ {none: '', descending: ' ↓', ascending: ' ↑'}[mark(column)] }}</span></button><template v-else>{{ column.title }}</template></th></tr></thead>
    <tbody><tr v-for="(row, index) in ordered.slice(0, shown)" :key="rowKey(row, index)" :class="{clickable}" @click="clickable && $emit('open', row)"><td v-for="column in columns" :key="column.key" :class="{end: column.end, mono: column.mono}"><slot :name="column.key" :row="row">{{ row[column.key] ?? '—' }}</slot></td></tr></tbody>
  </table>
  <div v-if="!rows.length" class="v4h-muted v4h-pad">{{ empty }}</div>
  <div v-else-if="rows.length > shown" class="v4h-more"><v-btn size="x-small" variant="text" @click="shown += page * 2">Show more</v-btn><span class="v4h-muted">{{ shown }} of {{ rows.length }}</span></div></div>
</template>
