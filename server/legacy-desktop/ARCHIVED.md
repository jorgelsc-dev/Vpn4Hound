# legacy-desktop — archived

Historical Electron client from before the server/client split. It is kept for reference only and is **not maintained, built or tested**.

- There is deliberately no `package.json` or lockfile: Electron and its dependencies are not pinned, so `node --test tests/*.cjs` fails with `MODULE_NOT_FOUND` (`electron`). That failure is expected and is not a regression.
- Nothing in the active flow runs it: server tests are `.venv/bin/python -m pytest -q` (`testpaths = ["tests"]`) and there is no CI job for this directory.
- The maintained pieces are the server (`vpn4hound/`, panel viewer in `vpn4hound/web/viewer`) and the separate `Vpn4houndCli` repository.
- To revive it, first add a `package.json` + lockfile with pinned Node/Electron versions, `install`/`test`/`package` scripts and a CI smoke test, and port it to the current server API (token-authenticated panel, no desktop launcher).
