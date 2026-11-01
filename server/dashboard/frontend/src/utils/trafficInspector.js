export function bodyText(body, mime = "", mode = "text") {
  if (!body || body.state !== "available") return body?.message || "Contenido no disponible.";
  const bytes = Uint8Array.from(atob(body.data), (char) => char.charCodeAt(0));
  if (mode === "hex") {
    const lines = [];
    for (let offset = 0; offset < Math.min(bytes.length, 4096); offset += 16) {
      const part = bytes.slice(offset, offset + 16);
      const hex = [...part].map((value) => value.toString(16).padStart(2, "0")).join(" ").padEnd(47);
      const ascii = [...part].map((value) => value >= 32 && value < 127 ? String.fromCharCode(value) : ".").join("");
      lines.push(`${offset.toString(16).padStart(6, "0")}  ${hex}  ${ascii}`);
    }
    if (bytes.length > 4096) lines.push("… Vista hexadecimal limitada a los primeros 4096 bytes.");
    return lines.join("\n") || "Cuerpo vacío.";
  }
  if (mime && !/text|json|xml|javascript|x-www-form-urlencoded|svg|graphql/i.test(mime)) {
    return `Contenido binario (${mime}). Selecciona Hex para inspeccionar sus bytes.`;
  }
  const text = new TextDecoder().decode(bytes);
  if (mode === "json") {
    try { return JSON.stringify(JSON.parse(text), null, 2); }
    catch { return "El cuerpo no es JSON válido.\n\n" + text; }
  }
  return text || "Cuerpo vacío.";
}

export function filterTraffic(entries, query, method, kind) {
  const needle = String(query || "").toLowerCase().trim();
  return entries.filter((item) => (!needle || `${item.url} ${item.method} ${item.status} ${item.mime}`.toLowerCase().includes(needle)) &&
    (!method || item.method === method) && (!kind || (kind === "failed" ? item.state === "failed" : item.type === kind)));
}
