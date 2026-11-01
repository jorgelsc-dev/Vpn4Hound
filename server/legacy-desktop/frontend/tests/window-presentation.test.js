import test from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const { presentWindow } = require("../../lib/window-presentation");
function fixture() {
  const win = new EventEmitter();
  win.webContents = new EventEmitter();
  win.shown = 0; win.isDestroyed = () => false;
  win.show = () => { win.shown++; };
  return win;
}
test("window is shown once when first paint is ready", async () => {
  const win = fixture();
  const result = presentWindow(win);
  win.emit("ready-to-show"); win.webContents.emit("did-finish-load");
  assert.equal(await result, true); assert.equal(win.shown, 1);
  assert.equal(win.listenerCount("ready-to-show"), 0);
});
test("finished document shows the window even when first paint never fires", async () => {
  const win = fixture();
  const result = presentWindow(win);
  win.webContents.emit("did-finish-load");
  assert.equal(await result, true); assert.equal(win.shown, 1);
});
test("bounded fallback shows a window even if renderer loading stalls", async () => {
  const win = fixture(); let warned = false;
  assert.equal(await presentWindow(win, { delay: 15, onFallback: () => { warned = true; } }), true);
  assert.equal(win.shown, 1); assert(warned);
  assert.equal(win.webContents.listenerCount("did-finish-load"), 0);
});
test("closing before presentation releases waiters and cancels the fallback", async () => {
  const win = fixture();
  const result = presentWindow(win, { delay: 15 });
  win.isDestroyed = () => true; win.emit("closed");
  assert.equal(await result, false);
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(win.shown, 0);
});
