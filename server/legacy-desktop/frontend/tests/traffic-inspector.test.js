import test from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { createRequire } from "node:module";
import { bodyText, filterTraffic } from "../src/utils/trafficInspector.js";
const require = createRequire(import.meta.url);
const { createTrafficInspector, headers, body, BODY_LIMIT } = require("../../lib/traffic-inspector.js");

function fixture(options = {}) {
  const inspector = createTrafficInspector(options);
  const wc = new EventEmitter(); wc.id = 1;
  wc.isDestroyed = () => false; wc.isDevToolsOpened = () => false;
  wc.debugger = new EventEmitter();
  let attached = false, connected = true;
  wc.debugger.attach = () => { attached = true; };
  wc.debugger.isAttached = () => attached;
  wc.debugger.sendCommand = async () => ({ body: '{"message":"claro"}', base64Encoded: false });
  inspector.watch(wc, "tab1", () => connected);
  const emit = (method, params) => wc.debugger.emit("message", {}, `Network.${method}`, params);
  const request = (id = "r1", url = "https://example.test/") => emit("requestWillBeSent", {
    requestId: id, type: "Fetch", request: { url, method: "POST", headers: { Authorization: "secret", "Content-Type": "application/json" }, postData: '{"greeting":"hola"}' },
  });
  return { inspector, wc, emit, request, disconnect: () => { connected = false; } };
}
const flush = () => new Promise((resolve) => setImmediate(resolve));

test("headers redact credentials case-insensitively and are bounded", () => {
  const result = headers({ AUTHORIZATION: "Bearer secret", Cookie: "session=secret", "Set-Cookie": "secret", "X-Api-Key": "secret", Accept: "application/json" });
  assert.equal(result.filter((item) => item.value === "<oculto>").length, 4);
  assert(!JSON.stringify(result).includes("secret"));
  assert.equal(result.at(-1).value, "application/json");
  assert(JSON.stringify(headers(Object.fromEntries(Array.from({ length: 100 }, (_, i) => ["x" + i, "a".repeat(10000)])))).length < 20000);
});
test("bodies decode JSON/text and binary without rendering HTML; previews are bounded", () => {
  assert.equal(bodyText(body('{"hello":"mundo"}'), "application/json", "json"), '{\n  "hello": "mundo"\n}');
  assert.equal(bodyText(body("<script>alert(1)</script>"), "text/html"), "<script>alert(1)</script>");
  assert(bodyText(body("AAECAw==", true), "image/png").includes("binario"));
  assert(bodyText(body("AAECAw==", true), "image/png", "hex").includes("00 01 02 03"));
  const bounded = body("a".repeat(BODY_LIMIT + 20));
  assert.equal(bounded.bytes, BODY_LIMIT); assert.equal(bounded.truncated, true);
  assert(bodyText(bounded, "text/plain", "hex").includes("4096"));
});
test("records genuine network events, excludes bodies from summaries, and enforces eviction", async () => {
  const { inspector, request, emit } = fixture({ maxEntries: 2 });
  request();
  emit("responseReceived", { requestId: "r1", response: { status: 200, mimeType: "application/json", headers: { "Set-Cookie": "secret" }, securityDetails: { protocol: "TLS 1.3", issuer: "test CA" } } });
  emit("loadingFinished", { requestId: "r1", encodedDataLength: 140 });
  await flush();
  const summary = inspector.snapshot().entries[0];
  assert.equal(summary.status, 200); assert.equal(summary.tls.issuer, "test CA");
  assert.equal(summary.responseBody, undefined); assert.equal(summary.requestHeaders, undefined);
  const detail = inspector.command("detail", { id: summary.id });
  assert(bodyText(detail.responseBody).includes("claro"));
  assert.equal(detail.requestHeaders[0].value, "<oculto>");
  detail.requestHeaders[0].value = "changed";
  assert.equal(inspector.command("detail", { id: summary.id }).requestHeaders[0].value, "<oculto>");
  request("r2"); request("r3");
  assert.equal(inspector.snapshot().entries.length, 2);
  assert.equal(inspector.command("detail", { id: summary.id }), null);
});
test("pause, clear and VPN disconnect cannot resurrect in-flight or uncaptured content", async () => {
  const { inspector, wc, emit, request, disconnect } = fixture();
  let resolveBody;
  wc.debugger.sendCommand = (method) => method === "Network.getResponseBody" ? new Promise((resolve) => { resolveBody = resolve; }) : Promise.resolve({});
  request(); emit("loadingFinished", { requestId: "r1" });
  inspector.command("clear");
  resolveBody({ body: "must not return", base64Encoded: false }); await flush();
  assert.equal(inspector.snapshot().entries.length, 0);
  inspector.command("record", { enabled: false }); request("paused");
  assert.equal(inspector.snapshot().entries.length, 0);
  inspector.command("record", { enabled: true }); disconnect(); request("disconnected");
  assert.equal(inspector.snapshot().entries.length, 0);
  assert.throws(() => inspector.command("record", { enabled: "yes" }));
  assert.throws(() => inspector.command("arbitrary-debugger-command"));
});
test("redirects, TLS failures and DevTools detachment have explicit states", () => {
  const { inspector, wc, emit, request } = fixture();
  request();
  emit("requestWillBeSent", { requestId: "r1", request: { url: "https://example.test/next", method: "GET" }, redirectResponse: { status: 302, headers: {} } });
  assert.equal(inspector.snapshot().entries[1].state, "redirected");
  emit("loadingFailed", { requestId: "r1", errorText: "net::ERR_CERT_AUTHORITY_INVALID" });
  assert.equal(inspector.snapshot().entries[0].state, "failed");
  assert.equal(inspector.command("detail", { id: "2" }).responseBody.state, "unavailable");
  request("r2"); wc.debugger.emit("detach", {}, "replaced_with_devtools");
  assert.equal(inspector.snapshot().sources[0].status, "detached");
  assert.equal(inspector.snapshot().entries[0].state, "interrupted");
});
test("closing a tab detaches instrumentation before destruction; VPN loss marks pending content", async () => {
  const { inspector, wc, request, disconnect } = fixture();
  request(); disconnect(); inspector.networkChanged();
  assert.equal(inspector.snapshot().entries[0].state, "interrupted");
  assert(inspector.command("detail", { id: "1" }).responseBody.message.includes("VPN"));
  wc.emit("destroyed");
  assert.equal(inspector.snapshot().sources.length, 0);
  assert.equal(wc.debugger.listenerCount("message"), 0);
  const other = new EventEmitter(); other.id = 2;
  other.isDestroyed = () => false; other.isDevToolsOpened = () => false;
  other.debugger = new EventEmitter();
  other.debugger.attach = () => {};
  other.debugger.isAttached = () => true;
  other.debugger.sendCommand = async () => ({});
  let detached = false;
  other.debugger.detach = () => { detached = true; };
  const stop = inspector.watch(other, "tab2", () => true);
  stop(); assert(detached);
  assert.equal(inspector.snapshot().sources.length, 0);
});
test("search filters match metadata, methods and failed requests", () => {
  const rows = [{ url: "https://example.test/api", method: "POST", status: 200, mime: "application/json", type: "Fetch", state: "complete" }, { url: "https://other.test/", method: "GET", status: 0, state: "failed" }];
  assert.equal(filterTraffic(rows, "JSON", "POST", "Fetch").length, 1);
  assert.equal(filterTraffic(rows, "", "", "failed").length, 1);
  assert.equal(filterTraffic(rows, "missing", "", "").length, 0);
});
