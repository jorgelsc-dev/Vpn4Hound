export function peerExportFields(name, host, port) {
  const errors = {};
  const peerName = String(name || "").trim();
  const serverHost = String(host || "").trim();
  const serverPort = String(port || "").trim();
  if (!/^[a-z\d_-]{1,64}$/i.test(peerName)) errors.name = "Usa un nombre de hasta 64 letras, números o guiones.";
  if (!serverHost) errors.host = "Falta la IP o el dominio del servidor VPN.";
  else if (/^\d+$/.test(serverHost)) errors.host = `${serverHost} es un puerto, no una dirección. Escribe aquí la IP o el dominio del servidor.`;
  else if (!/^[a-z\d._-]+$/i.test(serverHost)) errors.host = "Escribe solo la IP o el dominio, sin https:// ni puerto. El puerto tiene su propio campo.";
  else if (/^[\d.]+$/.test(serverHost) && (!/^\d{1,3}(?:\.\d{1,3}){3}$/.test(serverHost) || serverHost.split(".").some((part) => Number(part) > 255))) errors.host = "La dirección IPv4 no es válida.";
  else if (serverHost === "0.0.0.0") errors.host = "0.0.0.0 es una dirección de escucha. Usa la IP o el dominio accesible del servidor.";
  if (!/^\d{1,5}$/.test(serverPort) || Number(serverPort) < 1 || Number(serverPort) > 65535) errors.port = "El puerto debe ser un número entre 1 y 65535.";
  return { errors, payload: Object.keys(errors).length ? null : { name: peerName, endpoint: `${serverHost}:${Number(serverPort)}`, create: true } };
}
