"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { X509Certificate } = require("node:crypto");

function exportArguments(kind, payload = {}, configHome = "/etc/vpn4hound") {
  if (!["ca", "peer"].includes(kind)) throw new Error("Tipo de exportación inválido.");
  const args = ["-m", "vpn4hound.cli", "desktop-export", kind, "--home", path.resolve(configHome)];
  if (kind === "peer") {
    const name = String(payload.name || "").trim();
    if (name && !/^[a-z\d_-]{1,64}$/i.test(name)) throw new Error("Usa un nombre de peer de hasta 64 letras, números o guiones.");
    if (name) args.push("--name", name);
    if (payload.create === true) {
      const endpoint = String(payload.endpoint || "").trim();
      if (/^\d+$/.test(endpoint)) throw new Error(`${endpoint} es solo un puerto. Falta la IP o el dominio del servidor VPN.`);
      const match = /^([a-z\d._-]+):(\d{1,5})$/i.exec(endpoint);
      if (!name || !match || /^\d+$/.test(match[1]) || Number(match[2]) < 1 || Number(match[2]) > 65535) throw new Error("Indica la dirección del servidor y un puerto entre 1 y 65535 para crear el peer.");
      args.push("--endpoint", endpoint, "--create-if-missing");
    }
  }
  return args;
}

function collectCredentialExport(child, timeoutMs = 120000) {
  return new Promise((resolve, reject) => {
    let stdout = "", settled = false, bytes = 0;
    const finish = (error, result) => {
      if (settled) return;
      settled = true; clearTimeout(timer);
      stdout = "";
      if (error) reject(error); else resolve(result);
    };
    const stop = () => {
      try { child.stdin.end(); } catch { /* exited */ }
      try { child.kill("SIGTERM"); } catch { /* root process may already have exited */ }
    };
    const timer = setTimeout(() => { stop(); finish(new Error("La exportación agotó el tiempo de espera. Reintenta y completa el diálogo de autenticación.")); }, timeoutMs);
    timer.unref();
    child.stdin.on("error", () => {});
    child.stdout.on("data", (data) => {
      if (settled) return;
      bytes += data.length;
      if (bytes > 131072) { stop(); finish(new Error("La respuesta de exportación excede el tamaño permitido.")); return; }
      stdout += data.toString();
    });
    // Never forward command output/stderr into renderer errors or the journal:
    // an export contains the client's private key. Only typed errors cross IPC.
    child.stderr.resume();
    child.once("error", () => finish(new Error("No se pudo ejecutar el comando de exportación.")));
    child.once("close", (code) => {
      if (settled) return;
      if (code === 126 || code === 127) return finish(new Error("Exportación cancelada o autorización administrativa no concedida."));
      if (code !== 0) return finish(new Error("El comando de exportación falló. Revisa la configuración del servidor VPN."));
      try { finish(null, JSON.parse(stdout)); }
      catch { finish(new Error("El comando no devolvió una exportación válida.")); }
    });
  });
}

function validateExportContent(kind, result) {
  if (typeof result.content !== "string" || result.content.length > 65536) throw new Error("Contenido de exportación inválido.");
  if (kind === "ca") {
    if (result.content.includes("PRIVATE KEY") || !new X509Certificate(result.content).ca) throw new Error("La exportación no contiene una CA pública válida.");
  } else {
    const peer = JSON.parse(result.content);
    if (!peer.server || !peer.server_public_key || !peer.private_key || peer.peers) throw new Error("La exportación no contiene un perfil cliente válido.");
  }
}

function saveCredential(file, content) {
  // The save dialog already asks before replacing a file. Atomic replacement
  // avoids following a destination symlink and always gives the export 0600.
  const directory = fs.mkdtempSync(path.join(path.dirname(file), ".vpn4hound-export-"));
  const staging = path.join(directory, "credential");
  try {
    fs.writeFileSync(staging, content, { mode: 0o600, flag: "wx" });
    fs.renameSync(staging, file);
  } finally {
    if (fs.existsSync(staging)) fs.unlinkSync(staging);
    fs.rmdirSync(directory);
  }
}

module.exports = { exportArguments, collectCredentialExport, validateExportContent, saveCredential };
