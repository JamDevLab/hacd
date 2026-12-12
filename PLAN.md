# Plan: HA Companion Desktop

Status: 0.1.0 is feature complete and waiting for its first release. Last updated 2026-12-07.

## Goal

A small tray app for Windows and Linux (macOS later) that makes a PC a device in Home Assistant, over the `mobile_app` API and the WebSocket API, without MQTT. Setup is a URL and a token.

Not a goal for now: full coverage of all HASS.Agent features, a satellite service, plugins, macOS.

## Decisions

| Topic | Decision | Why |
|---|---|---|
| Stack | Rust backend, Svelte 5 UI, Tauri v2 | Small binary, system webview (WebView2 / WebKitGTK). |
| Protocol | `mobile_app` + WebSocket | No broker needed. HA creates the PC as a device with entities. |
| Login | Long-lived access token | Simple. OAuth is a possible later step. |
| Secrets | OS keyring | Token and webhook id never touch the disk in plain text. |
| Layout | One crate, one module per concern | More crates only pay off with a real plugin system. |
| UI | Display only | Testable logic lives in Rust. |
| Resources | Only the tray runs while no window is open | Windows are created on demand and destroyed on close. The dashboard window stays loaded but paused, and is destroyed after 30 minutes hidden. |

Protocol details with sources: [docs/research/ha-protocol.md](docs/research/ha-protocol.md). Architecture and rules: [CLAUDE.md](CLAUDE.md).

## Done (0.1.0)

- **Connection:** registration with a fixed device id, credentials in the keyring, reconnect with backoff, status in tray and UI, `http://` warning.
- **Sensors:** CPU, memory, last boot (on by default). Optional: disk, CPU and GPU temperature, GPU load, battery, local IP, network rates, idle time, user active, camera and microphone in use, session locked, active window, volume, muted, now playing. Each can be switched off, which disables the entity in HA.
- **Commands:** allowlisted PC commands (lock, sleep, shutdown and restart with countdown, volume, media keys, open URL, own programs), all off by default, result event back to HA, rate limit except media and volume.
- **Media player:** YAML for a universal media player built from the `now_playing` sensor and the media commands.
- **Notifications:** push channel with images and action buttons, system notifications or own toast window, image safety limits.
- **Quick panel:** favorites, last notifications, status at the tray icon.
- **Dashboard:** HA web UI in a tray window without IPC access, optional, pauses when hidden.
- **Search overlay and hotkeys:** entity search by hotkey, hotkeys that call one fixed service on one entity.
- **Updater:** signed update check against GitHub Releases, never installs without a click.
- **Security hardening:** message size limits, command allowlist, locked-down capabilities, timeouts on external tools.
- **Docs and CI:** README, docs, CHANGELOG, community files, third-party notices (EN and DE), CI on Ubuntu and Windows, release workflow with checksums and `latest.json`.

## Done (0.1.1)

- **Quick panel:** typed cards on a grid (light with brightness and colour, cover, climate, camera, person with distance to home, custom service cards), 1x1 to 3x2, own settings page with a live preview, instant feedback with spinner and rollback.
- **Notifications:** selectable sound (system, silent, system sound by name, own file), PC commands to play and stop a sound from HA (TTS via HA file URLs), sensor "Audio playing".
- **Sensors:** disk and network interface selection, VPN sensor, update intervals under Advanced.
- **Settings UI:** separate Quick panel, Tray and Dashboard pages, reworked Search page and examples, "Reset all settings", Disconnect.

## Left for the 0.1.1 release

- [ ] Test on real Windows and Linux (tray swap, sounds, cards, updater from 0.1.0).
- [ ] Push, tag `v0.1.1`, let the release workflow run, check installers and `latest.json`.

## Known gaps

- Windows-only code (idle time, battery, registry-based camera and microphone detection, volume, dashboard pause) is covered by unit tests and cross-compilation, but has had little testing on real Windows machines.
- On Linux, global hotkeys work on X11 only. Tray and notification behavior varies by desktop.
- `device_tracker.<pc>` created by HA stays "unknown".
- Camera and microphone detection is the simplified version: Windows reads the registry consent store, Linux checks `/dev/video*` users and ALSA status. Media Foundation, Core Audio and PipeWire would be more reliable.

## After 0.1.1 (planned for 0.2)

- Dashboard auto-login via `localStorage["hassTokens"]`, limited to the exact HA origin.
- Native dashboard view (favorite tiles from the WebSocket API) instead of a webview.
- mDNS discovery, OAuth login, macOS.
- Person card mini map like the HA app's person dialog (dark tiles, zoom buttons, marker, no "create zone" link). Plan: Rust fetches the tiles with its own User-Agent and a small cache (so the CSP stays `img-src 'self' data:`), the UI lays out a 3x3 tile grid with the Web-Mercator formula (no Leaflet unless panning is wanted), opt-in because the tile server sees the location. First read the terms of the tile providers (CARTO, OSM) and show the required attribution. Optional later: avatar (`entity_picture`) fetched through the HA client, accuracy circle.
- Optional HA custom integration (separate repo) for a real `media_player` with TTS and `play_media`, and commands as buttons.
- Optional MQTT for real buttons and switches in HA, local automations, script plugins.
- Wider HASS.Agent coverage, see [docs/research/features.md](docs/research/features.md).

## Risks

| Risk | Handling |
|---|---|
| Wayland limits hotkeys and tray | Best effort on Linux, a warning in the log instead of a crash. |
| No Secret Service on minimal Linux | Clear error message. |
| Commands from HA | Only ids from the local allowlist, never shell text from HA. |
| Windows behavior | CI artifacts and a short manual checklist per release. |
| Trademark "Home Assistant" | Use "for Home Assistant" in the name, never the HA logo. |
