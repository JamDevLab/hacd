# HA Companion Desktop

Cross-platform (Windows, Linux, later macOS) tray companion app for Home Assistant: PC sensors, notifications, quick actions, HA dashboard flyout. Rust + Tauri v2 + Svelte. Talks to HA via the `mobile_app` API and the WebSocket API, without MQTT. Plan and status: [PLAN.md](PLAN.md). User docs: README.md/README.de.md and `docs/` (CONFIGURATION, INSTALLATION, DEVELOPMENT, each with `.de.md`); keep EN and DE in step.

## Commands

```bash
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check   # before reporting done
npm run tauri dev          # run the app
npm run check              # svelte-check / TypeScript
docker compose -f dev/ha/docker-compose.yml up -d   # local test HA on 127.0.0.1:8123
```

## Structure

- `src-tauri/src/ha/`: HA protocol (registration, webhook payloads, WebSocket messages, client). No Tauri imports; tested against fixtures and a mock server.
- `src-tauri/src/os/`: one trait per OS capability (system info, idle, secrets, ...), `cfg`-gated impls plus a `Mock`. The only place with `#[cfg(target_os)]`.
- `src-tauri/src/panel/`: quick panel layout (cards, validation, migration from `favorites`) and the card actions that become service calls. Pure.
- `src-tauri/src/sensors/`: turns `os` readings into `ha` sensor payloads. Pure.
- `src-tauri/src/actions/`: allowlisted PC commands that HA may trigger.
- `src-tauri/src/app/`: Tauri glue (tray, windows, IPC commands, settings). Thin, no logic. `mod.rs` holds state and setup, `connect.rs` registration and service start, `ui_commands.rs` simple settings commands, `util.rs` the `lock()` helper (ignores poisoning) and `send_webhook`.
- `src/`: Svelte UI (settings, quick-action overlay). Display only, all logic in Rust.
- `dev/ha/`: docker compose for the local test HA (localhost only).
- `docs/research/`: protocol and feature notes from HA core and the inspiration repos. Check here before guessing HA field names.

Windows (use these names in code, docs and chat; label in tauri.conf.json / Rust):

| Name | German UI | Label | What |
|---|---|---|---|
| Settings window | Einstellungen | `main` | Settings, overview, all pages. Destroyed on close. |
| Quick panel | Schnellzugriff | `flyout` | Small tray popup: status, cards on a grid, last notifications. |
| Dashboard | Dashboard | `dashboard` | HA web UI in a tray popup, no IPC. Optional. |
| Search overlay | Suche | `overlay` | Entity search by hotkey. |
| Toast | Toast | `toast` | Own notification window when system notifications are off. |
| Example popup | Beispiel | (dialog) | YAML example of a PC command inside the main window. |

Data flow: `os` reading → `sensors` builds payload → `ha::webhook` POSTs it. HA → WebSocket push channel → `ha::ws` parses it → `app` shows notification or `actions` runs an allowlisted command.

## Code style

- Short files: aim for under ~300 lines including tests. Split by responsibility into more modules instead, like Home Assistant core (one module per concern).
- Minimal comments: a one-line module doc, otherwise only the non-obvious "why". Clear names and small functions carry the meaning.

## Must not break

- Tauri identifier `de.jamdevlab.hacd` (= `IDENTIFIER` in lib.rs, Windows toast AppUserModelID), data dirs `hacd` (`appDirectoriesOverride`), keyring service `hacd`. `app/migrate.rs` moves pre-0.1 installs (`de.jamdevlab.hacompanion`).
- Sensor `unique_id`s: changing one creates a new entity in HA and orphans the old one.
- Stored registration (`webhook_id`, `device_id`): losing it creates a duplicate device in HA.
- Settings file format: add fields with `#[serde(default)]`, never rename.
- Notification images: only HA-origin URLs unless `allow_external_images`; mime allowlist and size cap in `ha/client.rs`.

## Domain rules

- HA protocol facts come from `docs/research/ha-protocol.md` (sourced from HA core), not from memory.
- The dashboard window loads a remote URL. It gets no Tauri capabilities (no IPC).
- Commands from HA run only if their id is in the local allowlist. HA-supplied strings are never passed to a shell.

## Testing

- Unit tests next to the code. Fixtures in `src-tauri/tests/fixtures/` (payloads shaped like the real ones, with dummy values).
- Integration tests against the docker HA are `#[ignore]` and run with `cargo test -- --ignored` when `HA_TEST_URL` and `HA_TEST_TOKEN` are set.
- The test HA runs on 127.0.0.1 only. Never connect to HA instances on the LAN.

## Skills

`.claude/skills/`: tauri-v2-specialist, ha-protocol-expert, cross-platform-os-abstraction, security-and-allowlist-guard, rust-tdd-workflow. Load the matching one before touching that area.

## Release

- CI: windows/ubuntu matrix (macOS later), see `.github/workflows/`.
- Release uses `npm run tauri build` directly and `gh release` (no tauri-action). `tools/latest-json.mjs` builds the updater manifest.
