<script setup>
// Who talks to what: devices on the left, destinations on the right, thickness is the traffic of the window.
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { REST, hues, ribbons } from './charts.js';
import { bytes } from './model.js';

const props = defineProps({links: {type: Array, default: () => []}, by: {type: String, default: 'device'}, keys: {type: Object, default: () => ({})}});
const emit = defineEmits(['pick']);
const box = ref(null), width = ref(800), hot = ref(null);
const SIDE = computed(() => Math.min(210, Math.max(90, width.value * 0.24)));
let observer;
const size = computed(() => Math.max(170, Math.min(420, 34 * Math.min(12, new Set(props.links.map(link => link.destination)).size))));
const flow = computed(() => ribbons(props.links, {height: size.value - 16}));
const hue = computed(() => hues(props.by, props.keys[props.by] || []));
const color = ribbon => hue.value(props.by === 'device' ? ribbon.from.key : props.by === 'destination' ? ribbon.to.key : ribbon.protocol);
const nodeColor = (node, side) => (props.by === 'device' && !side) || (props.by === 'destination' && side) ? hue.value(node.key) : REST;
const path = ribbon => { const a = SIDE.value + 8, b = width.value - SIDE.value - 8, c = (a + b) / 2; return `M${a},${ribbon.y0 + 8}C${c},${ribbon.y0 + 8} ${c},${ribbon.y1 + 8} ${b},${ribbon.y1 + 8}`; };
const isOn = ribbon => !hot.value || hot.value === ribbon.id || hot.value === 'l' + ribbon.from.key || hot.value === 'r' + ribbon.to.key;
const shorten = text => { const most = Math.floor((SIDE.value - 12) / 6.9); return text.length > most ? text.slice(0, most - 1) + '…' : text; };
const tip = computed(() => { const ribbon = flow.value.ribbons.find(item => item.id === hot.value); return ribbon && {name: `${ribbon.from.name} → ${ribbon.to.name}`, down: ribbon.down, up: ribbon.up, protocols: [...ribbon.protocols.keys()].slice(0, 4).join(', '), y: (ribbon.y0 + ribbon.y1) / 2}; });
onMounted(() => { observer = new ResizeObserver(([entry]) => { width.value = Math.max(300, entry.contentRect.width); }); observer.observe(box.value); });
onUnmounted(() => observer?.disconnect());
</script>

<template>
  <div ref="box" class="v4h-plot">
    <svg v-if="flow.ribbons.length" :width="width" :height="size" role="img" aria-label="Traffic between devices and destinations. The table below has the same numbers.">
      <g v-for="ribbon in flow.ribbons" :key="ribbon.id" :class="{dim: !isOn(ribbon)}" class="v4h-ribbon" @pointerenter="hot = ribbon.id" @pointerleave="hot = null" @click="emit('pick', ribbon)">
        <path :d="path(ribbon)" class="hit" :stroke-width="Math.max(12, ribbon.size)" /><path :d="path(ribbon)" :stroke="color(ribbon)" :stroke-width="Math.max(1.5, ribbon.size - 2)" class="body" /><path :d="path(ribbon)" :stroke="color(ribbon)" class="pulse" />
      </g>
      <template v-for="(nodes, side) in flow.nodes" :key="side"><g v-for="node in nodes" :key="node.key" class="v4h-end" @pointerenter="hot = (side ? 'r' : 'l') + node.key" @pointerleave="hot = null">
        <title>{{ node.name }} · {{ bytes(node.bytes) }}</title>
        <rect :x="side ? width - SIDE - 8 : SIDE" :y="node.y + 8" width="8" :height="Math.max(2, node.size)" rx="3" :fill="nodeColor(node, side)" />
        <rect :x="side ? width - SIDE : 0" :y="node.y + 8 + node.size / 2 - 12" :width="SIDE" height="24" fill="transparent" />
        <text :x="side ? width - SIDE + 10 : SIDE - 10" :y="node.y + 8 + node.size / 2 + (node.size > 30 ? -2 : 4)" :text-anchor="side ? 'start' : 'end'">{{ shorten(node.name) }}</text>
        <text v-if="node.size > 30" class="sub" :x="side ? width - SIDE + 10 : SIDE - 10" :y="node.y + 8 + node.size / 2 + 13" :text-anchor="side ? 'start' : 'end'">{{ bytes(node.bytes) }}</text>
      </g></template>
    </svg>
    <div v-else class="v4h-muted v4h-pad">Nothing in this window yet.</div>
    <div v-if="tip" class="v4h-tip middle" :style="{top: tip.y + 'px'}"><div class="v4h-tip-head"><strong>{{ tip.name }}</strong></div><div>↓ {{ bytes(tip.down) }} · ↑ {{ bytes(tip.up) }}</div><div class="v4h-muted">{{ tip.protocols }}</div></div>
  </div>
</template>
