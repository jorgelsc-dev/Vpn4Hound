<script setup>
defineProps({tiles: {type: Array, default: () => []}});
</script>
<template>
  <div class="v4h-cards"><div v-for="tile in tiles" :key="tile.title" class="v4h-stat still" :class="'tone-' + (tile.tone || 'primary')"><span class="v4h-stat-title">{{ tile.title }}</span><strong>{{ tile.value }}</strong><span class="v4h-muted">{{ tile.note }}</span></div></div>
</template>
