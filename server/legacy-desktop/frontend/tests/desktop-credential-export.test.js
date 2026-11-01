import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdtempSync, readFileSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EventEmitter } from "node:events";
import { PassThrough } from "node:stream";
const require = createRequire(import.meta.url);
const { exportArguments, collectCredentialExport, saveCredential } = require("../../lib/credential-export.js");

test("export has fixed CLI arguments, validates peer names and requires explicit creation", () => {
  assert.deepEqual(exportArguments("ca", {}, "/etc/vpn4hound"), ["-m", "vpn4hound.cli", "desktop-export", "ca", "--home", "/etc/vpn4hound"]);
  assert(!exportArguments("peer", { name: "existing" }).includes("--create-if-missing"));
  assert(exportArguments("peer", { name: "electron", endpoint: "vpn.example.com:51821", create: true }).includes("--create-if-missing"));
  assert.throws(() => exportArguments("peer", { name: "../../server" }));
  assert.throws(() => exportArguments("peer", { name: "ok", create: true, endpoint: "$(whoami)" }));
  assert.throws(() => exportArguments("peer", { name: "electron", create: true, endpoint: "51821" }), /solo un puerto/);
  assert.throws(() => exportArguments("peer", { name: "electron", create: true, endpoint: "51821:51821" }));
  assert.throws(() => exportArguments("peer", { name: "electron", create: true, endpoint: "vpn.example.com:65536" }));
});

function child() {
  return Object.assign(new EventEmitter(), { stdin: new PassThrough(), stdout: new PassThrough(), stderr: new PassThrough(), kill() {} });
}

test("collects a private response but never includes child output in authorization errors", async () => {
  const process = child();
  const result = collectCredentialExport(process);
  process.stdout.write(JSON.stringify({ ok: true, content: "fixture-private-key" }));
  process.emit("close", 0);
  assert.equal((await result).content, "fixture-private-key");
  const refused = child();
  const rejection = collectCredentialExport(refused);
  refused.stderr.write("fixture-private-key");
  refused.stdout.write("fixture-private-key");
  refused.emit("close", 126);
  await assert.rejects(rejection, (error) => /cancelada/.test(error.message) && !error.message.includes("fixture-private-key"));
});

test("export atomically replaces a selected symlink without changing its target and sets 0600", () => {
  const directory = mkdtempSync(join(tmpdir(), "vpn4hound-export-test-"));
  const target = join(directory, "target.json");
  const selected = join(directory, "export.json");
  writeFileSync(target, "original");
  symlinkSync(target, selected);
  saveCredential(selected, "exported");
  assert.equal(readFileSync(selected, "utf8"), "exported");
  assert.equal(readFileSync(target, "utf8"), "original");
  assert.equal(statSync(selected).mode & 0o777, 0o600);
});
