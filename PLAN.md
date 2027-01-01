# Plan: HA Companion Desktop

Status: 0.5.1 is released (2027-01-01): fixes from the code audit, window title rules, the .deb finds the light panel. Next is 0.6.0, see Open. Last updated 2027-01-01.

## Goal

A small tray app for Windows and Linux (macOS later) that makes a PC a device in Home Assistant, over the `mobile_app` API and the WebSocket API, without MQTT. Setup is a URL and a token.

Not a goal for now: full coverage of all HASS.Agent features, plugins, macOS.

## Decisions

| Topic | Decision | Why |
|---|---|---|
| Stack | Rust backend, Svelte 5 UI, Tauri v2 | Small binary, system webview (WebView2 / WebKitGTK). |
| Protocol | `mobile_app` + WebSocket | No broker needed. HA creates the PC as a device with entities. |
| Login | Long-lived access token, or browser sign-in (HA OAuth, then a long-lived token) | No refresh logic needed. |
| Secrets | OS keyring | Token and webhook id never touch the disk in plain text. |
| Layout | One crate, one module per concern | More crates only pay off with a real plugin system. |
| UI | Display only | Testable logic lives in Rust. |
| Resources | Only the tray runs while no window is open | Windows are created on demand and destroyed on close. The dashboard window stays loaded but paused, and is destroyed after 30 minutes hidden. |

Protocol details with sources: [docs/research/ha-protocol.md](docs/research/ha-protocol.md). Architecture and rules: [CLAUDE.md](CLAUDE.md).

## Done (0.1.0)

- **Connection:** registration with a fixed device id, credentials in the keyring, reconnect with backoff, status in tray and UI, `http://` warning.
- **Sensors:** CPU, memory, last boot (on by default). Optional: disk, CPU and GPU temperature, GPU load, battery, local IP, network rates, idle time, user active, camera and microphone in use, session locked, active window (program, title as its own sensor, title rules), volume, muted, now playing. Each can be switched off, which disables the entity in HA.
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

## Done (0.2.0 and 0.3.0)

- **Quick panel:** person map, popups for camera, climate and cover, editor on the card preview, new card types (lock, vacuum, humidifier, alarm, weather, media player, sensor with history graph), own icons (including all HA/mdi icons) and colours.
- **Connection:** mDNS search, sign in with the browser.
- **Sensors:** Wi-Fi, latency to HA, external IP, script sensors.
- **Settings:** language setting, tray menu in the OS language.

## Done (0.4.0)

- **HA integration** (`custom_components/hacd`, optional): entities for the enabled commands, media player with files and TTS, "Online", sensors unavailable when the PC is gone.
- **Notifications:** reply text field. **Device tracker:** home or away, opt-in.
- **Onboarding** on first start with a live preview. **Tray menu:** hide and reorder entries. **`command_tts`** without the integration.
- **Assist** by hotkey, tray menu, search or card (typed, no voice). **Backup** of the settings.
- **Light panel:** more card types with buttons, theme and language, height from the rows. **Editor:** duplicate, keyboard, unsaved changes notice.

## Done (0.4.1)

From the [HASS.Agent comparison](docs/research/hass-agent-gaps.md):

- **Monitor:** wake command (Windows), monitor state as a sensor.
- **Sensors:** more drives, network adapters and running programs; GPU load for AMD and Intel on Windows; pending updates, required restart, print jobs and services on Windows through its APIs (a hidden PowerShell made Defender stop the app: `Bearfoos.A!ml`); ready-made script examples on Linux.
- **Commands:** default microphone, volume of a single program.
- **Quick panel:** card that starts an own program without Home Assistant.
- **Integration:** wake button (Wake-on-LAN), the app reports its MAC address.
- **Assist:** voice input by hotkey or button (`assist_pipeline/run`), answer read aloud on request.
- **Tray:** up to three live values as number icons.
- **Onboarding:** asks which functions the user wants.

Not yet confirmed on real Windows (monitor wake and state, choosing the microphone, app volume, GPU counters, script sensors, Wake-on-LAN). Confirmed on real Windows by the maintainer: update/restart/print/service sensors with Defender on, live tray values, speaking to Assist and its spoken answers, hotkeys (Ctrl+Pause, quick presses, `#` on a German keyboard), start menu search for "hacd" on a fresh install. Camera and microphone in use work on Windows 11 (build 26300), on Linux the microphone check through the sound server works with a virtual microphone (PulseAudio 16.1). Still open on Linux: a real microphone, a Bluetooth headset, PipeWire and the camera.

The background service (see Open) is large and gets its own design first.

## Done (0.5.0)

- **Light quick panel:** details of lights, thermostats, covers and media players, last notifications, history graph, camera (quarter and full screen), cover art, person map, resizing, staying loaded, Windows 11 font. Default for new installs, falls back to the web view panel without OpenGL 2.
- **Second address** of HA: the first one whenever it answers, else the second (checked every 20 s).
- **3D printer card** for the Moonraker integration (Klipper) with webcam. Its entities are found by `unique_id` in the entity registry.
- **Cards:** camera rotation and visible part, distance to home in the corner of a person card.
- **Sensors and commands:** paired Bluetooth devices, open windows of a program (Windows), screen brightness, hotkeys that send an event.
- **Settings window:** two columns, larger, remembers its size.
- Not yet confirmed on real hardware: printer card, second address, monitor sensor after the fix, brightness (DDC/CI and laptop), window and Bluetooth sensors, window size.

## Done (0.5.1)

- 24 fixes from a code audit, see the changelog.
- **Window title rules** (`title_<text>`, Windows). `active_window` sends only the program, the title is its own sensor and off by default.
- Second address at the bottom of the connection page, collapsed.
- Not yet confirmed: foreign Wi-Fi, the updater for the .deb.

## Known gaps

- Windows-only code (idle time, battery, camera and microphone detection, volume, dashboard pause) is covered by unit tests and cross-compilation, but has had little testing on real Windows machines.
- On Linux, global hotkeys work on X11 only. Symbols, umlauts and Y/Z need a US layout there (`os/key_layout.rs`). Tray and notification behavior varies by desktop.
- `device_tracker.<pc>`: "away" needs a Home Assistant that is reachable from outside; always-public addresses need the home Wi-Fi names.
- 0.4.0 had a rough manual pass by the maintainer without open errors; there is no list of what was covered on which system.
- Camera and microphone detection on Linux is the simplified version: it checks `/dev/video*` users, ALSA status and the sources of the sound server (`pactl`). Windows asks Core Audio and Media Foundation, with the registry as fallback.

## Open

- Next (0.6.0), agreed on 2026-12-24:
  - Camera window opened from HA by a command (camera entity and duration, floating in a corner). The camera entity is checked against the cameras on the panel or an own allowlist.
  - Sensor for the screen brightness, off by default, polled rarely (DDC/CI is slow), main screen only.
- Also 0.6.0, agreed on 2027-01-01. The privacy items come first; the PC evaluates, HA gets only the result:
  - Sensor "activity": user rules from program, window title, full screen and microphone give one word such as "work" or "meeting". Title rules are then checked every few seconds instead of once per sensor round.
  - Private mode in the tray: window, media, camera and microphone sensors, title rules and the activity sensor are unavailable for an hour or until switched off.
  - Now playing without details: an option to send only playing, paused or idle (no title, artist, album or app). Existing installs keep the details.
  - Quick panel, light and web: the mouse back button leaves a card's detail view like Escape, but never closes the panel; the forward button opens the last card again.
  - Ask before disarming the alarm panel.
  - Translate the texts from Rust (countdown, notices, errors).
  - An invalid value in the settings file resets only itself. Today all settings go back to the defaults.
  - Limit the map tile cache of the person card.
  - Docs: an example that keeps private sensors out of the recorder of HA.
- Native dashboard view (favorite tiles from the WebSocket API) instead of a webview.
- Remove the web view quick panel once the light one has proved itself as the default (it cannot be moved yet, and needs OpenGL 2).
- Later, no version set: looks for the panels, a few presets on top of the design tokens. No blur, no animated borders.
- macOS.
- winget: `tools/winget-manifest.mjs` writes the manifest after a release, see `docs/DEVELOPMENT.md`. Not submitted yet.
- Later: Linux arm64 build in CI (Windows ARM dropped: not testable), SMART values (needs admin rights or `smartctl`).
- Optional add-on, needs its own design before any code: service for the time when nobody is logged in (`hacd-service`, installed only on request, Windows service as SYSTEM, systemd linger on Linux): system sensors and fixed power commands only, same device and `unique_id`s, secrets in a machine-wide store, no own programs and no editable allowlist (privilege escalation). Large; needs UAC in the installer.
- Later (checked only from memory, not verified): Bluetooth connect/disconnect. Linux is easy (`bluetoothctl connect <MAC>`), but Windows has no public API to connect an already paired headset, so it would be Linux-only.
- Dropped: parental controls / screen time, clipboard sync.
- Browser login, mDNS search, the history graph and `netsh` Wi-Fi are untested against real systems (Windows, real HA).
- Person card map: open are accuracy details only.
- Quick panel: custom cards with state display, slider and several actions; alarm panels that need a code.
- Test on real Windows: popups, map, editor drag and drop, updater, the 0.3.0 features.
- Local automations, script plugins. (MQTT is not needed for buttons and switches in HA: the integration has them.)
- Wider HASS.Agent coverage, see [docs/research/hass-agent-gaps.md](docs/research/hass-agent-gaps.md) and [docs/research/features.md](docs/research/features.md).

## Risks

| Risk | Handling |
|---|---|
| Wayland limits hotkeys and tray | Best effort on Linux, a warning in the log instead of a crash. |
| No Secret Service on minimal Linux | Clear error message. |
| Commands from HA | Only ids from the local allowlist, never shell text from HA. |
| Windows behavior | CI artifacts and a short manual checklist per release. |
| Trademark "Home Assistant" | Use "for Home Assistant" in the name, never the HA logo. |
