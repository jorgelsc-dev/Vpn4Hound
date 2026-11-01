// Real-browser leg of scripts/e2e_browser.py --electron. No production state.
const { app, BrowserWindow, WebContentsView, session } = require("electron");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const { createBrowserController } = require("../lib/browser");
const { createTrafficInspector } = require("../lib/traffic-inspector");
const [port, httpUrl, httpsUrl, caFile, profile] = process.argv.slice(2, 7);
app.setPath("userData", profile);
app.disableHardwareAcceleration();
let win, controller;
const watchdog = setTimeout(() => { console.error("Chromium tunnel test timed out"); app.exit(1); }, 20000);
async function until(check) {
  const deadline = Date.now() + 9000;
  while (Date.now() < deadline) {
    if (await check()) return;
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
  throw new Error("Chromium did not render a page through the real tunnel");
}
app.whenReady().then(async () => {
  win = new BrowserWindow({ width: 1000, height: 700 });
  let vpn = { status: "connecting", mode: "isolated" };
  const inspector = createTrafficInspector();
  controller = createBrowserController({ WebContentsView, session, inspector, getWindow: () => win, getVpn: () => vpn, onState: () => {} });
  controller.command("attach");
  controller.command("bounds", { x: 0, y: 0, width: 1000, height: 700 });
  // Exercise CA/proxy changes racing during initial VPN connection, too.
  await Promise.all([controller.setTunnelProxy(Number(port)), controller.setCa(fs.readFileSync(caFile))]);
  vpn = { ...vpn, status: "connected" };
  controller.networkChanged();
  controller.command("navigate", { url: httpUrl });
  await until(() => controller.snapshot().tabs[0].title === "Real VPN page");
  console.log("PASS Electron Chromium rendered HTTP through same-PC encrypted VPN + proxy-side DNS");
  await controller.setCa(fs.readFileSync(caFile));
  controller.command("navigate", { url: httpsUrl });
  await until(() => controller.snapshot().tabs[0].url.startsWith("https:") && controller.snapshot().tabs[0].title === "Real VPN page" && !controller.snapshot().tabs[0].loading);
  const view = win.contentView.children.find((child) => child.webContents?.getURL().startsWith("https:"));
  assert(view);
  await until(async () => (await view.webContents.executeJavaScript("document.body.textContent")).includes("browser traffic crossed the real VPN"));
  console.log("PASS Electron HTTPS through real VPN with imported CA; CA-session switch retained SOCKS routing");
  let captured;
  await until(() => {
    captured = inspector.snapshot().entries.find((item) => item.url === httpsUrl);
    return captured && inspector.command("detail", { id: captured.id }).responseBody.state === "available";
  });
  assert(Buffer.from(inspector.command("detail", { id: captured.id }).responseBody.data, "base64").toString().includes("browser traffic crossed the real VPN"));
  console.log("PASS inspector captured plaintext HTTPS response transported by the real encrypted VPN");
  clearTimeout(watchdog);
  controller.dispose(); win.destroy(); app.exit(0);
}).catch((error) => { console.error(error); clearTimeout(watchdog); controller?.dispose(); if (win && !win.isDestroyed()) win.destroy(); app.exit(1); });
