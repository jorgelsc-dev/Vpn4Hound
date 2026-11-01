<template>
  <section class="traffic-view" aria-labelledby="traffic-title">
    <header class="traffic-heading">
      <div>
        <div class="traffic-kicker">VPN4HOUND · INSPECTOR HTTP</div>
        <h1 id="traffic-title">Tráfico descifrado</h1>
        <p>Contenido abierto en Chromium después de TLS. Solicitudes y respuestas del navegador VPN, no paquetes de toda la PC.</p>
      </div>
      <div class="traffic-actions">
        <v-btn variant="tonal" prepend-icon="mdi-web" @click="$router.push('/browser')">Navegador</v-btn>
        <v-btn :disabled="!api" :color="state.recording ? 'warning' : 'success'" variant="tonal" :prepend-icon="state.recording ? 'mdi-pause' : 'mdi-record-circle-outline'" @click="toggleRecording">{{ state.recording ? 'Pausar captura' : 'Reanudar captura' }}</v-btn>
        <v-btn :disabled="!api || !state.entries.length" variant="tonal" prepend-icon="mdi-delete-outline" @click="clear">Borrar captura</v-btn>
      </div>
    </header>
    <div class="traffic-notice">
      <v-icon icon="mdi-information-outline" size="18" />
      <span>Solo memoria · últimas {{ state.limit }} solicitudes · hasta {{ Math.round(state.bodyLimit / 1024) }} KiB por cuerpo. Cabeceras de cookies y autenticación ocultas; las URL y los cuerpos pueden contener datos sensibles. No se ejecuta el HTML capturado.</span>
    </div>
    <p v-if="!api" class="traffic-error" role="status">Esta vista necesita la aplicación Electron. No se capturan datos desde el panel web.</p>
    <p v-if="error" class="traffic-error" role="alert">{{ error }}</p>
    <p v-if="sourceWarning" class="traffic-error" role="status">{{ sourceWarning }}</p>
    <div class="traffic-filters">
      <label class="traffic-search">Buscar solicitudes<input v-model="query" type="search" placeholder="Dominio, URL, estado, tipo de contenido…" /></label>
      <label>Método<select v-model="method"><option value="">Todos</option><option v-for="value in methods" :key="value">{{ value }}</option></select></label>
      <label>Tipo<select v-model="kind"><option value="">Todos</option><option value="Document">Documento</option><option value="Fetch">Fetch</option><option value="XHR">XHR</option><option value="Script">Script</option><option value="Image">Imagen</option><option value="failed">Fallidos</option></select></label>
      <span class="traffic-count" role="status">{{ filtered.length }} / {{ state.entries.length }} solicitudes · {{ state.recording ? 'Capturando' : 'Pausada' }}</span>
    </div>
    <div class="traffic-workspace">
      <div class="traffic-list">
        <table v-if="filtered.length">
          <caption class="sr-only">Solicitudes HTTP del navegador VPN</caption>
          <thead><tr><th scope="col">Hora</th><th scope="col">Método / URL</th><th scope="col">Estado</th><th scope="col">Tamaño</th></tr></thead>
          <tbody>
            <tr v-for="item in filtered" :key="item.id" :class="{ 'traffic-selected': selectedId === item.id }">
              <td>{{ time(item.time) }}<small>Pestaña {{ item.tabId }}</small></td>
              <td><button type="button" class="traffic-request" :aria-pressed="selectedId === item.id" @click="select(item.id)"><span class="traffic-method">{{ item.method }}</span><span class="traffic-url">{{ item.url }}</span></button><small>{{ item.mime || item.type }}{{ item.fromCache ? ' · caché / service worker' : '' }}</small></td>
              <td><span :class="{ 'traffic-failed': item.state === 'failed' || item.status >= 400 }">{{ item.state === 'failed' ? 'Error' : item.status || '…' }}</span></td>
              <td>{{ size(item.size) }}</td>
            </tr>
          </tbody>
        </table>
        <div v-else class="traffic-empty"><v-icon icon="mdi-text-box-search-outline" size="38" /><h2>{{ state.entries.length ? 'Sin coincidencias' : 'Todavía no hay contenido capturado' }}</h2><p>{{ state.entries.length ? 'Cambia los filtros para ver otras solicitudes.' : 'Conecta la VPN y abre o recarga una página en el navegador. Después vuelve aquí. No se recupera tráfico anterior al inicio de la captura.' }}</p><v-btn variant="tonal" @click="$router.push('/browser')">Abrir navegador</v-btn></div>
      </div>
      <aside class="traffic-detail" aria-label="Detalle de la solicitud">
        <div v-if="detail" class="traffic-detail-content">
          <h2>{{ detail.method }} <span>{{ detail.status || detail.state }}</span></h2>
          <p class="traffic-detail-url">{{ detail.url }}</p>
          <p class="traffic-connection">{{ detail.url.startsWith('https:') ? 'HTTPS · contenido en el extremo TLS de Chromium' : 'HTTP · texto claro' }}{{ detail.tls ? ' · ' + detail.tls.protocol : '' }}{{ detail.fromCache ? ' · desde caché / service worker' : '' }}</p>
          <p v-if="detail.tls?.issuer" class="traffic-connection">Emisor TLS: {{ detail.tls.issuer }}</p>
          <p v-if="detail.error" class="traffic-error">{{ detail.error }}</p>
          <div class="traffic-detail-tabs" aria-label="Sección del detalle">
            <button v-for="tab in detailTabs" :key="tab.value" type="button" :aria-pressed="part === tab.value" @click="part = tab.value">{{ tab.label }}</button>
          </div>
          <div v-if="part === 'headers'" class="traffic-headers">
            <p class="traffic-connection">Chromium puede omitir algunas cabeceras sensibles. Los valores de autenticación y cookies expuestos se ocultan.</p>
            <h3>Cabeceras de solicitud</h3><pre>{{ headerText(detail.requestHeaders) }}</pre>
            <h3>Cabeceras de respuesta</h3><pre>{{ headerText(detail.responseHeaders) }}</pre>
          </div>
          <div v-else>
            <label class="traffic-format">Formato<select v-model="format"><option value="text">Texto</option><option value="json">JSON</option><option value="hex">Hex</option></select></label>
            <p v-if="currentBody?.truncated" class="traffic-truncated" role="status">Contenido truncado: se muestran los primeros 64 KiB.</p>
            <pre class="traffic-body">{{ displayedBody }}</pre>
          </div>
        </div>
        <div v-else class="traffic-empty"><v-icon icon="mdi-cursor-default-click-outline" size="32" /><h2>Selecciona una solicitud</h2><p>Inspecciona cabeceras, el cuerpo enviado y la respuesta sin salir de esta vista.</p></div>
      </aside>
    </div>
  </section>
</template>

<script setup>
import { computed, onMounted, onBeforeUnmount, ref } from "vue";
import { bodyText, filterTraffic } from "../utils/trafficInspector.js";

const api = window.sniff4houndDesktop;
const state = ref({ entries: [], sources: [], recording: true, limit: 200, bodyLimit: 65536 });
const query = ref(""), method = ref(""), kind = ref(""), selectedId = ref(""), detail = ref(null), error = ref("");
const part = ref("headers"), format = ref("text");
let unsubscribe, detailVersion = 0, disposed = false;
const detailTabs = [{ value: "headers", label: "Cabeceras" }, { value: "request", label: "Cuerpo enviado" }, { value: "response", label: "Respuesta" }];
const methods = computed(() => [...new Set(state.value.entries.map((item) => item.method))].sort());
const filtered = computed(() => filterTraffic(state.value.entries, query.value, method.value, kind.value));
const sourceWarning = computed(() => [...new Set(state.value.sources.filter((source) => source.error).map((source) => source.error))].join(" "));
const currentBody = computed(() => part.value === "request" ? detail.value?.requestBody : detail.value?.responseBody);
const displayedBody = computed(() => {
  const mime = part.value === "request" ? detail.value?.requestHeaders.find((header) => header.name.toLowerCase() === "content-type")?.value : detail.value?.mime;
  return bodyText(currentBody.value, mime, format.value);
});
const time = (value) => new Date(value).toLocaleTimeString("es-ES");
const size = (value) => value >= 1024 ? `${(value / 1024).toFixed(1)} KiB` : `${value} B`;
const headerText = (values) => values?.map((header) => `${header.name}: ${header.value}`).join("\n") || "Sin cabeceras disponibles.";
async function select(id) {
  selectedId.value = id;
  const version = ++detailVersion;
  try {
    const result = await api.trafficCommand("detail", { id });
    if (!disposed && version === detailVersion) detail.value = result;
  } catch (reason) { if (!disposed) error.value = reason.message; }
}
function apply(value) {
  if (disposed) return;
  state.value = value;
  if (selectedId.value && value.entries.some((item) => item.id === selectedId.value)) select(selectedId.value);
  else { detailVersion++; selectedId.value = ""; detail.value = null; }
}
async function run(action, payload) {
  try { apply(await api.trafficCommand(action, payload)); error.value = ""; }
  catch (reason) { if (!disposed) error.value = reason.message; }
}
const toggleRecording = () => run("record", { enabled: !state.value.recording });
const clear = () => run("clear");
onMounted(() => {
  if (!api?.trafficCommand) return;
  unsubscribe = api.onTrafficState(apply);
  run("state");
});
onBeforeUnmount(() => { disposed = true; detailVersion++; unsubscribe?.(); });
</script>

<style scoped>
.traffic-view { padding: 24px; color: var(--text-main, #e2e8f0); }
.traffic-heading { display: flex; align-items: start; justify-content: space-between; flex-wrap: wrap; gap: 20px; margin-bottom: 18px; }
.traffic-kicker { color: #51d9cc; font-size: 11px; letter-spacing: .16em; }
h1 { font-size: 28px; margin: 6px 0; } h2 { font-size: 17px; } h3 { font-size: 13px; margin: 18px 0 10px; }
.traffic-heading p, .traffic-empty p { color: #9aaabc; max-width: 740px; font-size: 13px; line-height: 1.6; }
.traffic-actions { display: flex; flex-wrap: wrap; gap: 8px; }
.traffic-notice { display: flex; align-items: start; gap: 10px; padding: 12px 14px; border: 1px solid #29474a; background: #142225; border-radius: 9px; font-size: 12px; color: #aed3d1; line-height: 1.6; }
.traffic-error, .traffic-truncated { padding: 10px; margin-top: 10px; color: #ffc479; background: #342a1e; border-radius: 6px; font-size: 12px; }
.traffic-filters { display: flex; flex-wrap: wrap; align-items: end; gap: 12px; margin: 18px 0; }
label { display: flex; flex-direction: column; gap: 6px; color: #a7b7c7; font-size: 12px; }
input, select { border: 1px solid #3a4552; border-radius: 6px; background: #181e26; color: #e2e8f0; padding: 9px 10px; min-height: 38px; }
.traffic-search { flex: 1; min-width: 220px; } .traffic-count { color: #9aaabc; font-size: 12px; padding-bottom: 10px; }
.traffic-workspace { display: grid; grid-template-columns: minmax(360px, 1fr) minmax(350px, 1fr); min-height: 480px; border: 1px solid #303a46; border-radius: 10px; overflow: hidden; background: #14191f; }
.traffic-list { overflow: auto; max-height: calc(100vh - 330px); min-height: 480px; }
table { width: 100%; border-collapse: collapse; font-size: 12px; text-align: left; }
th { position: sticky; top: 0; z-index: 1; background: #202730; color: #a5b6c8; font-weight: 500; padding: 12px; }
td { padding: 10px 12px; border-bottom: 1px solid #27303b; vertical-align: top; }
td:first-child, td:last-child { white-space: nowrap; }
small { display: block; color: #9aabbd; font-size: 10px; margin-top: 5px; }
.traffic-request { display: flex; align-items: baseline; gap: 8px; text-align: left; width: 100%; }
.traffic-method { color: #55ddcd; font-family: var(--font-mono); font-size: 11px; }
.traffic-url { overflow-wrap: anywhere; word-break: break-word; }
.traffic-selected { background: #253247; } .traffic-failed { color: #ffab9c; }
.traffic-detail { border-left: 1px solid #303a46; min-width: 0; max-height: calc(100vh - 330px); min-height: 480px; overflow: auto; }
.traffic-detail-content { padding: 20px; } .traffic-detail h2 span { color: #55ddcd; }
.traffic-detail-url { font-family: var(--font-mono); font-size: 12px; overflow-wrap: anywhere; margin: 12px 0; }
.traffic-connection { font-size: 11px; color: #97b8b2; margin: 8px 0; }
.traffic-detail-tabs { display: flex; gap: 8px; margin: 20px 0; flex-wrap: wrap; }
.traffic-detail-tabs button { padding: 8px 12px; font-size: 12px; border: 1px solid #3a4552; border-radius: 6px; }
.traffic-detail-tabs button[aria-pressed="true"] { background: #34304d; color: #d7c2ff; border-color: #8c71ce; }
.traffic-format { flex-direction: row; align-items: center; gap: 12px; margin-bottom: 12px; }
pre { background: #0e1319; border: 1px solid #293442; border-radius: 7px; padding: 14px; white-space: pre-wrap; overflow-wrap: anywhere; word-break: break-word; font-size: 12px; font-family: var(--font-mono, monospace); line-height: 1.65; color: #d2dfeb; }
.traffic-body { min-height: 220px; }
.traffic-empty { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 16px; padding: 46px 24px; text-align: center; min-height: 400px; color: #9aaabc; }
button:focus-visible, input:focus-visible, select:focus-visible { outline: 2px solid #55ddcd; outline-offset: 3px; }
.sr-only { position: absolute; width: 1px; height: 1px; padding: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
@media (max-width: 1050px) { .traffic-workspace { grid-template-columns: 1fr; } .traffic-detail { border-left: 0; border-top: 1px solid #303a46; max-height: 650px; } .traffic-list { min-height: 260px; max-height: 400px; } }
@media (max-width: 600px) { .traffic-view { padding: 14px; } .traffic-heading h1 { font-size: 23px; } }
</style>
