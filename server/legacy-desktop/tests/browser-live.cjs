// Optional read-only rendering probe against an existing browser VPN proxy.
// electron tests/browser-live.cjs <proxy-port> <https-url> <temporary-profile>
const { app, BrowserWindow, WebContentsView, session } = require("electron");
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { createBrowserController } = require("../lib/browser");
const [rawPort, url, profile] = process.argv.slice(2, 5);
app.setPath("userData", profile);
app.disableHardwareAcceleration();
let win, controller;
const timer = setTimeout(() => { console.error("Rendering probe timed out"); app.exit(1); }, 40000);
const onScreen = (view) => view.getBounds().x < win.getContentSize()[0];
async function until(check) {
  const deadline = Date.now() + 25000;
  while (Date.now() < deadline) {
    if (await check()) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error("The website did not produce visible document content");
}
app.whenReady().then(async () => {
  win = new BrowserWindow({ width: 1280, height: 850 });
  await win.loadURL("data:text/html,<body style='margin:0;background:%23101318'>Browser rendering probe</body>");
  let vpn = { status: "connecting", mode: "isolated" };
  controller = createBrowserController({ WebContentsView, session, getWindow: () => win, getVpn: () => vpn, onState: () => {} });
  controller.command("attach");
  controller.command("bounds", { x: 0, y: 0, width: 1280, height: 850 });
  await controller.setTunnelProxy(Number(rawPort));
  vpn = { ...vpn, status: "connected" };
  controller.networkChanged();
  controller.command("navigate", { url });
  let view;
  await until(async () => {
    view = win.contentView.children.find((child) => child.webContents?.getURL().startsWith("https:"));
    if (!view || !onScreen(view)) return false;
    try { return await view.webContents.executeJavaScript("document.readyState !== 'loading' && document.body?.innerText.length > 100"); }
    catch { return false; }
  });
  controller.command("hide");
  assert(!onScreen(view));
  controller.command("attach");
  assert(onScreen(view));
  await view.webContents.executeJavaScript("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
  const screenshot = await view.webContents.capturePage();
  fs.writeFileSync(path.join(profile, "visible-page.png"), screenshot.toPNG());
  console.log(JSON.stringify({ title: view.webContents.getTitle(), visible: onScreen(view), ...(await view.webContents.executeJavaScript("({readyState:document.readyState,visibility:document.visibilityState,bodyCharacters:document.body.innerText.length})")), screenshot: path.join(profile, "visible-page.png") }));
  clearTimeout(timer); controller.dispose(); win.destroy(); app.exit(0);
}).catch((error) => { console.error(error); clearTimeout(timer); controller?.dispose(); if (win && !win.isDestroyed()) win.destroy(); app.exit(1); });
