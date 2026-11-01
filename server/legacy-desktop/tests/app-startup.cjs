// Runs production main.js and its real splash/preload on a disposable profile.
// Only start-local is replaced: never authorize/start/stop a production VPN.
const { app, BrowserWindow, ipcMain } = require("electron");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "vpn4hound-app-startup-"));
app.setPath("userData", scratch);
let requested = false, window;
const handle = ipcMain.handle.bind(ipcMain);
ipcMain.handle = (channel, handler) => handle(channel, channel === "desktop-runtime:start-local" ?
  async () => { requested = true; return { ok: false, error: "Prueba de arranque: no se ha iniciado ni modificado la VPN." }; } : handler);
const timer = setTimeout(() => { console.error("FAIL production launcher did not become visible"); app.exit(1); }, 12000);
app.on("browser-window-created", (_event, win) => {
  window = win;
  win.webContents.once("did-finish-load", async () => {
    try {
      const deadline = Date.now() + 4000;
      while ((!win.isVisible() || !requested) && Date.now() < deadline) await new Promise((resolve) => setTimeout(resolve, 40));
      assert(win.isVisible(), "Real application window is still hidden");
      assert(requested, "Real preload and splash script failed to start");
      const handle = win.getNativeWindowHandle();
      const nativeId = "0x" + (handle.length >= 8 ? handle.readBigUInt64LE(0) : BigInt(handle.readUInt32LE(0))).toString(16);
      console.log(JSON.stringify({ nativeId, visible: win.isVisible(), display: process.env.DISPLAY, platformSwitch: app.commandLine.getSwitchValue("ozone-platform") }));
      if (process.platform === "linux" && app.commandLine.getSwitchValue("ozone-platform") === "x11") {
        const info = execFileSync("xwininfo", ["-id", nativeId], { timeout: 1500, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
        assert(info.includes("Map State: IsViewable"), "Electron reports visible, but its native X11 window is not mapped");
      }
      await win.webContents.executeJavaScript("new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))");
      const screenshot = await win.capturePage();
      assert(!screenshot.isEmpty());
      fs.writeFileSync(path.join(scratch, "launcher.png"), screenshot.toPNG());
      console.log(JSON.stringify({ visible: win.isVisible(), title: win.getTitle(), realSplashLoaded: win.webContents.getURL().endsWith("/splash.html"), sandboxed: win.webContents.getLastWebPreferences().sandbox, vpnStarted: false, screenshot: path.join(scratch, "launcher.png") }));
      clearTimeout(timer); win.destroy(); app.exit(0);
    } catch (error) { console.error(error); clearTimeout(timer); app.exit(1); }
  });
});
process.on("uncaughtException", (error) => { console.error(error); clearTimeout(timer); if (window && !window.isDestroyed()) window.destroy(); app.exit(1); });
require("../main");
