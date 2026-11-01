// Run after building frontend: xvfb-run -a env -u ELECTRON_RUN_AS_NODE
//   desktop/node_modules/.bin/electron desktop/tests/browser-native.cjs --no-sandbox --ozone-platform=x11
// All web requests stay on local fixture servers. VPN status is injected: this
// checks Chromium/CA/UI behaviour, not a real privileged tunnel or remote peer.
const { app, BrowserWindow, WebContentsView, session, protocol, ipcMain } = require("electron");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const http = require("node:http");
const https = require("node:https");
const { execFileSync, spawn } = require("node:child_process");
const { createBrowserController, normalizeBrowserUrl, certificateFromVpnCa } = require("../lib/browser");
const { createTrafficInspector } = require("../lib/traffic-inspector");
const { configureGraphics } = require("../lib/graphics");
const { exportArguments, collectCredentialExport, validateExportContent, saveCredential } = require("../lib/credential-export");
const { X509Certificate } = require("node:crypto");

protocol.registerSchemesAsPrivileged([{ scheme: "app", privileges: { standard: true, secure: true, supportFetchAPI: true } }]);
// Exercise the actual unprivileged Linux graphics policy, not an unrelated
// test-only rendering configuration. --no-sandbox is only an Xvfb test flag.
configureGraphics({ app, platform: process.platform, euid: 1000 });
app.commandLine.appendSwitch("host-resolver-rules", "MAP *.vpn-browser.test 127.0.0.1");
app.commandLine.appendSwitch("no-proxy-server");
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "vpn4hound-browser-test-"));
app.setPath("userData", path.join(scratch, "profile"));
let win, controller, web, tls;
let gpuCrashes = 0;
app.on("child-process-gone", (_event, details) => { if (details.type === "GPU" && details.reason !== "clean-exit") gpuCrashes++; });
const watchdog = setTimeout(() => { console.error("FAIL: native browser test timed out"); app.exit(1); }, 45000);
const close = async () => {
  clearTimeout(watchdog);
  controller?.dispose();
  if (win && !win.isDestroyed()) win.destroy();
  web?.closeAllConnections(); tls?.closeAllConnections();
  web?.close(); tls?.close();
};
async function until(check, message) {
  const deadline = Date.now() + 8000;
  while (Date.now() < deadline) {
    if (await check()) return;
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
  throw new Error(message);
}
const script = (code) => win.webContents.executeJavaScript(code);
const click = (label) => script(`document.querySelector('[aria-label="${label}"]').click()`);
const onScreen = (view) => view.getBounds().x < win.getContentSize()[0];

app.whenReady().then(async () => {
  assert.equal(normalizeBrowserUrl("vpn testing"), "https://duckduckgo.com/?q=vpn%20testing");
  assert.equal(normalizeBrowserUrl("example.com"), "https://example.com/");
  assert.equal(normalizeBrowserUrl("localhost:8080"), "http://localhost:8080/");
  for (const url of ["file:///etc/passwd", "javascript:alert(1)", "https://user:pass@example.com"]) {
    assert.throws(() => normalizeBrowserUrl(url));
  }
  execFileSync("python3", ["-c", `from pathlib import Path
from vpn4hound.mitm.ca import CA
import sys
ca = CA(Path(sys.argv[1]))
ca.server_context("browser.vpn-browser.test")
`, path.join(scratch, "ca")], { cwd: path.resolve(__dirname, "../..") });
  const caPem = fs.readFileSync(path.join(scratch, "ca", "ca.pem"));
  const leaf = fs.readFileSync(path.join(scratch, "ca", "hosts", "browser.vpn-browser.pem"));
  const ca = new X509Certificate(caPem);
  assert(certificateFromVpnCa({ hostname: "browser.vpn-browser.test", certificate: { data: leaf } }, ca));
  assert(!certificateFromVpnCa({ hostname: "wrong.vpn-browser.test", certificate: { data: leaf } }, ca));
  assert(!certificateFromVpnCa({ hostname: "browser.vpn-browser.test", certificate: { data: leaf } }, ca, Date.now() + 1000 * 86400 * 1000));
  const exportHome = path.join(scratch, "server");
  execFileSync("python3", ["-m", "vpn4hound.cli", "init", "--listen", "192.0.2.44:51821"], { cwd: path.resolve(__dirname, "../.."), env: { ...process.env, VPN4HOUND_HOME: exportHome } });

  let hits = 0;
  web = http.createServer((req, res) => {
    hits++;
    if (req.url === "/never-respond") return;
    if (req.url === "/redirect") { res.writeHead(302, { Location: "/" }); res.end(); return; }
    res.end('<title>VPN test page</title><h1>Page loaded in Chromium</h1>');
  });
  await new Promise((resolve) => web.listen(0, "127.0.0.1", resolve));
  tls = https.createServer({ key: fs.readFileSync(path.join(scratch, "ca", "hosts", "browser.vpn-browser.key")), cert: leaf }, (req, res) => {
    if (req.url === "/inspect") {
      req.resume();
      req.on("end", () => { res.setHeader("Content-Type", "application/json"); res.setHeader("Set-Cookie", "private-session=do-not-expose; Secure"); res.end(JSON.stringify({ message: "Respuesta HTTPS descifrada", html: "<script>window.capturedHtmlExecuted=true</script>" })); });
    } else res.end("<title>MITM trusted</title><h1>VPN CA verified</h1>");
  });
  await new Promise((resolve) => tls.listen(0, "127.0.0.1", resolve));
  const dist = path.resolve(__dirname, "../frontend/dist");
  const mime = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".woff2": "font/woff2", ".woff": "font/woff", ".png": "image/png", ".svg": "image/svg+xml" };
  protocol.handle("app", (request) => {
    const file = path.resolve(dist, "." + decodeURIComponent(new URL(request.url).pathname));
    if (!file.startsWith(dist + path.sep) || !fs.existsSync(file)) return new Response("missing", { status: 404 });
    return new Response(fs.readFileSync(file), { headers: { "Content-Type": mime[path.extname(file)] || "application/octet-stream" } });
  });
  win = new BrowserWindow({ width: 1440, height: 920, webPreferences: { preload: path.resolve(__dirname, "../preload.js"), sandbox: true, contextIsolation: true } });
  let vpn = { status: "disconnected", message: "Local test: no actual VPN route changes", peer: "test-peer.json" };
  const inspector = createTrafficInspector({ onChange: (state) => { if (!win.isDestroyed()) win.webContents.send("desktop-traffic:state", state); } });
  controller = createBrowserController({ WebContentsView, session, inspector, getWindow: () => win, getVpn: () => vpn, onState: (state) => win.webContents.send("desktop-browser:state", state), loadTimeoutMs: 1500 });
  ipcMain.handle("desktop-traffic:command", (_event, action, payload) => inspector.command(action, payload));
  let exportInvocations = 0;
  let cancelNextExport = false;
  ipcMain.handle("desktop-browser:command", async (_event, action, payload) => {
    if (action === "export-peer" || action === "export-ca") {
      if (cancelNextExport) {
        cancelNextExport = false;
        controller.command("hide");
        return { ...controller.snapshot(), commandError: "Exportación cancelada o autorización administrativa no concedida." };
      }
      exportInvocations++;
      const kind = action === "export-ca" ? "ca" : "peer";
      const child = spawn("python3", exportArguments(kind, payload, exportHome), { cwd: path.resolve(__dirname, "../.."), stdio: ["pipe", "pipe", "pipe"] });
      const result = await collectCredentialExport(child);
      if (!result.ok) return { ...controller.snapshot(), commandError: result.message, needsPeerSetup: true, availablePeers: result.peers || [], suggestedHost: result.suggestedHost, suggestedPort: result.suggestedPort };
      validateExportContent(kind, result);
      const file = path.join(scratch, result.filename);
      saveCredential(file, result.content);
      return { ...controller.snapshot(), commandMessage: `Archivo guardado: ${file}`, exportSaved: true };
    }
    return controller.command(action, payload);
  });
  ipcMain.handle("desktop-http:request", () => ({ status: 200, body: JSON.stringify({ require_auth: false, authenticated: true }) }));
  ipcMain.handle("desktop-http:stream-open", () => ({ ok: true }));
  ipcMain.handle("desktop-http:stream-close", () => ({ ok: true }));
  await win.loadURL("app://shell/index.html?api_base=https%3A%2F%2Fruntime.test#/browser");
  await until(() => script("Boolean(document.querySelector('.start-search'))"), "Vue browser start page did not mount");
  console.log("PASS Vue browser mounted inside app frontend");
  await click("Obtener peer");
  await until(() => script("Boolean(document.querySelector('.peer-export-form'))"), "Missing peer did not show creation form");
  assert.equal(await script("document.querySelector('[aria-label=\"Dirección del servidor VPN\"]').value"), "192.0.2.44");
  const beforeInvalidSubmit = exportInvocations;
  await script("(() => { const field = document.querySelector('[aria-label=\"Dirección del servidor VPN\"]'); field.value = '51821'; field.dispatchEvent(new Event('input', {bubbles:true})); document.querySelector('.peer-export-form').requestSubmit(); })()");
  await until(() => script("document.querySelector('#export-host-error')?.textContent.includes('es un puerto')"), "Port-only host did not show inline error");
  assert.equal(exportInvocations, beforeInvalidSubmit, "Invalid form launched a privileged command");
  assert(!fs.existsSync(path.join(scratch, "vpn4hound-electron.json")));
  await script("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
  fs.writeFileSync(path.join(scratch, "peer-inline-error.png"), (await win.capturePage()).toPNG());
  console.log("PASS screenshot regression: 51821 alone shows inline field error and does not launch export");
  await script("(() => { const field = document.querySelector('[aria-label=\"Dirección del servidor VPN\"]'); field.value = 'vpn.example.com'; field.dispatchEvent(new Event('input', {bubbles:true})); document.querySelector('.peer-export-form').requestSubmit(); })()");
  await until(() => fs.existsSync(path.join(scratch, "vpn4hound-electron.json")), "Obtener peer did not export the CLI-generated profile");
  assert.equal(fs.statSync(path.join(scratch, "vpn4hound-electron.json")).mode & 0o777, 0o600);
  assert.equal(JSON.parse(fs.readFileSync(path.join(scratch, "vpn4hound-electron.json"), "utf8")).server, "vpn.example.com:51821");
  await until(() => script("!document.querySelector('.peer-export-form')"), "Peer export form did not close");
  await click("Obtener CA");
  await until(() => fs.existsSync(path.join(scratch, "vpn4hound-ca.pem")), "Obtener CA did not export a public CA");
  const exportedCa = fs.readFileSync(path.join(scratch, "vpn4hound-ca.pem"), "utf8");
  assert(exportedCa.includes("BEGIN CERTIFICATE") && !exportedCa.includes("PRIVATE KEY"));
  assert.equal(controller.snapshot().ca.loaded, false, "Export unexpectedly imported the CA");
  assert.equal(controller.snapshot().vpn.status, "disconnected", "Export unexpectedly connected a VPN");
  console.log("PASS both export buttons execute actual CLI commands and save credentials without importing or connecting");
  const initial = await win.capturePage();
  fs.writeFileSync(path.join(scratch, "browser-start.png"), initial.toPNG());
  await click("Nueva pestaña");
  await until(() => controller.snapshot().tabs.length === 2, "New tab button failed");
  let current = controller.snapshot().activeId;
  const httpUrl = `http://127.0.0.1:${web.address().port}/`;
  await script(`document.querySelector('[aria-label="Buscar o introducir dirección web"]').value = ${JSON.stringify(httpUrl)}; document.querySelector('[aria-label="Buscar o introducir dirección web"]').dispatchEvent(new Event('input', {bubbles:true})); document.querySelector('.browser-toolbar').dispatchEvent(new Event('submit', {bubbles:true,cancelable:true}));`);
  await until(() => controller.snapshot().tabs.find((t) => t.id === current).pending, "Navigation not queued without VPN");
  assert.equal(hits, 0, "Disconnected browser sent traffic");
  console.log("PASS tabs + address submission + no traffic without VPN");
  vpn = { ...vpn, status: "connected" };
  controller.networkChanged();
  await until(() => controller.snapshot().tabs.some((t) => t.title === "VPN test page"), "HTTP page did not render after VPN connected");
  let view = win.contentView.children.find((v) => v.webContents?.getTitle() === "VPN test page");
  assert(view, "Native Chromium page missing");
  assert.equal(await view.webContents.executeJavaScript("typeof window.sniff4houndDesktop"), "undefined");
  assert.equal(await view.webContents.executeJavaScript("typeof require"), "undefined");
  assert(onScreen(view), "Native web view not visible");
  console.log("PASS native page visible, no Node or privileged preload exposed");
  cancelNextExport = true;
  await click("Obtener CA");
  await until(() => script("document.querySelector('.export-message')?.textContent.includes('La VPN sigue conectada')"), "Export error incorrectly hid the VPN connection state");
  await until(() => onScreen(view), "Canceled export left the web page hidden");
  await click("Cerrar aviso de exportación");
  await until(() => script("!document.querySelector('.export-message')"), "Export error could not be dismissed");
  console.log("PASS canceling CA export restores the loaded page and keeps the VPN connected");
  controller.command("navigate", { url: httpUrl + "never-respond" });
  try {
    await until(() => controller.snapshot().tabs.find((t) => t.id === current).error.includes("tiempo"), "A stalled page stayed loading forever");
  } catch (error) { error.message += " " + JSON.stringify(controller.snapshot()); throw error; }
  assert.equal(controller.snapshot().vpn.status, "connected");
  controller.command("navigate", { url: httpUrl });
  await until(() => onScreen(view) && !controller.snapshot().tabs.find((t) => t.id === current).loading, "Browser did not recover after navigation timed out");
  console.log("PASS hung navigation times out without disconnecting VPN; the next page can load");
  controller.command("navigate", { url: httpUrl + "redirect" });
  await until(() => controller.snapshot().tabs.find((t) => t.id === current).url === httpUrl && !controller.snapshot().tabs.find((t) => t.id === current).loading, "Redirect did not finish loading");
  await new Promise((resolve) => setTimeout(resolve, 1600));
  assert.equal(controller.snapshot().tabs.find((t) => t.id === current).error, "", "Completed redirect incorrectly timed out");
  console.log("PASS redirected pages do not trigger false load timeouts");
  await script("window.location.hash = '/'");
  await until(() => script("!document.querySelector('.browser-viewport')"), "Browser route did not unmount");
  assert(!onScreen(view), "Web content covered the dashboard after leaving browser route");
  await click("Abrir navegador Vpn4hound");
  await until(() => script("Boolean(document.querySelector('.browser-viewport'))"), "Topbar browser button did not open browser route");
  await until(() => onScreen(view), "Web content was not restored after re-opening the browser");
  console.log("PASS topbar button opens browser inside frontend; dashboard remains usable");
  controller.command("navigate", { url: httpUrl + "second" });
  await until(() => {
    const tab = controller.snapshot().tabs.find((t) => t.id === current);
    return tab.canGoBack && !tab.loading && view.webContents.getURL() === httpUrl + "second";
  }, "Second page did not finish before testing history");
  controller.command("back");
  await until(() => {
    const tab = controller.snapshot().tabs.find((t) => t.id === current);
    return tab.url === httpUrl && tab.canGoForward && !tab.loading;
  }, "Back navigation failed");
  controller.command("forward");
  await until(() => {
    const tab = controller.snapshot().tabs.find((t) => t.id === current);
    return tab.url.endsWith("/second") && !tab.loading;
  }, "Forward navigation failed");
  console.log("PASS back and forward navigation");
  const tlsUrl = `https://browser.vpn-browser.test:${tls.address().port}/`;
  controller.command("navigate", { url: tlsUrl });
  await until(() => controller.snapshot().tabs.find((t) => t.id === current).error, "Untrusted CA was not rejected");
  await controller.setCa(caPem);
  current = controller.snapshot().activeId;
  controller.command("reload");
  await until(() => controller.snapshot().tabs.some((t) => t.title === "MITM trusted"), "Imported VPN CA not accepted");
  console.log("PASS untrusted CA rejected, imported VPN CA accepted in real Chromium");
  view = win.contentView.children.find((child) => child.webContents?.getURL() === tlsUrl);
  await view.webContents.executeJavaScript(`fetch('/inspect', { method: 'POST', headers: { Authorization: 'Bearer do-not-expose', 'Content-Type': 'application/json' }, body: JSON.stringify({ hello: 'mundo' }) }).then(response => response.json())`);
  let captured;
  await until(() => {
    captured = inspector.snapshot().entries.find((item) => item.url.endsWith('/inspect'));
    return captured && inspector.command("detail", { id: captured.id }).responseBody.state === "available";
  }, "Real HTTPS response body was not captured");
  const exchange = inspector.command("detail", { id: captured.id });
  assert(Buffer.from(exchange.requestBody.data, "base64").toString().includes('"hello":"mundo"'));
  assert.equal(exchange.requestHeaders.find((item) => item.name.toLowerCase() === 'authorization').value, '<oculto>');
  // Chromium may omit Set-Cookie from responseReceived entirely. If exposed,
  // it must be redacted, and the raw cookie must never cross the IPC bridge.
  const cookie = exchange.responseHeaders.find((item) => item.name.toLowerCase() === 'set-cookie');
  assert(!cookie || cookie.value === '<oculto>');
  assert(!JSON.stringify(exchange).includes('private-session=do-not-expose'));
  await click("Abrir tráfico descifrado");
  await until(() => script("Boolean(document.querySelector('.traffic-view'))"), "Separate traffic view did not mount");
  assert(!onScreen(view), "Native browser covered the traffic inspector");
  await until(() => script("[...document.querySelectorAll('.traffic-request')].some(button => button.textContent.includes('/inspect'))"), "Captured HTTPS request missing from inspector table");
  await script("[...document.querySelectorAll('.traffic-request')].find(button => button.textContent.includes('/inspect')).click()");
  await until(() => script("document.querySelector('.traffic-headers')?.textContent.includes('<oculto>')"), "Redacted HTTP headers missing in detail");
  await script("[...document.querySelectorAll('.traffic-detail-tabs button')].find(button => button.textContent === 'Respuesta').click()");
  await until(() => script("document.querySelector('.traffic-body')?.textContent.includes('Respuesta HTTPS descifrada')"), "Decrypted response not displayed in frontend");
  assert.equal(await script("window.capturedHtmlExecuted"), undefined, "Captured HTML executed in privileged shell");
  await until(() => script("getComputedStyle(document.querySelector('.traffic-view')).opacity === '1' && !document.querySelector('.traffic-view').classList.contains('view-fade-enter-active')"), "Traffic inspector stayed transparent after route transition");
  await script("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
  fs.writeFileSync(path.join(scratch, "traffic-decrypted.png"), (await win.capturePage()).toPNG());
  await script("[...document.querySelectorAll('.traffic-actions button')].find(button => button.textContent.includes('Pausar')).click()");
  await until(() => !inspector.snapshot().recording, "Pause capture failed");
  await script("[...document.querySelectorAll('.traffic-actions button')].find(button => button.textContent.includes('Borrar')).click()");
  await until(() => !inspector.snapshot().entries.length, "Clear capture failed");
  await click("Abrir navegador Vpn4hound");
  await until(() => onScreen(view), "Returning from inspector did not restore native page");
  await view.webContents.executeJavaScript("fetch('/inspect').then(response => response.json())");
  assert.equal(inspector.snapshot().entries.length, 0, "Paused capture collected new requests");
  inspector.command("record", { enabled: true });
  console.log("PASS separate inspector displays actual HTTPS request/response bodies; headers redacted, HTML inert, pause/clear work");
  controller.command("navigate", { url: `https://wrong.vpn-browser.test:${tls.address().port}/` });
  await until(() => controller.snapshot().tabs.find((t) => t.id === current).error, "Wrong TLS hostname was not rejected");
  console.log("PASS wrong hostname rejected despite trusted CA");
  view = win.contentView.children.find((v) => v !== win.contentView.children[0] && v.webContents?.getURL().includes("wrong.vpn-browser.test"));
  vpn = { ...vpn, status: "disconnected" };
  controller.networkChanged();
  assert(!onScreen(view));
  const before = hits;
  controller.command("navigate", { url: httpUrl });
  assert.equal(hits, before);
  controller.command("new");
  await until(() => script("Boolean(document.querySelector('.start-search'))"), "New tab did not show start page");
  const screenshot = await win.capturePage();
  fs.writeFileSync(path.join(scratch, "browser-final.png"), screenshot.toPNG());
  console.log("PASS disconnect hides web page and blocks new traffic");
  assert.equal(gpuCrashes, 0, "Software rendering still crashed the GPU subprocess");
  assert.equal(app.getGPUFeatureStatus().gpu_compositing, "disabled_software");
  console.log("PASS production software rendering: shell + native browser + inspector, no GPU crash");
  console.log(`Screenshots: ${scratch}`);
  await close(); app.exit(0);
}).catch(async (error) => { console.error(error); await close(); app.exit(1); });
