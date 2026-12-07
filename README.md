<div align="center">

<img src="docs/icon.svg" width="96" alt="">

# HA Companion Desktop

### Your Windows or Linux PC as a device in Home Assistant, from the tray.

**English** · [Deutsch](README.de.md)

[![Release](https://badgen.net/github/tag/JamDevLab/hacd?label=release)](https://github.com/JamDevLab/hacd/releases/latest)
[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-blue)](LICENSE)
[![CI](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml/badge.svg)](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml)

</div>

HA Companion Desktop is a small tray app for Windows and Linux (macOS later). It registers your PC in Home Assistant through the `mobile_app` integration, so the PC shows up as a device with sensors. Notifications, quick actions and PC commands work over the same connection, without MQTT and without an open port on the PC. It is for Home Assistant users who want the PC in their automations.

<p align="center">
  <img src="docs/screenshots/en/settings.png" width="520" alt="Settings window, sensors page">
  <img src="docs/screenshots/en/panel.png" width="200" alt="Quick panel at the tray icon">
  <img src="docs/screenshots/en/dashboard.png" width="420" alt="Dashboard window (demo content)">
</p>
<p align="center"><sub>Settings window · Quick panel · Dashboard: your Home Assistant web UI in a tray popup (webview, demo content)</sub></p>

<details>
<summary>More screenshots</summary>

<p align="center">
  <img src="docs/screenshots/en/overlay.png" width="420" alt="Search overlay">
  <img src="docs/screenshots/en/toast.png" width="300" alt="Notification with action buttons">
</p>

</details>

> **Status:** early development, no release yet. See [PLAN.md](PLAN.md) for what works and what is open.

> **Note:** commands that Home Assistant sends to the PC (lock, shutdown, your own programs) are off by default. Enabling a command trusts every Home Assistant user who may call `notify` for this PC. See [Disclaimer](#disclaimer).

## Features

- **Sensors**: CPU and memory usage and last boot by default. Disk, temperatures, battery, network, idle time, camera and microphone in use, active window, volume and now playing are optional and off until you switch them on.
- **Notifications**: with images and action buttons, as system notifications or in the app's own toast window.
- **PC commands**: lock, sleep, shutdown (with countdown), volume, media keys, open URL, and your own programs. Only commands you enable run, and Home Assistant never sends program text.
- **Quick panel and search**: favorite entities at the tray icon, and a hotkey that searches all entities.
- **Hotkeys**: one key calls one fixed service on one entity.
- **Dashboard**: your Home Assistant dashboard in a small tray window, optional, without access to the app.
- **Light on resources**: only the tray runs while no window is open.
- **English and German** interface.

## Privacy

- No ads, no tracking, no analytics. The app talks only to your Home Assistant server and, for update checks, to GitHub (switch it off under General).
- The token and webhook id are stored in the OS keyring, never in a file.
- Sensors beyond CPU, memory and last boot are off by default. Camera and microphone report only "in use", never content. Details: [Configuration](docs/CONFIGURATION.md#sensors-and-privacy).
- With an `http://` address the token travels unencrypted. The app warns you if that address is not this PC.

## Quick start

1. Install the app (see [Installation](docs/INSTALLATION.md); until the first release, [build it](docs/DEVELOPMENT.md)).
2. In Home Assistant create a long-lived access token (Profile → Security).
3. Open the settings window from the tray icon, enter the Home Assistant URL, the token and a device name, and press Connect.

The PC now appears under Settings → Devices & services → Mobile App.

## Documentation

- [Installation](docs/INSTALLATION.md): requirements, download, checksums, updates, where data lives.
- [Configuration](docs/CONFIGURATION.md): sensors, notifications, PC commands with YAML examples, hotkeys, dashboard, media player.
- [Development](docs/DEVELOPMENT.md): build, tests, project structure, releasing.

## Development

Requirements: Rust (stable), Node 20+, and on Linux the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
npm run tauri dev
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Contributing

Issues and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Please report security issues privately as described in [SECURITY.md](SECURITY.md).

## AI assistance

This project was developed with the help of AI tools (Claude by Anthropic). The maintainer set the requirements, made the design decisions and reviewed and tested the results. The code is covered by automated tests (`cargo test`) but has not been independently audited. Review it yourself, or have it reviewed, before using it with commands that can shut down or run programs on your PC. Please report bugs as an issue and security vulnerabilities privately (see [SECURITY.md](SECURITY.md)).

## License

HA Companion Desktop is licensed under the [GNU Affero General Public License v3.0](LICENSE) or later (AGPL-3.0-or-later). Copyright (C) 2026 JamDevLab. Third-party components: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

### Disclaimer

The software is provided without warranty of any kind (AGPL-3.0 sections 15 and 16). You are responsible for which commands you enable and who can reach them through Home Assistant.

### Trademarks

Home Assistant is a trademark of the Open Home Foundation. This project is not affiliated with, endorsed by or sponsored by Home Assistant or the Open Home Foundation.
