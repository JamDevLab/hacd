<div align="center">

<img src="docs/icon.svg" width="96" alt="">

# HA Companion Desktop

### Your Windows or Linux PC as a device in Home Assistant, from the tray.

**English** · [Deutsch](README.de.md)

[![Release](https://badgen.net/github/tag/JamDevLab/hacd?label=release)](https://github.com/JamDevLab/hacd/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE)
[![CI](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml/badge.svg)](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml)

</div>

HA Companion Desktop (`hacd`) is an unofficial community project: a small tray app for Windows and Linux (macOS later). It registers your PC in Home Assistant through the `mobile_app` integration, so the PC shows up as a device with sensors. Notifications, quick actions and PC commands work over the same connection, without MQTT and without an open port on the PC. It is a desktop app, and Home Assistant needs nothing extra installed; an [optional integration](docs/INTEGRATION.md) adds buttons and a media player for the PC. It is for Home Assistant users who want the PC in their automations.

<p align="center">
  <img src="docs/screenshots/en/settings.png" width="520" alt="Settings window, sensors page">
  <img src="docs/screenshots/en/light-panel.png" width="200" alt="Quick panel at the tray icon">
  <img src="docs/screenshots/en/dashboard.png" width="420" alt="Dashboard window (demo content)">
</p>
<p align="center"><sub>Settings window · Quick panel with typed cards · Dashboard: your Home Assistant web UI in a tray popup (webview, demo content)</sub></p>

<details>
<summary>More screenshots</summary>

<p align="center">
  <img src="docs/screenshots/en/quick-panel-settings.png" width="420" alt="Quick panel settings page with the card editor">
  <img src="docs/screenshots/en/panel.png" width="200" alt="The larger quick panel as a web view">
  <img src="docs/screenshots/en/overlay.png" width="420" alt="Search overlay">
  <img src="docs/screenshots/en/toast.png" width="300" alt="Notification with action buttons">
</p>

</details>

> **Status: work in progress.** The app is usable, but under active development (0.x): features and settings can still change, and there are rough edges. The Home Assistant integration is experimental, and the light quick panel is still new. Feedback and bug reports are welcome. See [PLAN.md](PLAN.md) for what works and what is open.

> **Note:** commands that Home Assistant sends to the PC (lock, shutdown, your own programs) are off by default. Enabling a command trusts every Home Assistant user who may call `notify` for this PC. See [Disclaimer](#disclaimer).

## Features

- **Sensors**: CPU and memory usage and last boot by default. Disk, temperatures, battery, network, Wi-Fi, latency to HA, external IP, VPN, idle time, camera and microphone in use, audio playing, active window, volume, now playing, connected Bluetooth devices, and running programs and their open windows are optional and off until you switch them on. Your own programs can report script sensors too.
- **Notifications**: with images, action buttons and a reply text field, as system notifications or in the app's own toast window. Sound: a system sound by name, silent, or your own file.
- **PC commands**: lock, sleep, shutdown (with countdown), volume, screen brightness, media keys, open URL, play a sound file from HA, read a text aloud (speech made by HA), and your own programs. Only commands you enable run, and Home Assistant never sends program text.
- **Quick panel**: cards on a grid of 2 to 6 columns at the tray icon: entity, button, switch, person, light (brightness, colour), cover, climate, camera, lock, vacuum, humidifier, alarm panel, weather, media player (cover art, seek, volume), 3D printer (Klipper), sensor with a history graph, and custom service call, each with an icon of your choice. Edit them with drag and drop on the Quick panel page. The panel is a small native window; a larger web view panel is available as an option.
- **Search**: a hotkey that searches all entities, with an optional entity filter.
- **Hotkeys**: one key calls one fixed service on one entity, or sends an event for your automations.
- **Assist**: type or speak a sentence in a small window, Home Assistant runs it and answers. Opens from the tray menu, the search, a card or a hotkey.
- **Home or away**: the PC can fill its `device_tracker` (off by default, no coordinates).
- **Backup**: save all settings to a file and restore them, without the token.
- **Dashboard**: your Home Assistant dashboard in a small tray window, optional, without access to the app.
- **Login**: paste a long-lived token or sign in with the browser; "Search network" finds Home Assistant via mDNS.
- **Light on resources**: only the tray runs while no window is open.
- **English and German** interface.

## Privacy

- No ads, no tracking, no analytics. The app talks only to your Home Assistant server and, for update checks, to GitHub (switch it off under General). Two opt-in features contact others: the external IP sensor asks `api.ipify.org`, and the person map loads OpenStreetMap tiles.
- The token and webhook id are stored in the OS keyring, never in a file.
- Sensors beyond CPU, memory and last boot are off by default. Camera and microphone report only "in use", never content. The app records sound only while you talk to Assist, and sends it only to your Home Assistant. Details: [Configuration](docs/CONFIGURATION.md#sensors-and-privacy).
- With an `http://` address the token travels unencrypted. The app warns you if that address is not this PC.

## Quick start

1. Download the installer from the [latest release](https://github.com/JamDevLab/hacd/releases/latest) (Windows `.exe`, Linux `.deb` or `.AppImage`) and install it, see [Installation](docs/INSTALLATION.md). The Windows installer is not code-signed yet, so SmartScreen may warn (More info → Run anyway). Check the download against `SHA256SUMS.txt` or with `gh attestation verify`.
2. On the first start a short setup opens and shows an example of the quick panel. Enter the Home Assistant URL and a device name. Press **Sign in with browser**, or switch to **Token**, paste a long-lived access token (Profile → Security) and press Connect.

Linux needs a running Secret Service (gnome-keyring or KWallet) for the token, and global hotkeys work on X11 only.

Memory: on Windows 11 the app uses about 30 MB while no window is open, and the light quick panel about 50 MB more while it is open. It ends when you close it; if you keep it loaded in the background, it opens at once and the 50 MB stay in use. All other windows are web views (WebView2 on Windows, WebKitGTK on Linux) and need a few hundred MB while they are open. They end when you close them, except for windows you keep loaded. After an update from 0.4.1 or older you still have the web view quick panel, which stays loaded by default; switch to the light one under Quick panel.

The PC now appears under Settings → Devices & services → Mobile App. The `device_tracker.<pc>` that Home Assistant creates for every Mobile App device stays `unknown` until you switch on [Home or away](docs/CONFIGURATION.md#home-or-away).

## Documentation

- [Integration](docs/INTEGRATION.md): optional HA integration with buttons, volume and audio output as entities.
- [Installation](docs/INSTALLATION.md): requirements, download, checksums, updates, where data lives.
- [Configuration](docs/CONFIGURATION.md): sensors, notifications, PC commands with YAML examples, hotkeys, dashboard, media player.
- [Development](docs/DEVELOPMENT.md): build, tests, project structure, releasing.

## Development

Requirements: Rust (stable), Node 22.17+, and on Linux the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
npm run tauri dev
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Contributing

Questions, ideas and automation examples go to [Discussions](https://github.com/JamDevLab/hacd/discussions). Issues and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md).

## AI assistance

This project was developed with the help of AI tools (Claude by Anthropic). The maintainer set the requirements, made the design decisions and reviewed and tested the results. The code is covered by automated tests (`cargo test`) but has not been independently audited. Review it yourself, or have it reviewed, before using it with commands that can shut down or run programs on your PC. Please report bugs as an issue and security vulnerabilities privately (see [SECURITY.md](SECURITY.md)).

## License

HA Companion Desktop is licensed under the [Apache License 2.0](LICENSE). Copyright (C) 2026 JamDevLab. Third-party components: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

### Disclaimer

The software is provided without warranty of any kind (Apache-2.0 sections 7 and 8). You are responsible for which commands you enable and who can reach them through Home Assistant.

### Trademarks

Home Assistant is a trademark of the Open Home Foundation. This project is not affiliated with, endorsed by or sponsored by Home Assistant or the Open Home Foundation.
