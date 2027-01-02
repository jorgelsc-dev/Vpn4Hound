<script setup>
import { mdiMagnify, mdiPause, mdiPlay, mdiRefresh } from '@mdi/js';
import { prefs } from './store.js';
import { WINDOWS, devices, paused } from './views.js';
defineProps({title: {type: String, required: true}, about: {type: String, default: ''}, tabs: {type: Array, default: () => []}, busy: Boolean, error: {type: String, default: ''}, searchLabel: {type: String, default: ''}});
const tab = defineModel('tab', {type: String, default: ''}), search = defineModel('search', {type: String, default: ''});
defineEmits(['refresh']);
</script>
<template>
  <header class="v4h-viewhead"><div><h2>{{ title }}</h2><p class="v4h-muted">{{ about }}</p></div>
    <v-btn-toggle v-if="tabs.length" v-model="tab" mandatory density="compact" variant="outlined" divided color="primary" :aria-label="title + ' sections'"><v-btn v-for="item in tabs" :key="item.value" :value="item.value" size="small">{{ item.title }}</v-btn></v-btn-toggle></header>
  <div class="v4h-toolbar v4h-viewbar">
    <v-btn-toggle v-model="prefs.views.seconds" mandatory density="compact" variant="outlined" divided color="primary" aria-label="Time window"><v-btn v-for="item in WINDOWS" :key="item.value" :value="item.value" size="small">{{ item.title }}</v-btn></v-btn-toggle>
    <v-select v-model="prefs.views.device" :items="devices" label="Device" class="v4h-device" />
    <v-text-field v-if="searchLabel" v-model="search" :label="searchLabel" :prepend-inner-icon="mdiMagnify" clearable class="v4h-viewsearch" spellcheck="false" />
    <slot />
    <v-spacer />
    <span class="v4h-muted v4h-livenote"><span class="v4h-live" :class="{paused}"></span> {{ paused ? 'Paused; the capture continues' : 'Live' }}</span>
    <v-btn :prepend-icon="paused ? mdiPlay : mdiPause" :color="paused ? 'warning' : undefined" @click="paused = !paused">{{ paused ? 'Resume' : 'Pause' }}</v-btn>
    <v-btn icon variant="text" :loading="busy" aria-label="Refresh" @click="$emit('refresh')"><v-icon :icon="mdiRefresh" /></v-btn>
  </div>
  <v-alert v-if="error" type="info" variant="tonal" density="compact" class="v4h-issue" role="alert">{{ error }}</v-alert>
</template>
