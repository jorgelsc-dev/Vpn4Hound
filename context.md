# Vpn4Hound (monorepo)

- Qué es: monorepo con `server/` (ex Vpn4houndServer, paquete `vpn4hound`) y `cli/` (ex Vpn4houndCli, paquete `vpn4hound_cli`). Cada uno tiene su propio `context.md`: léelo antes de tocar esa carpeta.
- Historial: importado el 2026-12-13 con git-filter-repo (`--to-subdirectory-filter`) + merge sin historial común; los repos viejos en `~/Documents/Project/Vpn4hound{Server,Cli}` quedaron sin cambios.
- Rutas entre proyectos: el servidor usa `../cli/.venv/bin/Vpn4HoundCli` (sobrescribible con `VPN4HOUND_CLIENT`); `cli/tests/test_interop.py` lee `server/vpn4hound/tunnel/crypto.py`.
- CI: `.github/workflows/{server,cli}.yml` en la raíz, con `working-directory` y filtros `paths`.
- Tests: `cd server|cli && .venv/bin/python -m pytest -q` (al importar: server 421, cli 126 + interop).
- Remoto: `git@github.com:jorgelsc-dev/Vpn4Hound.git`; identidad git local jorgelsc-dev (noreply). Push solo con confirmación.

- Cripto (2026-12-13): handshake híbrido X25519 + ML-KEM-768 (`PROTO` "...+MLKEM768..."), v1 clásico rechazado, `require_pq()` al arrancar (cryptography>=47, OpenSSL 3.5+). Autenticación sigue clásica (X25519 estático); PSK por peer sería la opción para autenticación PQ.
- wsbuilder 2.1.0 (solo lo usa `server/vpn4hound/inspect/`, el dashboard legado; el panel actual es stdlib `http.server`). Opciones en `inspect/settings.py` `HTTP_SERVER_OPTIONS`.
- Icono/escritorio (2026-12-13): `server/vpn4hound/web/assets/icon.svg` (sabueso del logo legado) servido público en `/icon.svg` (favicon + barra del panel). Lanzador: `server/scripts/install_desktop.sh [--pin|--uninstall]` (solo ~/.local, `--pin` = dash de GNOME) abre una terminal con `scripts/desktop_launch.sh` → `run.sh` (pide sudo, imprime la URL con token). El CLI no tiene interfaz gráfica: sin icono.
- Releases (2026-12-13): `.github/workflows/release.yml` en cada push a main → tests (server.yml/cli.yml como workflow_call) → `packaging/next_version.py` (Conventional Commits, una versión para ambos) → `packaging/build_deb.sh` (wheels cp312-314 x86_64, postinst crea `/opt/<pkg>/venv-X.Y.Z` offline; symlink `venv`) → `packaging/test_install.sh` (Debian 13/Ubuntu 24.04/Kali en docker) → `gh release create vX.Y.Z` con los .deb + SHA256SUMS. Ambos ejecutables tienen `--version`.

## Pendientes
1. (hecho) .deb + Releases + repo APT firmado en GitHub Pages (job `apt` de release.yml, últimas 10 releases; `packaging/build_apt_repo.sh`, `packaging/apt/install.sh`). Clave RSA4096 sin expiración `24D64BC3CFB1033052DD8C75FD0E569842C5AD6D`: secreto `APT_SIGNING_KEY`, respaldo en `~/.config/vpn4hound-apt/`. `gh` local tiene activa la cuenta de trabajo: para este repo usar `GH_TOKEN=$(gh auth token --user jorgelsc-dev)`. Pendiente opcional: arm64.
2. (hecho) Auto-update: `updates.py` (idéntico en server/cli) contra la API de Releases; panel `GET/POST /api/manage/update` (POST = destructive/admin) + `UpdateControl.vue`; tras apt el panel hace execve de `/usr/bin/Vpn4HoundServer` pasando token/sesiones/servicios por un pipe heredado (`VPN4HOUND_PANEL_HANDOFF_FD`). CLI `--check-update/--update`. Probado e2e en contenedor (0.0.9 → 0.1.0 real).
3. Los cambios sin commitear del repo viejo del servidor (docs/audit-2026-11-02*, vistas Vue, dns_service, etc.) NO se migraron.
4. #11 canal de control (ver `cli/context.md`).
5. Fallo previo: el guard de `server/scripts/e2e_server_isolation.py` no puede leer `/proc/1/ns/*` en este kernel (PermissionError).
