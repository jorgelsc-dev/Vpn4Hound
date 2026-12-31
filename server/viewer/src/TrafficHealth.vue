<script setup>
import { computed } from 'vue';
import { live, openNode } from './store.js';
import { pathHealth } from './health.js';
const path = computed(() => pathHealth(live, live.now));
</script>
<template>
  <section class="v4h-path" aria-label="Live traffic path">
    <div class="v4h-path-stages"><span v-for="stage in path.stages" :key="stage.label" :title="stage.note"><i class="v4h-dot" :class="stage.status"></i>{{ stage.label }}</span></div>
    <div class="v4h-path-message"><span>{{ path.message }}</span><v-btn size="x-small" variant="text" @click="openNode(path.node)">Check node {{ path.node }}</v-btn></div>
  </section>
</template>
