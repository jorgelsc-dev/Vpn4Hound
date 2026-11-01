import test from "node:test";
import assert from "node:assert/strict";
import { peerExportFields } from "../src/utils/peerExport.js";

test("screenshot regression: a port in the host field yields an explicit inline error, not a command", () => {
  const result = peerExportFields("electron", "51821", "51821");
  assert.equal(result.payload, null);
  assert.match(result.errors.host, /51821 es un puerto/);
});

test("separate server and port build a valid endpoint without implicit localhost", () => {
  assert.deepEqual(peerExportFields("electron", " vpn.example.com ", "51821").payload,
    { name: "electron", endpoint: "vpn.example.com:51821", create: true });
  assert(peerExportFields("electron", "192.0.2.44", "51821").payload);
  assert.equal(peerExportFields("electron", "", "51821").payload, null);
});

test("invalid IP, URL, wildcard and UDP port are rejected before authorization", () => {
  for (const host of ["999.2.3.4", "0.0.0.0", "https://vpn.example.com", "vpn.example.com:51821"]) {
    assert(peerExportFields("electron", host, "51821").errors.host);
  }
  for (const port of ["0", "65536", "abc", "51821x"]) assert(peerExportFields("electron", "vpn.example.com", port).errors.port);
});
