<script setup>
// Stacked areas over time: above the axis what the devices receive, below what they send, on one scale. Counts are bars.
// Short windows slide.
import { computed, onMounted, onUnmounted, ref, useId, watch } from 'vue';
import { area, curveMonotoneX, line as stroke } from 'd3';
import { edge, paint, rate, stack, ticks } from './charts.js';

const props = defineProps({
  data: {type: Object, default: null}, // start, step, slots, now, receivedAt
  lines: {type: Array, default: () => []}, dimension: {type: String, default: 'device'},
  counts: Boolean, height: {type: Number, default: 260}, pollMs: {type: Number, default: 2000}, paused: Boolean, label: {type: String, default: 'Traffic over time'},
});
const emit = defineEmits(['hide']);
const LEFT = 66, TOP = 8, BOTTOM = 22, clip = useId();
const box = ref(null), width = ref(800), clock = ref(Date.now()), hover = ref(null), only = ref(null), still = ref(false);
let observer, frame, last = 0;

const slides = computed(() => !!props.data && props.data.step <= 5 && !still.value);
const painted = computed(() => paint(props.lines, props.dimension));
const shown = computed(() => only.value && painted.value.some(line => line.key === only.value.key) ? painted.value.filter(line => line.key === only.value.key) : painted.value);
// A chart that slides hides the point that is still filling; one that does not shows its rate so far.
const stacked = computed(() => stack(shown.value, props.data?.step || 1, props.counts
  ? {scale: props.data?.step || 1} : {scale: 8, elapsed: slides.value ? props.data.step : props.data ? props.data.now - props.data.start - (props.data.slots - 1) * props.data.step : 1}));
const inner = computed(() => Math.max(50, width.value - LEFT)), plot = computed(() => props.height - TOP - BOTTOM);
const scaleTicks = computed(() => ticks(stacked.value.most, 3).filter(value => !props.counts || Number.isInteger(value)));
// How far each side of the axis reaches. Both ease to a new value while the chart slides.
const goal = computed(() => {
  const all = scaleTicks.value, above = Math.max(0, ...stacked.value.above), up = all.find(value => value >= above) || all.at(-1) || 1;
  return [up, stacked.value.hasBelow ? Math.max(Math.max(...stacked.value.below) * 1.15, up * 0.16) : 0];
});
const reach = ref([1, 0]);
watch(goal, value => { if (!slides.value || document.hidden) reach.value = value; }, {immediate: true});
const unit = computed(() => plot.value / (reach.value[0] + reach.value[1])), axis = computed(() => TOP + reach.value[0] * unit.value);
const highTicks = computed(() => scaleTicks.value.filter(value => value <= reach.value[0] * 1.001)), lowTicks = computed(() => scaleTicks.value.filter(value => value && value <= reach.value[1]));

const right = computed(() => !props.data ? 0 : slides.value ? edge(props.data, hover.value?.clock || clock.value, props.data.step * 1.5 + props.pollMs / 1000) : props.data.start + (props.data.slots - 0.5) * props.data.step);
const perSecond = computed(() => props.data ? inner.value / ((props.data.slots - 1.5) * props.data.step - (slides.value ? props.pollMs / 1000 + props.data.step : 0)) : 1);
const middle = at => props.data.start + (at + 0.5) * props.data.step;
const x = time => LEFT + inner.value - (right.value - time) * perSecond.value;
// The paths are drawn once for each answer and only moved on each frame.
const origin = computed(() => props.data?.start || 0);
const shift = computed(() => LEFT + inner.value - (right.value - origin.value) * perSecond.value);
const paths = computed(() => {
  if (!props.data || !stacked.value.bands.length) return [];
  const count = slides.value ? props.data.slots - 1 : props.data.slots, indexes = Array.from({length: count}, (_, at) => at);
  const px = at => (at + 0.5) * props.data.step * perSecond.value;
  if (props.counts) {
    const wide = Math.max(1, Math.min(24, props.data.step * perSecond.value - 2));
    const bar = (at, [from, to]) => to > from ? `M${px(at) - wide / 2},${axis.value - from * unit.value}v${-Math.max(1, (to - from) * unit.value - (from ? 1 : 0))}h${wide}V${axis.value - from * unit.value}z` : '';
    return stacked.value.bands.map(band => ({key: band.key, color: band.color, above: indexes.map(at => bar(at, band.above[at])).join('')}));
  }
  const shape = (values, sign) => area().x(px).y0(at => axis.value - sign * values[at][0] * unit.value).y1(at => axis.value - sign * values[at][1] * unit.value).curve(curveMonotoneX)(indexes);
  return stacked.value.bands.map(band => ({key: band.key, color: band.color, above: shape(band.above, 1), below: stacked.value.hasBelow ? shape(band.below, -1) : ''}));
});
const crest = computed(() => {
  if (props.counts || !props.data || !stacked.value.bands.length) return '';
  const indexes = Array.from({length: slides.value ? props.data.slots - 1 : props.data.slots}, (_, at) => at);
  return stroke().x(at => (at + 0.5) * props.data.step * perSecond.value).y(at => axis.value - stacked.value.above[at] * unit.value).curve(curveMonotoneX)(indexes);
});
const clockText = time => new Date(time * 1000).toLocaleTimeString(undefined, props.data.step >= 60 ? {hour: '2-digit', minute: '2-digit', hour12: false} : {hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false});
const times = computed(() => {
  if (!props.data) return [];
  const span = inner.value / perSecond.value, every = [10, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 14400, 21600].find(step => span / step <= Math.max(2, inner.value / 130)) || 43200;
  const offset = new Date(right.value * 1000).getTimezoneOffset() * 60, first = Math.ceil((right.value - span - offset) / every) * every + offset;
  return Array.from({length: Math.max(0, Math.floor((right.value - first) / every) + 1)}, (_, index) => first + index * every).filter(time => x(time) > LEFT + 24 && x(time) < width.value - 24);
});
const value = number => props.counts ? Math.round(number).toLocaleString() : rate(number);

function tick(now) {
  frame = requestAnimationFrame(tick);
  if (!slides.value || document.hidden || now - last < 33) return;
  last = now;
  const [now0, now1] = reach.value, [up, low] = goal.value;
  if (now0 !== up || now1 !== low) reach.value = Math.abs(now0 - up) + Math.abs(now1 - low) > up * 0.002 ? [now0 + (up - now0) * 0.2, now1 + (low - now1) * 0.2] : goal.value;
  if (!props.paused && !hover.value) clock.value = Date.now();
}
function point(at) {
  const most = (slides.value ? props.data.slots - 2 : props.data.slots - 1), index = Math.max(0, Math.min(most, at));
  hover.value = {at: index, clock: hover.value?.clock || clock.value};
}
function move(event) {
  if (!props.data || !stacked.value.bands.length) return;
  const place = event.clientX - box.value.getBoundingClientRect().left;
  if (place < LEFT) { hover.value = null; return; }
  point(Math.round((right.value - (LEFT + inner.value - place) / perSecond.value - props.data.start) / props.data.step - 0.5));
}
function key(event) {
  if (!props.data || !['ArrowLeft', 'ArrowRight', 'Escape'].includes(event.key)) return;
  event.preventDefault();
  if (event.key === 'Escape') hover.value = null; else point((hover.value?.at ?? props.data.slots) + (event.key === 'ArrowLeft' ? -1 : 1));
}
const tip = computed(() => {
  const at = hover.value?.at;
  if (at == null || !props.data || !stacked.value.bands.length || at >= props.data.slots) return null;
  const rows = stacked.value.bands.map(band => ({key: band.key, name: band.name, color: band.color, down: band.above[at][1] - band.above[at][0], up: band.below[at][1] - band.below[at][0]}));
  const place = x(middle(at));
  return {x: place, flip: place > width.value * 0.6, time: clockText(middle(at)), down: stacked.value.above[at], up: stacked.value.below[at], rows: rows.filter(row => row.down || row.up).sort((a, b) => b.down + b.up - a.down - a.up)};
});
const totals = computed(() => painted.value.map(line => ({...line, total: [...line.down, ...(line.up || [])].reduce((sum, bytes) => sum + bytes, 0)})));
function toggle(line) { only.value = only.value?.key === line.key ? null : line; emit('hide', only.value?.key); }

onMounted(() => {
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  still.value = motion.matches;
  observer = new ResizeObserver(([entry]) => { width.value = Math.max(260, entry.contentRect.width); });
  observer.observe(box.value);
  frame = requestAnimationFrame(tick);
});
onUnmounted(() => { observer?.disconnect(); cancelAnimationFrame(frame); });
</script>

<template>
  <div>
    <div ref="box" class="v4h-plot" tabindex="0" role="group" :aria-label="label + '. Use the left and right arrows to read each point.'" @pointermove="move" @pointerleave="hover = null" @keydown="key" @blur="hover = null">
      <svg :width="width" :height="height" role="img" :aria-label="label">
        <defs><clipPath :id="clip"><rect :x="LEFT" y="0" :width="inner" :height="height" /></clipPath></defs>
        <g class="v4h-axis">
          <g v-for="tickValue in highTicks" :key="'a' + tickValue"><line :x1="LEFT" :x2="width" :y1="axis - tickValue * unit" :y2="axis - tickValue * unit" :class="{zero: !tickValue}" /><text :x="LEFT - 8" :y="axis - tickValue * unit + 4" text-anchor="end">{{ value(tickValue) }}</text></g>
          <g v-for="tickValue in lowTicks" :key="'b' + tickValue"><line :x1="LEFT" :x2="width" :y1="axis + tickValue * unit" :y2="axis + tickValue * unit" /><text :x="LEFT - 8" :y="axis + tickValue * unit + 4" text-anchor="end">{{ value(tickValue) }}</text></g>
          <text v-for="time in times" :key="time" :x="x(time)" :y="height - 5" text-anchor="middle">{{ clockText(time) }}</text>
        </g>
        <g :clip-path="`url(#${clip})`"><g :transform="`translate(${shift},0)`">
          <template v-for="band in paths" :key="band.key"><path :d="band.above" :fill="band.color" :class="counts ? 'v4h-columnbar' : 'v4h-band'" /><path v-if="band.below" :d="band.below" :fill="band.color" class="v4h-band low" /></template>
          <path :d="crest" class="v4h-crest" />
        </g></g>
        <template v-if="stacked.hasBelow"><text class="v4h-side-note" :x="LEFT + 8" :y="TOP + 12">↓ received by devices</text><text class="v4h-side-note" :x="LEFT + 8" :y="height - BOTTOM - 6">↑ sent by devices</text></template>
        <line v-if="tip" class="v4h-cross" :x1="tip.x" :x2="tip.x" :y1="TOP" :y2="height - BOTTOM" />
      </svg>
      <div v-if="!lines.length" class="v4h-plot-empty">{{ data ? 'Nothing in this window yet.' : 'Reading the capture…' }}</div>
      <div v-if="tip" class="v4h-tip" :class="{flip: tip.flip}" :style="{left: tip.x + 'px'}" role="status">
        <div class="v4h-tip-head"><strong>{{ tip.time }}</strong><span v-if="!counts">↓ {{ rate(tip.down) }} · ↑ {{ rate(tip.up) }}</span><span v-else>{{ value(tip.down) }} in total</span></div>
        <div v-for="row in tip.rows" :key="row.key" class="v4h-tip-row"><i :style="{background: row.color}"></i><strong>{{ value(row.down) }}</strong><strong v-if="stacked.hasBelow">{{ value(row.up) }}</strong><span>{{ row.name }}</span></div>
        <div v-if="!tip.rows.length" class="v4h-muted">No traffic</div>
      </div>
    </div>
    <div v-if="totals.length > 1" class="v4h-keys" role="group" aria-label="Show one line">
      <button v-for="line in totals" :key="line.key" type="button" :class="{off: only && only.key !== line.key}" :aria-pressed="only?.key === line.key" :title="only?.key === line.key ? 'Show everything' : 'Show only ' + line.name" @click="toggle(line)"><i :style="{background: line.color}"></i>{{ line.name }}</button>
    </div>
  </div>
</template>
