# Changelog

**English** · [Deutsch](CHANGELOG.de.md)

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Quick panel and dashboard can optionally be moved and resized (Tray page, off by default). Position and size are remembered, with a reset button.
- Search overlay: optional entity filter (hide or show only listed entities, ids or `*` patterns).

### Changed

- A second click on the tray icon while the quick panel is open closes it and opens the dashboard (if enabled).
- The dashboard window can no longer be resized unless "Resizable" is on.
- License is now Apache-2.0 (previously AGPL-3.0-or-later). The contributor license agreement is dropped; contributions are accepted under Apache-2.0, section 5. Release 0.1.0 stays under the AGPL.

### Security

- The API and WebSocket clients now trust the operating system's certificate store, so a Home Assistant certificate from a local CA works.
- `settings.json` is written with mode 0600 on Linux, and the Home Assistant URL may no longer contain a user name or password.
- The webhook id returned by Home Assistant is validated before it is used in a request path.
- Connection, command allowlist, update installation, hotkeys, autostart and external images can only be changed from the settings window.
- CI checks the Rust and npm dependencies for known advisories.

## [0.1.0] - 2026-12-07

### Added

- Registers the PC in Home Assistant through the `mobile_app` integration. The token and webhook id are stored in the OS keyring.
- Sensors: CPU usage, memory usage and last boot are on by default. Disk usage, CPU and GPU temperature, battery, local IP, network rates, idle time, user active, camera and microphone in use, session locked, active window, volume, muted and now playing are optional.
- Notifications over the WebSocket push channel, with images and action buttons. They show as system notifications or in the app's own toast window.
- PC commands that Home Assistant can trigger (lock, sleep, shutdown, restart, volume, media keys, open URL and your own programs). All are off until you enable them, and shutdown and restart have a 30 second countdown.
- Quick panel at the tray icon with favorites, the last notifications and CPU and memory.
- Search overlay and global hotkeys that call a fixed service on a Home Assistant entity.
- Optional dashboard window at the tray icon, without access to the app.
- Update check against GitHub Releases, signed, never installs without a click.
- English and German user interface, autostart, single instance.
- Setting "Load images from other servers" (off by default) for notification images.
- Warning on the Connection page when the Home Assistant URL uses `http://` on a host other than this PC.

### Security

- Notification images: only common image types, at most 5 MiB, and only from Home Assistant itself unless you allow other servers.
- WebSocket messages are limited to 2 MiB.
- `nvidia-smi` is stopped after 5 seconds.

[Unreleased]: https://github.com/JamDevLab/hacd/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/JamDevLab/hacd/releases/tag/v0.1.0
