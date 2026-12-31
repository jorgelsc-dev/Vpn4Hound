<script setup>
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { drag, forceCollide, forceSimulation, forceX, forceY, select, zoom, zoomIdentity } from 'd3';
import { mdiFitToScreen, mdiMagnify, mdiMagnifyMinusOutline, mdiMagnifyPlusOutline, mdiRestore, mdiTune } from '@mdi/js';
import { EDGES, HOST_TAG, KINDS, LANE_W, LANE_X, LAYERS, NODES, NODE_H, NODE_W, statusOf } from './graph.js';
import { live, prefs, resetPrefs, nodeRequest } from './store.js';
import NodeDrawer from './NodeDrawer.vue';

const svgEl = ref(null), query = ref(''), drawer = ref(false), panel = ref('node'), selectedId = ref(null);
const selected = computed(() => NODES.find(node => node.id === selectedId.value));
const map = prefs.map;
let svg, root, zoomBehavior, simulation, nodes, links, nodeSel, edgeSel, observer;

const clamp = (value, limit) => Math.max(-limit, Math.min(limit, value));
const visibleLayer = node => map.layers.includes(node.layer);
const visibleEdge = link => map.kinds.includes(link.kind) && visibleLayer(link.source) && visibleLayer(link.target);
const shorten = (text, max) => text.length > max ? text.slice(0, max - 1) + '…' : text;

// Ports spread by direction so edges sharing a node side do not stack on one point.
function geometry(link) {
  const a = link.source, b = link.target, hw = NODE_W * map.scale / 2, hh = NODE_H * map.scale / 2, dx = b.x - a.x, dy = b.y - a.y;
  if (link.route === 'hv') { // out of the right side, along to the target column, up into its bottom
    const sx = a.x + hw, sy = a.y, tx = b.x, ty = b.y + hh, r = 36;
    return {d: `M${sx},${sy}H${tx - r}Q${tx},${sy} ${tx},${sy - r}V${ty}`, mx: (sx + tx) / 2, my: sy, len: Math.abs(tx - sx) + Math.abs(sy - ty)};
  }
  const vertical = Math.abs(dy) > 120 * map.scale;
  let sx, sy, tx, ty, c1, c2;
  if (vertical) {
    const down = dy > 0;
    sx = a.x + clamp(dx * 0.1, hw * 0.6); sy = a.y + (down ? hh : -hh); tx = b.x + clamp(-dx * 0.1, hw * 0.6); ty = b.y + (down ? -hh : hh);
    c1 = [sx, sy + (ty - sy) / 2]; c2 = [tx, ty - (ty - sy) / 2];
  } else {
    const right = dx > 0;
    sy = a.y + clamp(dy * 0.25, hh * 0.6); sx = a.x + (right ? hw : -hw); ty = b.y + clamp(-dy * 0.25, hh * 0.6); tx = b.x + (right ? -hw : hw);
    c1 = [sx + (tx - sx) / 2, sy]; c2 = [tx - (tx - sx) / 2, ty];
  }
  return {d: `M${sx},${sy}C${c1} ${c2} ${tx},${ty}`, mx: (sx + 3 * c1[0] + 3 * c2[0] + tx) / 8, my: (sy + 3 * c1[1] + 3 * c2[1] + ty) / 8, len: Math.hypot(tx - sx, ty - sy)};
}

function draw() {
  nodeSel.attr('transform', d => `translate(${d.x},${d.y}) scale(${map.scale})`);
  edgeSel.each(function (link) {
    const {d, mx, my, len} = geometry(link), edge = select(this);
    edge.selectAll('path').attr('d', d);
    // A label wider than its edge would hide under the nodes; it shows on hover instead.
    edge.select('.v4h-label').attr('transform', `translate(${mx},${my})`).classed('tight', (link.label?.length ?? 0) * 6.2 + 18 > len);
  });
}

function build() {
  svg = select(svgEl.value);
  svg.selectAll('*').remove();
  svg.append('defs').selectAll('marker').data(Object.entries(KINDS)).join('marker')
    .attr('id', ([kind]) => `v4h-arrow-${kind}`).attr('viewBox', '0 0 10 10').attr('refX', 9).attr('refY', 5).attr('markerWidth', 7).attr('markerHeight', 7).attr('orient', 'auto-start-reverse')
    .append('path').attr('d', 'M0,0L10,5L0,10z').attr('fill', ([, kind]) => kind.color);
  root = svg.append('g').attr('class', 'v4h-root');

  const lanes = root.append('g').attr('class', 'v4h-lanes').selectAll('g').data(LAYERS).join('g').attr('class', layer => `v4h-lane layer-${layer.id}`);
  lanes.append('rect').attr('x', LANE_X).attr('y', layer => layer.y).attr('width', LANE_W).attr('height', layer => layer.h).attr('rx', 26);
  lanes.append('text').attr('class', 'v4h-lane-title').attr('x', LANE_X + 26).attr('y', layer => layer.y + 32).text(layer => layer.title);
  lanes.append('text').attr('class', 'v4h-lane-note').attr('x', LANE_X + 26).attr('y', layer => layer.y + 52).text(layer => layer.note);

  nodes = NODES.map(node => {
    const saved = map.pos[node.id];
    return {...node, hx: node.x, hy: node.y, x: saved?.x ?? node.x, y: saved?.y ?? node.y, fx: map.pin ? saved?.x : undefined, fy: map.pin ? saved?.y : undefined};
  });
  const byId = new Map(nodes.map(node => [node.id, node]));
  links = EDGES.map(edge => ({...edge, source: byId.get(edge.from), target: byId.get(edge.to)}));

  edgeSel = root.append('g').attr('class', 'v4h-edges').selectAll('g').data(links).join('g').attr('class', link => `v4h-edge k-${link.kind}`);
  edgeSel.append('path').attr('class', 'v4h-base').attr('marker-end', link => `url(#v4h-arrow-${link.kind})`).attr('marker-start', link => link.both ? `url(#v4h-arrow-${link.kind})` : null);
  edgeSel.append('path').attr('class', 'v4h-flow');
  edgeSel.append('path').attr('class', 'v4h-hit').on('mouseenter', (_event, link) => focusEdge(link)).on('mouseleave', unfocus);
  const labels = edgeSel.filter(link => link.label).append('g').attr('class', 'v4h-label');
  labels.append('rect').attr('height', 18).attr('rx', 9).attr('y', -9).attr('x', link => -(link.label.length * 3.1 + 9)).attr('width', link => link.label.length * 6.2 + 18);
  labels.append('text').attr('text-anchor', 'middle').attr('dy', '0.32em').text(link => link.label);

  nodeSel = root.append('g').attr('class', 'v4h-nodes').selectAll('g').data(nodes, node => node.id).join('g')
    .attr('class', node => `v4h-node layer-${node.layer}`).attr('tabindex', 0).attr('role', 'button').attr('aria-label', node => `${node.title}. Open configuration card`)
    .on('click', (_event, node) => openNode(node.id))
    .on('keydown', (event, node) => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); openNode(node.id); } })
    .on('mouseenter', (_event, node) => focusNode(node.id)).on('mouseleave', unfocus)
    .on('focus', (_event, node) => focusNode(node.id)).on('blur', unfocus);
  nodeSel.append('title').text(node => `${node.title} — ${node.sub}`);
  nodeSel.append('rect').attr('class', 'v4h-card').attr('x', -NODE_W / 2).attr('y', -NODE_H / 2).attr('width', NODE_W).attr('height', NODE_H).attr('rx', 16);
  nodeSel.append('path').attr('class', 'v4h-watermark').attr('d', node => node.icon).attr('transform', `translate(${NODE_W / 2 - 52},${NODE_H / 2 - 52}) scale(2)`);
  nodeSel.append('circle').attr('class', 'v4h-numbg').attr('cx', -NODE_W / 2 + 24).attr('cy', -NODE_H / 2 + 24).attr('r', 12);
  nodeSel.append('text').attr('class', 'v4h-num').attr('x', -NODE_W / 2 + 24).attr('y', -NODE_H / 2 + 24).attr('dy', '0.35em').attr('text-anchor', 'middle').text(node => node.id);
  nodeSel.append('text').attr('class', 'v4h-title').attr('x', -NODE_W / 2 + 44).attr('y', -NODE_H / 2 + 24).attr('dy', '0.35em').text(node => shorten(node.title, 22));
  nodeSel.append('text').attr('class', 'v4h-sub').attr('x', -NODE_W / 2 + 16).attr('y', 5).text(node => shorten(node.sub, 31));
  nodeSel.append('text').attr('class', 'v4h-metric').attr('x', -NODE_W / 2 + 16).attr('y', NODE_H / 2 - 13);
  nodeSel.append('text').attr('class', 'v4h-host').attr('x', NODE_W / 2 - 14).attr('y', NODE_H / 2 - 13).attr('text-anchor', 'end').text(node => HOST_TAG[node.host]);
  nodeSel.append('circle').attr('class', 'v4h-status').attr('cx', NODE_W / 2 - 18).attr('cy', -NODE_H / 2 + 24).attr('r', 5);
  nodeSel.call(drag().clickDistance(4)
    .on('start', (event, node) => { if (!event.active) simulation.alphaTarget(0.25).restart(); node.fx = node.x; node.fy = node.y; })
    .on('drag', (event, node) => { node.fx = event.x; node.fy = event.y; })
    .on('end', (event, node) => {
      if (!event.active) simulation.alphaTarget(0);
      if (map.pin) map.pos[node.id] = {x: Math.round(node.x), y: Math.round(node.y)}; else node.fx = node.fy = null;
    }));

  simulation = forceSimulation(nodes).alphaDecay(0.06)
    .force('x', forceX(node => node.hx).strength(map.anchor)).force('y', forceY(node => node.hy).strength(map.anchor))
    .force('collide', forceCollide(NODE_H * 1.05)).on('tick', draw);

  zoomBehavior = zoom().scaleExtent([0.2, 2.5]).on('zoom', event => root.attr('transform', event.transform));
  svg.call(zoomBehavior).on('dblclick.zoom', null);
  applyClasses(); paint(); applyVisibility(); applyFilter(); draw();
}

const neighbours = id => [id, ...links.filter(link => link.from === id || link.to === id).flatMap(link => [link.from, link.to])];
function focus(ids, isHot) {
  root.classed('has-focus', !!ids);
  nodeSel.classed('hot', node => !!ids && ids.includes(node.id));
  edgeSel.classed('hot', link => !!ids && isHot(link));
}
const focusNode = id => focus(neighbours(id), link => link.from === id || link.to === id);
const focusEdge = edge => focus([edge.from, edge.to], link => link === edge);
const unfocus = () => focus(null);
function applyClasses() {
  root.classed('no-labels', !map.labels).classed('animate', map.animate).classed('no-metrics', !map.metrics).classed('no-lanes', !map.lanes);
}
function applyVisibility() {
  nodeSel.style('display', node => visibleLayer(node) ? null : 'none');
  edgeSel.style('display', link => visibleEdge(link) ? null : 'none');
  root.selectAll('.v4h-lane').style('display', layer => map.layers.includes(layer.id) ? null : 'none');
}
function applyFilter() {
  const text = (query.value || '').trim().toLowerCase();
  const hits = new Set(nodes.filter(node => `${node.id} ${node.title} ${node.sub} ${HOST_TAG[node.host]}`.toLowerCase().includes(text)).map(node => node.id));
  nodeSel.classed('faded', node => !!text && !hits.has(node.id));
  edgeSel.classed('faded', link => !!text && !(hits.has(link.from) && hits.has(link.to)));
}
// Status dot, metric line and animated flow follow the live snapshots.
function paint() {
  if (!nodeSel) return;
  const context = {state: live.state, diag: live.diag, inspection: live.inspection, packets: live.packets, now: live.now}, found = new Map();
  nodeSel.each(function (node) {
    const result = statusOf(node.id, context);
    found.set(node.id, result.status);
    const group = select(this);
    group.attr('data-status', result.status);
    group.select('.v4h-metric').text(shorten(result.metric, 22));
  });
  edgeSel.classed('live', link => found.get(link.from) === 'on' && ['on', 'warn'].includes(found.get(link.to)));
}

function openNode(id) { selectedId.value = id; panel.value = 'node'; drawer.value = true; nodeSel.classed('selected', node => node.id === id); }
watch(nodeRequest, id => { if (id && NODES.some(node => node.id === id)) { openNode(id); nodeRequest.value = null; } });
function openSettings() { selectedId.value = null; panel.value = 'map'; drawer.value = true; }
watch(drawer, open => { if (!open) { selectedId.value = null; nodeSel?.classed('selected', false); } });

function fit(animate = true) {
  const box = svgEl.value.getBoundingClientRect(), shown = nodes.filter(visibleLayer);
  if (!shown.length || !box.width) return;
  const pad = 130, x0 = Math.min(...shown.map(node => node.x)) - NODE_W / 2 - pad, x1 = Math.max(...shown.map(node => node.x)) + NODE_W / 2 + pad;
  const y0 = Math.min(...shown.map(node => node.y)) - NODE_H / 2 - pad, y1 = Math.max(...shown.map(node => node.y)) + NODE_H / 2 + pad;
  const k = Math.min(box.width / (x1 - x0), box.height / (y1 - y0), 1.4);
  const transform = zoomIdentity.translate(box.width / 2 - k * (x0 + x1) / 2, box.height / 2 - k * (y0 + y1) / 2).scale(k);
  (animate ? svg.transition().duration(550) : svg).call(zoomBehavior.transform, transform);
}
const zoomBy = factor => svg.transition().duration(220).call(zoomBehavior.scaleBy, factor);
function resetLayout() {
  map.pos = {};
  for (const node of nodes) node.fx = node.fy = null;
  simulation.alpha(0.8).restart(); setTimeout(() => fit(), 500);
}

watch(() => live.state, paint); watch(() => live.diag, paint); watch(() => live.inspection, paint); watch(() => live.packets, paint);
watch(() => live.now, paint);
watch(() => [map.labels, map.animate, map.metrics, map.lanes], applyClasses);
watch(() => [[...map.layers], [...map.kinds]], applyVisibility);
watch(query, applyFilter);
watch(() => map.scale, () => { draw(); });
watch(() => map.anchor, value => { simulation.force('x').strength(value); simulation.force('y').strength(value); simulation.alpha(0.5).restart(); });
watch(() => map.pin, pinned => { if (!pinned) { for (const node of nodes) node.fx = node.fy = null; simulation.alpha(0.6).restart(); } });

function key(event) { if (event.key === 'Escape') drawer.value = false; }
onMounted(async () => {
  await nextTick(); build(); fit(false);
  observer = new ResizeObserver(() => { if (!nodes.some(node => map.pos[node.id])) fit(false); });
  observer.observe(svgEl.value);
  window.addEventListener('keydown', key);
});
onUnmounted(() => { simulation?.stop(); observer?.disconnect(); window.removeEventListener('keydown', key); });
// Small screens get a list instead of the canvas.
const list = computed(() => {
  const context = {state: live.state, diag: live.diag, inspection: live.inspection, packets: live.packets, now: live.now}, text = (query.value || '').trim().toLowerCase();
  const isShown = node => `${node.id} ${node.title} ${node.sub} ${HOST_TAG[node.host]}`.toLowerCase().includes(text);
  return LAYERS.filter(layer => map.layers.includes(layer.id))
    .map(layer => ({...layer, nodes: NODES.filter(node => node.layer === layer.id && isShown(node)).map(node => ({...node, ...statusOf(node.id, context)}))}))
    .filter(layer => layer.nodes.length);
});
const layerOptions = LAYERS.map(layer => ({value: layer.id, title: layer.title}));
const kindOptions = Object.entries(KINDS).map(([value, kind]) => ({value, title: kind.title, color: kind.color}));
const toggle = (list, value) => list.includes(value) ? list.splice(list.indexOf(value), 1) : list.push(value);
</script>

<template>
  <div class="v4h-map">
    <div class="v4h-map-bar">
      <v-text-field v-model="query" class="v4h-search" placeholder="Find a node: mitm, sqlite, client…" :prepend-inner-icon="mdiMagnify" clearable hide-details />
      <div class="v4h-chips"><v-chip v-for="layer in layerOptions" :key="layer.value" size="small" :variant="map.layers.includes(layer.value) ? 'flat' : 'tonal'" :color="map.layers.includes(layer.value) ? 'primary' : undefined" @click="toggle(map.layers, layer.value)">{{ layer.title.split(' · ')[0] }} {{ layer.title.split(' · ')[1] }}</v-chip></div>
      <v-spacer />
      <v-btn :prepend-icon="mdiFitToScreen" @click="fit()">Fit</v-btn>
      <v-btn :prepend-icon="mdiRestore" @click="resetLayout">Reset layout</v-btn>
      <v-btn color="primary" :prepend-icon="mdiTune" @click="openSettings">Configure map</v-btn>
    </div>
    <div class="v4h-list">
      <section v-for="layer in list" :key="layer.id" :class="`layer-${layer.id}`"><h2>{{ layer.title }}</h2>
        <button v-for="node in layer.nodes" :key="node.id" type="button" class="v4h-list-node" @click="openNode(node.id)">
          <v-icon :icon="node.icon" size="22" /><span class="v4h-grow"><strong>{{ node.title }}</strong><small>{{ node.sub }}</small></span>
          <span class="v4h-list-metric"><i class="v4h-dot" :class="node.status"></i>{{ node.metric }}</span>
        </button>
      </section>
    </div>
    <div class="v4h-canvas">
      <svg ref="svgEl" class="v4h-svg" role="group" aria-label="Vpn4Hound component map"></svg>
      <div class="v4h-zoom"><v-btn icon size="small" aria-label="Zoom in" @click="zoomBy(1.35)"><v-icon :icon="mdiMagnifyPlusOutline" /></v-btn><v-btn icon size="small" aria-label="Zoom out" @click="zoomBy(1 / 1.35)"><v-icon :icon="mdiMagnifyMinusOutline" /></v-btn></div>
      <div class="v4h-legend" role="group" aria-label="Flow types">
        <button v-for="kind in kindOptions" :key="kind.value" type="button" :class="{off: !map.kinds.includes(kind.value)}" @click="toggle(map.kinds, kind.value)"><i :style="{background: kind.color}"></i>{{ kind.title }}</button>
      </div>
      <div class="v4h-hint">Click a node to configure it · drag to rearrange · scroll to zoom</div>
    </div>
    <v-navigation-drawer v-model="drawer" location="right" temporary width="520" class="v4h-side">
      <NodeDrawer v-if="panel === 'node' && selected" :node="selected" @close="drawer = false" />
      <div v-else class="v4h-drawer">
        <header class="v4h-drawer-head"><div class="v4h-grow"><h2>Configure map</h2><div class="v4h-muted">Saved in this browser</div></div><v-btn variant="text" @click="drawer = false">Close</v-btn></header>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Display</h3></div>
          <v-switch v-model="map.labels" label="Edge labels" color="primary" inset hide-details />
          <v-switch v-model="map.animate" label="Animate live flows" color="primary" inset hide-details />
          <v-switch v-model="map.metrics" label="Live metric on each node" color="primary" inset hide-details />
          <v-switch v-model="map.lanes" label="Lane backgrounds" color="primary" inset hide-details />
          <v-slider v-model="map.scale" label="Node size" min="0.7" max="1.3" step="0.05" thumb-label hide-details color="primary" class="mt-3" />
        </section>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Layout</h3></div>
          <v-switch v-model="map.pin" label="Keep nodes where I drop them" color="primary" inset hide-details />
          <v-slider v-model="map.anchor" label="Spring strength" min="0.01" max="0.2" step="0.01" thumb-label hide-details color="primary" class="mt-3" />
          <div class="v4h-actions"><v-btn @click="resetLayout">Reset layout</v-btn><v-btn variant="text" @click="resetPrefs('map'); nextTick(() => { applyClasses(); applyVisibility(); draw(); })">Reset all map settings</v-btn></div>
        </section>
        <section class="v4h-panel"><div class="v4h-panel-head"><h3>Layers &amp; flows</h3></div>
          <div class="v4h-chips v4h-wrap"><v-chip v-for="layer in layerOptions" :key="layer.value" :variant="map.layers.includes(layer.value) ? 'flat' : 'tonal'" :color="map.layers.includes(layer.value) ? 'primary' : undefined" @click="toggle(map.layers, layer.value)">{{ layer.title }}</v-chip></div>
          <div class="v4h-chips v4h-wrap mt-2"><v-chip v-for="kind in kindOptions" :key="kind.value" :variant="map.kinds.includes(kind.value) ? 'flat' : 'tonal'" :color="map.kinds.includes(kind.value) ? 'primary' : undefined" @click="toggle(map.kinds, kind.value)">{{ kind.title }}</v-chip></div>
        </section>
      </div>
    </v-navigation-drawer>
  </div>
</template>
