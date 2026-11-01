import test from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const require = createRequire(import.meta.url);
const { validatePeerFile, choosePeerAndConnect } = require("../../lib/vpn-connection.js");

test("missing peer opens chooser, validates, persists, then connects exactly once", async () => {
  const actions = [];
  await choosePeerAndConnect({
    currentPeer: "",
    chooseFile: async () => { actions.push("choose"); return "/peer.json"; },
    validate: (file) => { assert.equal(file, "/peer.json"); actions.push("validate"); },
    savePeer: () => actions.push("save"), connect: () => actions.push("connect"),
    canceled: () => actions.push("cancel"),
  });
  assert.deepEqual(actions, ["choose", "validate", "save", "connect"]);
});

test("canceling import never starts a client or changes the saved peer", async () => {
  let canceled = false;
  const unexpected = () => { throw new Error("Must not run after cancellation"); };
  assert.equal(await choosePeerAndConnect({ currentPeer: "", chooseFile: async () => "", validate: unexpected, savePeer: unexpected, connect: unexpected, canceled: () => { canceled = true; } }), false);
  assert(canceled);
});

test("malformed or wrong-role profiles never reach privileged launch", async () => {
  const dir = mkdtempSync(join(tmpdir(), "vpn4hound-profile-test-"));
  const file = join(dir, "peer.json");
  writeFileSync(file, JSON.stringify({ private_key: "private", peers: [] }));
  let launched = false;
  await assert.rejects(choosePeerAndConnect({ currentPeer: file, chooseFile: async () => file, savePeer: () => {}, connect: () => { launched = true; } }), /claves del cliente/);
  assert.equal(launched, false);
  const peer = { private_key: Buffer.alloc(32, 1).toString("base64"), server_public_key: Buffer.alloc(32, 2).toString("base64"), server: "vpn.example.com:51821", address: "10.77.0.2/24", iface: "vpn4h1", mtu: 1380 };
  writeFileSync(file, JSON.stringify(peer));
  assert.equal(validatePeerFile(file).server, peer.server);
  writeFileSync(file, JSON.stringify({ ...peer, server: "127.0.0.1:51821" }));
  assert.equal(validatePeerFile(file).server, "127.0.0.1:51821", "Browser isolated mode supports same-PC endpoints");
});
