import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { EventEmitter } from "node:events";
const require = createRequire(import.meta.url);
const { desktopLaunchPlan, ensureEarlyDisplayPlatform } = require("../../lib/desktop-launch");
const { launch } = require("../../launch.cjs");
const options = { executable: "/app/electron", appPath: "/app/desktop", platform: "linux", euid: 1000, env: { DISPLAY: ":0", WAYLAND_DISPLAY: "wayland-0", ELECTRON_RUN_AS_NODE: "1" } };

test("Ozone is selected before the executable loads the app, without bypassing sandbox", () => {
  const plan = desktopLaunchPlan(options);
  assert(plan.args.indexOf("--ozone-platform=x11") < plan.args.indexOf(options.appPath));
  assert(plan.args.includes("--disable-gpu"));
  assert(!plan.args.includes("--no-sandbox"));
  assert.equal(plan.env.ELECTRON_RUN_AS_NODE, undefined);
  assert.equal(options.env.ELECTRON_RUN_AS_NODE, "1", "Launcher mutated the parent environment");
});
test("explicit Wayland and custom disabled features survive early startup", () => {
  const plan = desktopLaunchPlan({ ...options, args: ["--ozone-platform=wayland", "--disable-features=CustomFeature,Vulkan"] });
  assert(!plan.args.includes("--ozone-platform=x11"));
  assert(plan.args.includes("--ozone-platform=wayland"));
  assert.equal(plan.args.filter((arg) => arg.startsWith("--disable-features=")).length, 1);
  const features = plan.args.find((arg) => arg.startsWith("--disable-features="));
  assert(features.includes("CustomFeature")); assert(features.includes("VulkanFromANGLE"));
});
test("Wayland-only and non-Linux desktops are not forced onto a nonexistent X display", () => {
  const plan = desktopLaunchPlan({ ...options, env: { WAYLAND_DISPLAY: "wayland-0" } });
  assert(!plan.args.some((arg) => arg.includes("ozone-platform=x11")));
  assert.deepEqual(desktopLaunchPlan({ ...options, platform: "darwin" }).args, [options.appPath]);
});
test("direct or packaged entry restarts once, before any runtime is created", () => {
  const actions = [];
  const app = { commandLine: { getSwitchValue: () => "" }, relaunch: (value) => actions.push(value), exit: (code) => actions.push(code) };
  assert(ensureEarlyDisplayPlatform({ app, ...options, args: ["/app/desktop", "--some-user-option"] }));
  assert.deepEqual(actions, [{ args: ["/app/desktop", "--some-user-option", "--ozone-platform=x11"] }, 0]);
  app.commandLine.getSwitchValue = () => "x11";
  assert.equal(ensureEarlyDisplayPlatform({ app, ...options }), false);
  assert.equal(actions.length, 2, "Already-configured process would restart in a loop");
});
test("launcher preserves child exit status and forwards interruption without orphaning Electron", () => {
  const parent = new EventEmitter(), child = new EventEmitter();
  child.exitCode = null; child.signalCode = null;
  let signal, command;
  child.kill = (value) => { signal = value; };
  launch({ ...options, parent, spawnProcess: (...values) => { command = values; return child; } });
  assert.equal(command[0], options.executable);
  assert.equal(command[2].stdio, "inherit");
  parent.emit("SIGINT"); assert.equal(signal, "SIGINT");
  child.emit("exit", 7, null); assert.equal(parent.exitCode, 7);
  assert.equal(parent.listenerCount("SIGINT"), 0);
  assert.equal(parent.listenerCount("SIGTERM"), 0);
});
