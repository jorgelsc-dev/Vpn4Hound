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

## Pendientes
1. Al hacer push a main, construir `vpn4hound-server_X_all.deb` y `vpn4hound-cli_X_all.deb` y publicarlos en un GitHub Release.
2. Mostrar en las apps si hay actualización y poder actualizar desde ellas: el servidor desde el panel web, el cliente con un comando.
3. Los cambios sin commitear del repo viejo del servidor (docs/audit-2026-11-02*, vistas Vue, dns_service, etc.) NO se migraron.
4. #11 canal de control (ver `cli/context.md`).
5. Empaquetado .deb: Debian/Ubuntu traen python3-cryptography < 47 (sin ML-KEM): el .deb debe llevar su propio venv/wheels.
6. Fallos previos (no del PQ): `cli/tests/test_integration.py::test_socks_remote_dns_limit_link_loss_and_parent_exit`; el guard de `server/scripts/e2e_server_isolation.py` no puede leer `/proc/1/ns/*` en este kernel (PermissionError).
