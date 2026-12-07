---
name: tauri-v2-specialist
description: Rules for Tauri v2 code in this project (windows, tray, IPC commands, capabilities, plugins, events). Use when editing src-tauri/src/app/, tauri.conf.json, capabilities/*.json, Cargo/npm Tauri dependencies, or Svelte code that calls invoke/listen.
---

# Tauri v2 specialist

## Hard rules
- Tauri **v2 only**. No v1 APIs: no `tauri::api::*`, no `allowlist` in tauri.conf.json, no `SystemTray` (v2 uses `tauri::tray::TrayIconBuilder`), no `@tauri-apps/api/tauri` (v2: `@tauri-apps/api/core`).
- Official plugins only (`tauri-plugin-*` from tauri-apps/plugins-workspace): global-shortcut, notification, autostart, positioner, single-instance, store, opener, log. Each plugin needs both the Rust crate and its permission in a capability file.
- Before using a plugin API you are unsure about, read its docs (docs.rs or v2.tauri.app) instead of guessing.

## Capabilities (security model)
- One capability file per window in `src-tauri/capabilities/`. Grant the minimum permissions, listed explicitly.
- The `dashboard` window loads the remote HA URL. It is **not** listed in any capability: no IPC, no plugins. Never add `remote` URLs to a capability.
- Local windows (`settings`, `overlay`) get only the commands they call.

## IPC commands
- `#[tauri::command]` functions live in `app/commands.rs`, stay thin and call into `ha`/`sensors`/`actions`.
- Return `Result<T, AppError>`; `AppError` implements `serde::Serialize` (message string only, no secrets).
- Async commands for anything doing I/O; never block the main thread (no `std::thread::sleep`, no blocking reqwest).
- Shared state through `app.manage(...)` and `State<'_, T>`, with `tokio::sync::Mutex`/`RwLock` when held across `.await`.
- Rust → UI updates via `app.emit("event-name", payload)`; event names are kebab-case constants in one place.

## Windows and tray
- Tray app: no main window at startup. Windows are created hidden in tauri.conf.json and shown on demand.
- Hide on close instead of exit (`on_window_event` → `CloseRequested` → `api.prevent_close()` + hide).
- `single-instance` plugin first in the builder chain.
- Overlay: undecorated, always-on-top, skipTaskbar, centered, hidden on blur.

## Linux notes
- The tray needs libayatana-appindicator. Global shortcuts may not work on Wayland; behaviour there is "best effort", log a warning, do not crash.
- Test Windows-specific behaviour in the Windows CI build or a real Windows machine, never assume.
