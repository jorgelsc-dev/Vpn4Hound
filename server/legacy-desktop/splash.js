const api = window.sniff4houndDesktop;
const log = document.getElementById("log");
const bar = document.getElementById("bar");
const retry = document.getElementById("retry");

for (const type of ["dragover", "drop"]) window.addEventListener(type, (event) => event.preventDefault());
for (const button of document.querySelectorAll("[data-action]")) {
  button.addEventListener("click", () => {
    const action = button.getAttribute("data-action");
    if (api && typeof api[action] === "function") api[action]();
  });
}

function show(message, failed) {
  log.textContent = message;
  log.classList.toggle("error", Boolean(failed));
  bar.classList.toggle("stopped", Boolean(failed));
  retry.hidden = !failed;
}

async function start() {
  show("Iniciando…", false);
  try {
    const result = await api.startLocal();
    if (!result || result.ok !== true) show((result && result.error) || "No se pudo iniciar. Reintenta.", true);
  } catch (error) {
    show(error.message || "No se pudo iniciar. Reintenta.", true);
  }
}

if (api && typeof api.onRuntimeStatus === "function") api.onRuntimeStatus((message) => message && show(message, false));
retry.addEventListener("click", start);
start();
