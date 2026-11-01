<template>
  <section class="browser" aria-label="Navegador web Vpn4hound">
    <div class="browser-tabs" role="tablist" aria-label="Pestañas del navegador">
      <div v-for="tab in state.tabs" :key="tab.id" class="browser-tab" :class="{ selected: tab.id === state.activeId }">
        <button role="tab" :aria-selected="tab.id === state.activeId" :title="tab.title" @click="command('select', { id: tab.id })">
          <v-icon :icon="tab.loading ? 'mdi-loading' : 'mdi-web'" size="16" :class="{ spinning: tab.loading }" />
          <span>{{ tab.title }}</span>
        </button>
        <button :aria-label="`Cerrar ${tab.title}`" title="Cerrar pestaña" @click="command('close', { id: tab.id })">×</button>
      </div>
      <button class="tool" aria-label="Nueva pestaña" title="Nueva pestaña (Ctrl+T)" @click="command('new')">＋</button>
    </div>

    <form class="browser-toolbar" aria-label="Navegación" @submit.prevent="navigate">
      <button type="button" class="tool" aria-label="Atrás" title="Atrás" :disabled="!active.canGoBack" @click="command('back')">←</button>
      <button type="button" class="tool" aria-label="Adelante" title="Adelante" :disabled="!active.canGoForward" @click="command('forward')">→</button>
      <button type="button" class="tool" :aria-label="active.loading ? 'Detener' : 'Recargar'" :title="active.loading ? 'Detener' : 'Recargar'" @click="command(active.loading ? 'stop' : 'reload')">{{ active.loading ? '×' : '↻' }}</button>
      <button type="button" class="tool" aria-label="Inicio" title="Inicio" @click="command('home')"><v-icon icon="mdi-home-outline" size="20" /></button>
      <div class="address-bar">
        <v-icon :icon="active.url?.startsWith('https:') ? 'mdi-lock-outline' : 'mdi-magnify'" size="17" />
        <input ref="addressInput" v-model="address" aria-label="Buscar o introducir dirección web" placeholder="Buscar o introducir dirección web" autocomplete="off" spellcheck="false" @focus="$event.target.select()" />
        <button class="go" type="submit" aria-label="Ir a la dirección">→</button>
      </div>
      <button type="button" class="tool" aria-label="Herramientas de desarrollo" title="Herramientas de desarrollo" @click="command('devtools')"><v-icon icon="mdi-code-braces" size="19" /></button>
    </form>

    <div class="connection-bar">
      <span class="connection-chip" :class="state.vpn.status"><v-icon icon="mdi-shield-lock-outline" size="15" />{{ vpnLabel }}</span>
      <button :title="state.vpn.peer || 'Seleccionar archivo del peer VPN'" :disabled="['connected', 'connecting'].includes(state.vpn.status)" @click="command('choose-peer')">{{ state.vpn.peer || 'Seleccionar peer' }}</button>
      <button class="connect" @click="command(['connected', 'connecting'].includes(state.vpn.status) ? 'disconnect' : 'connect')">{{ ['connected', 'connecting'].includes(state.vpn.status) ? 'Desconectar' : 'Conectar VPN' }}</button>
      <span class="connection-divider" />
      <button class="ca-button" :class="{ trusted: state.ca.loaded }" :title="state.ca.loaded ? `${state.ca.subject}\nSHA-256: ${state.ca.fingerprint}` : 'Seleccionar la CA pública de tu VPN'" @click="command('choose-ca')"><v-icon icon="mdi-certificate-outline" size="15" />{{ state.ca.loaded ? 'CA VPN aceptada' : 'Importar CA VPN' }}</button>
      <span class="connection-copy" role="status">{{ error || state.vpn.message }}</span>
    </div>

    <div class="credential-toolbar" aria-label="Obtener archivos de la VPN">
      <button class="credential-button" :disabled="Boolean(exportBusy)" aria-label="Obtener peer" @click="command('export-peer')"><v-icon icon="mdi-account-key-outline" size="17" />{{ exportBusy === 'export-peer' ? 'Obteniendo peer…' : 'Obtener peer' }}</button>
      <button class="credential-button" :disabled="Boolean(exportBusy)" aria-label="Obtener CA" @click="command('export-ca')"><v-icon icon="mdi-certificate-outline" size="17" />{{ exportBusy === 'export-ca' ? 'Obteniendo CA…' : 'Obtener CA' }}</button>
      <span>Guardar desde el servidor para importar después.</span>
    </div>
    <form v-if="peerSetup" class="peer-export-form" aria-label="Configurar exportación de peer" novalidate @submit.prevent="submitPeerExport">
      <template v-if="availablePeers.length">
        <label for="export-peer-name">Peer a exportar</label>
        <select id="export-peer-name" v-model="exportPeerName" aria-label="Peer a exportar" required><option v-for="name in availablePeers" :key="name" :value="name">{{ name }}</option></select>
      </template>
      <template v-else>
        <span>No hay un peer exportable. Crea uno:</span>
        <label class="peer-field" for="export-peer-new-name">Nombre del peer
          <input id="export-peer-new-name" v-model="exportPeerName" aria-label="Nombre del nuevo peer" :aria-invalid="Boolean(peerErrors.name)" :aria-describedby="peerErrors.name ? 'export-name-error' : undefined" placeholder="electron" maxlength="64" :disabled="Boolean(exportBusy)" @input="peerErrors.name = ''" />
          <small v-if="peerErrors.name" id="export-name-error" role="alert">{{ peerErrors.name }}</small>
        </label>
        <label class="peer-field peer-field--host" for="export-peer-host">Dirección del servidor (IP o dominio)
          <input id="export-peer-host" ref="peerHostInput" v-model="exportHost" aria-label="Dirección del servidor VPN" :aria-invalid="Boolean(peerErrors.host)" :aria-describedby="peerErrors.host ? 'export-host-error' : 'export-host-help'" placeholder="IP o dominio, no el puerto" :disabled="Boolean(exportBusy)" @input="peerErrors.host = ''; suggestedAddress = false" />
          <small v-if="peerErrors.host" id="export-host-error" role="alert">{{ peerErrors.host }}</small>
          <small v-else id="export-host-help" class="peer-field-help">{{ suggestedAddress ? 'Dirección LAN/de escucha detectada en este servidor. Puedes cambiarla.' : 'Ejemplo: vpn.ejemplo.com. El número 51821 va en Puerto.' }}</small>
        </label>
        <label class="peer-field peer-field--port" for="export-peer-port">Puerto UDP
          <input id="export-peer-port" v-model="exportPort" aria-label="Puerto UDP de la VPN" :aria-invalid="Boolean(peerErrors.port)" :aria-describedby="peerErrors.port ? 'export-port-error' : undefined" inputmode="numeric" maxlength="5" :disabled="Boolean(exportBusy)" @input="peerErrors.port = ''" />
          <small v-if="peerErrors.port" id="export-port-error" role="alert">{{ peerErrors.port }}</small>
        </label>
      </template>
      <button type="submit" class="credential-button" :disabled="Boolean(exportBusy)">{{ exportBusy === 'export-peer' ? 'Creando / exportando…' : availablePeers.length ? 'Obtener peer seleccionado' : 'Crear y obtener peer' }}</button>
      <button type="button" :disabled="Boolean(exportBusy)" @click="peerSetup = false">Cancelar</button>
    </form>
    <div v-if="exportMessage" class="export-message" :class="{ 'export-message--error': exportHasError }" :role="exportHasError ? 'alert' : 'status'">
      <span>{{ exportMessage }}<template v-if="exportHasError && state.vpn.status === 'connected'"> La VPN sigue conectada.</template></span>
      <button type="button" aria-label="Cerrar aviso de exportación" title="Cerrar aviso" @click="exportMessage = ''">×</button>
    </div>
    <div ref="viewport" class="browser-viewport" aria-label="Contenido de la página">
      <div v-if="!desktop" class="start-page"><h1>Abre el navegador en Electron</h1><p>Las páginas web se ejecutan en el motor Chromium aislado de la aplicación.</p></div>
      <div v-else-if="active.error" class="start-page">
        <v-icon icon="mdi-shield-alert-outline" size="52" color="warning" />
        <h1>{{ state.vpn.status === 'connected' ? 'No se pudo abrir la página' : 'Conecta tu VPN para navegar' }}</h1>
        <p>{{ error || state.vpn.message || active.error }}</p>
        <p v-if="!state.vpn.peer" class="setup-copy">Importa tu peer JSON. El cliente del navegador usa una red aislada y admite el servidor VPN de esta misma PC.</p>
        <button class="primary" @click="command(state.vpn.status === 'connected' ? 'reload' : 'connect')">{{ state.vpn.status === 'connected' ? 'Reintentar' : state.vpn.peer ? 'Conectar VPN' : 'Importar peer y conectar' }}</button>
      </div>
      <div v-else-if="!active.url || active.url === 'about:blank'" class="start-page">
        <div class="browser-mark"><v-icon icon="mdi-web" size="48" /></div>
        <span class="eyebrow">VPN4HOUND BROWSER</span>
        <h1>Tu navegador, dentro de la VPN.</h1>
        <p>Pestañas independientes, navegación protegida y confianza en la CA de tu VPN.</p>
        <form class="start-search" @submit.prevent="navigate"><v-icon icon="mdi-magnify" size="21" /><input v-model="address" aria-label="Buscar en la web" placeholder="Busca en la web o escribe una URL" /><button type="submit" aria-label="Buscar">→</button></form>
        <div class="quick-links"><button @click="navigateTo('https://duckduckgo.com')">DuckDuckGo</button><button @click="navigateTo('https://example.com')">Example.com</button></div>
        <p class="privacy-note">{{ state.vpn.status === 'connected' ? 'Túnel IPv4 aislado activo. Las páginas usan el proxy del túnel, sin modificar las rutas de la PC.' : 'Sin VPN conectada no se enviarán solicitudes web.' }}<br />{{ state.ca.loaded ? 'La CA seleccionada solo se aplica a este navegador.' : 'Importa la CA pública de la VPN para las conexiones HTTPS inspeccionadas.' }}</p>
      </div>
    </div>
    <div class="browser-footer"><span>{{ active.loading ? 'Cargando…' : active.url === 'about:blank' ? 'Nueva pestaña' : active.url }}</span><span>Chromium · sesión aislada · {{ state.tabs.length }} pestaña{{ state.tabs.length === 1 ? '' : 's' }}</span></div>
  </section>
</template>

<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import store from "../state/appStore";
import { peerExportFields } from "../utils/peerExport";

const api = window.sniff4houndDesktop;
const desktop = Boolean(api?.browserCommand);
const state = ref({ tabs: [], activeId: "", vpn: { status: "disconnected", message: "" }, ca: { loaded: false } });
const active = computed(() => state.value.tabs.find((tab) => tab.id === state.value.activeId) || {});
const vpnLabel = computed(() => ({ connected: "VPN conectada", connecting: "Conectando…", disconnected: "VPN desconectada", error: "VPN sin conexión" })[state.value.vpn.status]);
const address = ref("");
const error = ref("");
const exportBusy = ref("");
const exportMessage = ref("");
const exportHasError = ref(false);
const peerSetup = ref(false);
const availablePeers = ref([]);
const exportPeerName = ref("electron");
const exportHost = ref("");
const exportPort = ref("51821");
const suggestedAddress = ref(false);
const peerErrors = ref({});
const peerHostInput = ref(null);
const viewport = ref(null);
const addressInput = ref(null);
let unsubscribe = () => {}, observer, frame, disposed = false;

function applyState(value) {
  if (disposed || !value) return;
  const previous = active.value;
  state.value = value;
  const current = active.value;
  if (previous.id !== current.id || previous.url !== current.url) address.value = current.url === "about:blank" ? "" : current.url || "";
  error.value = value.commandError || "";
  if (value.focusAddress) nextTick(() => addressInput.value?.focus());
}
async function command(action, payload = {}) {
  if (!desktop) return;
  const exporting = ["export-peer", "export-ca"].includes(action);
  if (exporting && exportBusy.value) return;
  if (exporting) {
    exportBusy.value = action;
    exportHasError.value = false;
    exportMessage.value = "Esperando autorización del sistema. Después se abrirá Guardar como…";
  }
  try {
    const result = await api.browserCommand(action, payload);
    applyState(result);
    if (exporting) {
      exportMessage.value = result.commandMessage || result.commandError || "";
      exportHasError.value = Boolean(result.commandError) && !result.needsPeerSetup;
      if (result.needsPeerSetup) {
        availablePeers.value = result.availablePeers || [];
        exportPeerName.value = availablePeers.value[0] || exportPeerName.value || "electron";
        if (!exportHost.value && result.suggestedHost) {
          exportHost.value = result.suggestedHost;
          exportPort.value = String(result.suggestedPort || 51821);
          suggestedAddress.value = true;
        }
        peerSetup.value = true;
      } else if (result.exportSaved) peerSetup.value = false;
    }
    if (["choose-peer", "choose-ca", "connect", "export-peer", "export-ca"].includes(action)) {
      await nextTick();
      updateBounds();
    }
  } catch (reason) {
    error.value = reason.message || "No se pudo ejecutar la acción del navegador.";
    if (exporting) { exportMessage.value = error.value; exportHasError.value = true; }
  }
  finally { if (exporting) { exportBusy.value = ""; updateBounds(); } }
}
function submitPeerExport() {
  if (exportBusy.value) return;
  if (availablePeers.value.length) return command("export-peer", { name: exportPeerName.value });
  const result = peerExportFields(exportPeerName.value, exportHost.value, exportPort.value);
  peerErrors.value = result.errors;
  if (!result.payload) {
    exportHasError.value = true;
    exportMessage.value = "No se ha ejecutado el comando. Corrige los campos indicados para crear y guardar el peer.";
    if (result.errors.host) nextTick(() => peerHostInput.value?.focus());
    return;
  }
  command("export-peer", result.payload);
}
function navigate() { if (address.value.trim()) command("navigate", { url: address.value }); }
function navigateTo(url) { address.value = url; navigate(); }
function updateBounds() {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(() => {
    if (disposed || !viewport.value || !desktop) return;
    const { x, y, width, height } = viewport.value.getBoundingClientRect();
    const overlayOpen = store.state.commandPaletteOpen || store.state.authPromptOpen || store.state.shutdownPending;
    api.browserCommand("bounds", { x, y, width, height, visible: !document.hidden && !overlayOpen }).catch(() => {});
  });
}
function shortcuts(event) {
  if (!(event.ctrlKey || event.metaKey)) return;
  const key = event.key.toLowerCase();
  if (!["l", "t", "w"].includes(key)) return;
  event.preventDefault();
  if (key === "l") addressInput.value?.focus();
  else command(key === "t" ? "new" : "close", { id: state.value.activeId });
}
watch(() => [store.state.commandPaletteOpen, store.state.authPromptOpen, store.state.shutdownPending], updateBounds);
onMounted(async () => {
  if (!desktop) return;
  unsubscribe = api.onBrowserState(applyState);
  await command("attach");
  if (disposed) return;
  observer = new ResizeObserver(updateBounds);
  observer.observe(viewport.value);
  window.addEventListener("resize", updateBounds);
  window.addEventListener("scroll", updateBounds, true);
  document.addEventListener("visibilitychange", updateBounds);
  window.addEventListener("keydown", shortcuts);
  updateBounds();
  addressInput.value?.focus();
});
onBeforeUnmount(() => {
  disposed = true;
  unsubscribe(); observer?.disconnect(); cancelAnimationFrame(frame);
  window.removeEventListener("resize", updateBounds);
  window.removeEventListener("scroll", updateBounds, true);
  document.removeEventListener("visibilitychange", updateBounds);
  window.removeEventListener("keydown", shortcuts);
  if (desktop) api.browserCommand("hide").catch(() => {});
});
</script>

<style scoped>
.browser { height: var(--app-canvas-height, calc(100dvh - 48px)); min-height: 420px; display: flex; flex-direction: column; background: #101318; color: #e6edf6; overflow: hidden; }
button, input { font: inherit; }
button { cursor: pointer; color: inherit; border: 0; background: transparent; border-radius: 7px; }
button:hover { background: #ffffff12; }
button:focus-visible, input:focus-visible { outline: 2px solid #a78bfa; outline-offset: 2px; }
button:disabled { opacity: .35; cursor: default; }
.browser-tabs { display: flex; align-items: center; gap: 5px; height: 43px; flex-shrink: 0; padding: 6px 10px 0; background: #111318; overflow-x: auto; }
.browser-tab { display: flex; align-items: center; min-width: 130px; max-width: 230px; flex: 0 1 230px; height: 36px; border-radius: 9px 9px 0 0; color: #9da9ba; }
.browser-tab.selected { background: #242832; color: #f5f7fc; box-shadow: inset 0 2px #a78bfa; }
.browser-tab > button:first-child { display: flex; gap: 8px; align-items: center; min-width: 0; flex: 1; padding: 9px 12px; font-size: 12px; }
.browser-tab span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.browser-tab > button:last-child { padding: 1px 8px; margin-right: 5px; font-size: 19px; }
.tool { display: inline-flex; align-items: center; justify-content: center; width: 34px; height: 34px; font-size: 22px; flex-shrink: 0; }
.browser-toolbar { display: flex; align-items: center; gap: 5px; padding: 9px 12px; background: #242832; }
.address-bar { display: flex; align-items: center; gap: 10px; flex: 1; background: #11151b; border: 1px solid #3a404e; border-radius: 9px; padding-left: 12px; margin: 0 8px; color: #9aa9bb; }
.address-bar:focus-within { border-color: #a78bfa; box-shadow: 0 0 0 2px #a78bfa22; }
.address-bar input { width: 100%; min-width: 60px; height: 36px; outline: none; color: #eef3fb; }
input { border: 0; background: transparent; }
.go { padding: 4px 13px; font-size: 21px; }
.connection-bar { display: flex; align-items: center; gap: 9px; min-height: 39px; padding: 5px 14px; border-bottom: 1px solid #29303a; background: #191d25; font-size: 11px; flex-shrink: 0; }
.connection-bar button { padding: 5px 7px; white-space: nowrap; }
.connection-chip, .ca-button { display: inline-flex; align-items: center; gap: 5px; white-space: nowrap; }
.connection-chip { color: #e7b866; }
.connection-chip.connected, .trusted { color: #61dfbc; }
.connect { background: #a78bfa1a; color: #c6b4ff; }
.connection-divider { height: 18px; width: 1px; background: #3a4050; }
.connection-copy { color: #a5afbf; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.credential-toolbar, .peer-export-form { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; padding: 7px 14px; border-bottom: 1px solid #29303a; background: #161b23; flex-shrink: 0; font-size: 12px; }
.credential-toolbar > span, .peer-export-form > span { color: #8e9bb0; font-size: 11px; }
.credential-button { display: inline-flex; gap: 6px; align-items: center; border: 1px solid #51446e; background: #a78bfa12; color: #cfbcff; padding: 6px 10px; }
.peer-export-form { align-items: flex-start; }
.peer-export-form > span, .peer-export-form > button { margin-top: 21px; }
.peer-export-form input, .peer-export-form select { height: 32px; padding: 0 10px; border: 1px solid #41475a; border-radius: 6px; color: #eef3fb; background: #11151b; min-width: 80px; width: 100%; }
.peer-field { display: flex; flex-direction: column; gap: 5px; width: 160px; color: #becadc; font-size: 11px; }
.peer-field--host { width: min(320px, 100%); }
.peer-field--port { width: 90px; }
.peer-field small { color: #ffaaaa; font-size: 11px; line-height: 1.5; }
.peer-field .peer-field-help { color: #93a2b8; }
.peer-field input[aria-invalid="true"] { border-color: #ff8888; box-shadow: 0 0 0 1px #ff888833; }
.export-message { display: flex; align-items: start; gap: 12px; color: #c7d7e7; background: #202631; padding: 8px 14px; font-size: 12px; line-height: 1.6; border-bottom: 1px solid #394454; flex-shrink: 0; overflow-wrap: anywhere; }
.export-message > span { flex: 1; }
.export-message > button { font-size: 20px; line-height: 1; padding: 0 5px; }
.export-message--error { color: #ffd0d0; background: #51292e; border-color: #a34f59; }
.browser-viewport { position: relative; min-height: 0; flex: 1; background: radial-gradient(ellipse at 50% 25%, #34305833, transparent 65%), #101318; }
.start-page { height: 100%; overflow: auto; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 32px 24px; text-align: center; }
.browser-mark { display: grid; place-items: center; background: linear-gradient(140deg, #b091ff22, #35d6d522); border: 1px solid #9e86e94a; border-radius: 24px; height: 88px; width: 88px; margin-bottom: 22px; color: #b69aff; }
.eyebrow { font-size: 10px; letter-spacing: 3px; color: #a58ccf; }
h1 { font-size: clamp(22px, 2.7vw, 36px); font-weight: 650; margin: 13px 0 9px; letter-spacing: -.7px; }
p { color: #929fb3; font-size: 13px; line-height: 1.8; max-width: 650px; }
.start-search { display: flex; align-items: center; gap: 13px; background: #202631; border: 1px solid #41475a; border-radius: 13px; width: min(620px, 90%); margin: 27px 0 18px; padding: 8px 15px; color: #b8a0f7; box-shadow: 0 8px 35px #0003; }
.start-search input { flex: 1; min-width: 50px; height: 37px; color: #e6edf6; font-size: 14px; }
.start-search button { font-size: 24px; padding: 4px 8px; }
.quick-links { display: flex; gap: 12px; }
.quick-links button { padding: 9px 17px; border: 1px solid #333b49; font-size: 12px; }
.privacy-note { font-size: 11px; margin-top: 27px; color: #778599; }
.primary { background: #8c69d6; color: white; padding: 10px 22px; margin-top: 20px; }
.browser-footer { display: flex; justify-content: space-between; gap: 12px; height: 25px; flex-shrink: 0; padding: 5px 13px; font-size: 10px; color: #7d8a9e; border-top: 1px solid #252c37; }
.browser-footer span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.spinning { animation: rotate 1s linear infinite; }
@keyframes rotate { to { transform: rotate(360deg); } }
@media (max-width: 1000px) { .connection-copy { display: none; } }
</style>
