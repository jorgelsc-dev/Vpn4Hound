// Visible-window regression probe. Uses a disposable profile, no runtime/VPN.
// Run directly on the desktop or under xvfb-run. --baseline reproduces the old
// show:false + ready-to-show-only path without changing the production profile.
const { app, BrowserWindow } = require("electron");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const assert = require("node:assert/strict");
const { configureGraphics } = require("../lib/graphics");
const { presentWindow } = require("../lib/window-presentation");
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "vpn4hound-window-startup-"));
app.setPath("userData", scratch);
configureGraphics({ app, platform: process.platform, euid: 1000 });
let win;
const timeout = setTimeout(() => { console.error("FAIL startup window did not complete"); app.exit(1); }, 15000);
app.whenReady().then(async () => {
  win = new BrowserWindow({ width: 720, height: 400, show: false, frame: false,
    backgroundColor: "#101820", webPreferences: { sandbox: true, nodeIntegration: false, contextIsolation: true } });
  let painted = false;
  win.once("ready-to-show", () => { painted = true; });
  if (process.argv.includes("--baseline")) {
    win.once("ready-to-show", () => win.show());
    await win.loadURL("data:text/html,<title>Vpn4hound startup probe</title><h1>Prueba temporal de ventana</h1>");
    await new Promise((resolve) => setTimeout(resolve, 1800));
    console.log(JSON.stringify({ baseline: true, visible: win.isVisible(), painted }));
  } else {
    const shown = presentWindow(win);
    await win.loadURL("data:text/html,<html style='background:%23101820;color:%235fe1cf'><title>Vpn4hound startup probe</title><h1>Vpn4hound: ventana visible</h1><p>Prueba temporal; sin iniciar VPN.</p></html>");
    assert(await shown); assert(win.isVisible());
    await win.webContents.executeJavaScript("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
    const screenshot = await win.capturePage();
    assert(!screenshot.isEmpty());
    fs.writeFileSync(path.join(scratch, "visible.png"), screenshot.toPNG());
    console.log(JSON.stringify({ visible: win.isVisible(), painted, title: win.getTitle(), screenshot: path.join(scratch, "visible.png"), sandboxed: await win.webContents.executeJavaScript("typeof require === 'undefined'") }));
  }
  clearTimeout(timeout); win.destroy(); app.exit(0);
}).catch((error) => { console.error(error); clearTimeout(timeout); if (win && !win.isDestroyed()) win.destroy(); app.exit(1); });
