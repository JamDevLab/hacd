# Changelog

**English** · [Deutsch](CHANGELOG.de.md)

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.5.1] - 2027-01-01

### Added

- Sensors: rules for the title of the active window (Windows). You enter a text such as "Zoom" and Home Assistant gets on or off. The title is checked on the PC and is not sent.

### Changed

- **Check your automations:** the sensor "Active window" now sends only the program, for example `firefox.exe`, and no longer the window title. The title has its own sensor "Active window title", which is off after the update. If an automation uses the title, switch that sensor on or add a title rule. Titles that were already sent stay in the history of Home Assistant.
- Connection: the second address is at the bottom of the page and collapsed. If you use one, its title line shows the address in use.

### Fixed

- PC commands: the limit of one run per 5 seconds could be bypassed by adding a changing `id` to a command. Only your own programs are now limited per id.
- "Reset all settings" deleted your home Wi-Fi names but kept the address, so the app would send its token to an `http://` address on any Wi-Fi again. The names now stay.
- If the settings file could not be written, a PC command or the option for external images could stay switched on although the settings showed it as off.
- Notification images from other servers: more spellings of local addresses are blocked, for example `[::ffff:192.168.1.1]`.
- Linux (.deb): the light quick panel was installed but not found, so the web view panel opened instead.
- Linux (.deb): "Install and restart" failed because the app was offered the AppImage. This works from the update to 0.5.1 on.
- Linux: `<` and `&` in notifications are shown as text on desktops that support markup.
- The Wi-Fi sensors kept the last network and signal after the Wi-Fi was disconnected. They now become unavailable.
- Script sensors: after a change the program runs at once. Before, the old value could stay until the old interval had passed.
- Integration: commands reach the right PC when you rename it or when two devices have the same name.
- Windows: the Wi-Fi name is read in every display language. Before, only English and German worked, so in other languages the home Wi-Fi names did not protect the token.
- With home Wi-Fi names set, the browser login and a dashboard with its own `http://` address no longer send anything on a foreign Wi-Fi. This also applies through a VPN.
- Restoring a backup lists new PC commands and server addresses, not only programs. A new Home Assistant address makes the app forget the saved token. Backups with a sound on a network share are refused.
- "Disconnect" also deletes the token of an older installation, which could come back at the next start.
- Shutdown and restart stop when the toast window with the Cancel button is lost, when you disconnect, or when you switch the command off during the countdown.
- Many notifications, sounds or images at once no longer fill the memory. Answers from the server have a size limit. At most 32 notifications and 16 commands run at the same time, the rest is dropped.
- Images from other servers: names that lead to a local address are blocked, and so are Tailscale addresses (`100.64.0.0/10`). With a proxy on a local address these images no longer load.
- The browser login no longer hangs when another program keeps a connection to its local port open.
- Integration: the volume slider shows the real volume when the sensor "Volume level" is on.
- Integration: the list of PCs shows which user registered each one.
- Linux: `zbus` and `zvariant` are updated because of RUSTSEC-2026-0724, RUSTSEC-2026-0740, RUSTSEC-2026-0741 and RUSTSEC-2026-0752.

## [0.5.0] - 2026-12-25

### Added

- Light quick panel: the "…" on a light, thermostat, cover or media player tile opens its details (brightness and colour, target temperature and modes, position, volume and place in the title).
- Light quick panel: the last 3 notifications are listed under the tiles.
- Light quick panel: history graph on sensor tiles, camera image, cover art, profile pictures and the person map.
- Camera cards: the picture can be rotated by 90, 180 or 270 degrees.
- Light quick panel: a camera opens on up to a quarter of the screen, and on the full screen after another click.
- Light quick panel: the size can be changed and is remembered, and the panel can stay loaded in the background (off by default).
- Sensor cards: a click opens the history graph with a scale and times, and the mouse shows value and time of a point (both quick panels).
- Person cards: the distance to home in the corner (option of the card).
- Camera cards: choose which part of the picture the card shows, for example with an upright camera.
- Hotkeys can send the event `hacd_hotkey` to Home Assistant instead of switching an entity. "Example" shows the matching automation.
- PC command `command_brightness` sets the screen brightness: laptop screens on Windows and Linux, external monitors on Windows if they support DDC/CI. With the integration it is a slider.
- Second address of Home Assistant (page Connection), for example the external one for a laptop. The app uses it while the first one does not answer. If the first one uses `http://`, you can limit it to your home Wi-Fi.
- 3D printer card for Klipper printers with the Moonraker integration: progress, time left, temperatures, webcam, and buttons to pause, resume and cancel the print.
- Sensors for paired Bluetooth devices (connected or not, Windows and Linux) and for open windows of a program (Windows).

### Changed

- New installs use the light quick panel. After an update your current panel stays; switch over under Quick panel > "Light quick panel".
- If the light quick panel cannot open its window (no OpenGL 2, as in some virtual machines), the app opens the web view panel instead.
- Light quick panel: names are semibold and the text uses the Windows 11 system font.
- Light quick panel: a thermostat in one cell shows current and target temperature with bigger buttons, and is orange while heating or blue while cooling.
- The settings window opens larger and remembers its size. Pages show their sections side by side, and the quick panel editor shows the panel next to the options of the selected card.
- Long explanations in the settings are behind a "?" button.
- PC commands: "Example" only shows the YAML for that command.

### Fixed

- The sensor "Monitor on" could be unavailable on Windows because the app read it before Windows had reported the state.
- Person cards show a person who is at home without coordinates at the home zone. If the map is off or there is no location, the card says so.
- Media player cards show covers from the internet (from the copy in Home Assistant).
- The person map stayed empty in a large quick panel. Map tiles that did not load are asked for again.
- Script sensors and custom programs: a program that leaves another one running in the background no longer blocks the app, and output with characters in an old Windows code page is no longer lost.
- Dashboard: a full address on Home Assistant also switches to the second address.
- Quick panel: choosing another entity for a camera or sensor card, or another number of hours for the graph, shows the new picture or graph at once.
- Camera pictures and graphs no longer disappear when a single reload fails.
- Media player cards load the cover again when it arrives after the title, and no longer show the cover of the previous track.
- Integration: the media player no longer shows an old volume when the PC does not report one.

## [0.4.1] - 2026-12-23

### Added

- Assist: speak instead of typing. Hold a hotkey while you talk or click the microphone in the Assist window. Your preferred voice assistant in Home Assistant answers, and the app can read the answer aloud. Off until you set a hotkey or click the microphone.
- Values in the tray: up to three sensors from Home Assistant as numbers, each with its own icon and color.
- PC command `command_monitor_on` wakes the screens (Windows), and the sensor "Monitor on" shows whether a screen is on. The sensor is off by default.
- Sensors for more drives, network adapters and running programs and Windows services, up to 10 of each kind.
- Windows sensors for pending updates, a required restart and print jobs. Off by default.
- PC commands `command_audio_input` (default microphone) and `command_app_volume` (volume of a single program). With the integration the microphone is a select entity.
- Quick panel card "PC command": starts one of your own programs on this PC without Home Assistant.
- GPU load for AMD and Intel on Windows (experimental, no temperature).
- Integration: button that turns the PC on over the network (Wake-on-LAN). For this the app reports the PC's MAC address to Home Assistant.
- Ready-made examples for script sensors on Linux, for instance pending updates or the status of a service.
- "Test" button for script sensors: runs the program once and shows the value or the error.
- The setup on first start asks which functions you want to use.

### Changed

- "Reset all settings" shows the setup steps again after the restart.
- Sensors page: the drives, adapters, programs, services and script sensors you added show their current value.
- Connection page: you switch between signing in with the browser and with a token, and only the fields for that way are shown. The current connection is at the top.

### Fixed

- Windows: the start menu entry is now called "HA Companion Desktop (hacd)", so the search also finds it by "hacd".
- Entity picker: long names and entity ids wrap instead of running into each other.
- Hotkeys: quick presses in a row each switch the entity. Before, the app dropped presses within half a second, and Home Assistant ran a second toggle with the old state until the device had answered.
- Script sensors: renaming a new sensor right after saving it no longer creates a second entity in Home Assistant.
- Hotkeys: Ctrl+Pause works on Windows. While you record a key, all hotkeys are off, so a key that is already in use can be recorded too.
- Hotkeys on Windows: keys such as `#`, `ü` or `-` and the swapped Y and Z work on German and other non-US keyboards, and the page shows the character printed on the key.
- Linux: "Microphone in use" now also works with Bluetooth headsets (needs `pactl`).
- Windows: "Microphone in use" and "Camera in use" could stay off during a call, for example in Discord. The app now asks Windows directly whether an input device is recording or a camera is streaming. The registry is only used when Windows does not answer.

## [0.4.0] - 2026-12-22

### Added

- Optional Home Assistant integration (`custom_components/hacd`, installable with HACS): buttons, a media player, volume, mute, keep-awake and audio output as entities of the PC's device. It sends the same `command_*` messages as before; the app still only runs what you switched on. See [Integration](docs/INTEGRATION.md).
- Diagnostic sensor `hacd_capabilities`: the enabled commands and the audio outputs, read by the integration.
- The integration's media player plays audio files from Home Assistant and spoken text (TTS), with the media browser.
- Notification actions with a text field (`REPLY` or `behavior: textInput`); the text comes back as `reply_text`.
- Option "Tell Home Assistant if this PC is at home": fills the PC's `device_tracker`. Off by default, no coordinates.
- Assist: type a sentence in a small window (tray menu, "assist" in the search, a quick panel card or a hotkey), Home Assistant runs it and answers.
- Setup on first start: three short steps with an example of the quick panel to try out.
- Tray menu: entries can be hidden and moved (Tray page). Settings always stays.
- PC command `command_tts`: reads a text aloud on the PC. Home Assistant makes the speech; the integration is not needed.
- Search field on the Sensors and PC commands pages; it also finds names like `command_tts`. "Only switched on" hides the rest.
- Settings backup: save to a file and restore it. Token and device id are not included.
- Integration: binary sensor "Online", and the PC's sensors become unavailable when the PC is gone, also after a crash or in standby.
- Spacer card: an empty cell for gaps in the quick panel grid.
- Experimental "Light quick panel": a small native window (separate program `hacd-light-panel`, included in the installers) instead of the web view panel. It has the grid, card sizes, colours and icons of the web panel, buttons and sliders for the common card types, a light and a dark theme, and a button for the dashboard.
- Commands `command_keep_awake` and `command_allow_sleep` keep the PC from sleeping (Windows `SetThreadExecutionState`, Linux `systemd-inhibit`). Off by default.
- Command `command_audio_output` switches the default audio output by device name (Windows Core Audio, Linux `pactl`). Off by default.
- Sensor "Full-screen app" (Windows, off by default).
- A Stop button next to the sound test, a switch to turn the quick panel off, buttons for the log folder, bug reports and feature requests (Info page).
- A notice appears once per command when Home Assistant sends a command that is switched off.

### Changed

- The quick panel that is kept loaded is paused 10 seconds after it closes (Windows: WebView2 suspended), so it needs less memory and no CPU in the background.
- Quick panel editor: a click on a card in the preview opens it, cards can be duplicated, arrow keys and Del work, unsaved changes are shown and Cancel asks first. A trash icon removes a card, and the buttons have tooltips.
- Quick panel editor: the entity of a card can be changed, the card fields have visible labels, spacers are marked, and the fields close with the X, Esc or a second click on the card. Another card type keeps the size, icon and colour.
- When the app quits or the PC shuts down, its sensors become "unavailable" in Home Assistant instead of keeping the last value.

### Fixed

- Settings: changes on a page with a Save button (hotkeys, custom programs, script sensors, dashboard, quick panel editor) no longer get lost silently. Changing the page or closing the window asks whether to save or discard them.
- In the quick panel editor only the upper part of a card reacted to clicks and dragging.
- Notifications, commands and the quick panel stayed off after a Home Assistant restart until the app was restarted, when Home Assistant answered before its mobile app part was ready.
- With a short sensor interval, slow readings were taken for a wake-up from standby and all values were sent again.
- An unreadable settings file is kept as `.bak` before defaults are used, and settings are safely on disk before they replace the old file.
- Closing the shutdown countdown notification with × now cancels the command instead of leaving it pending.
- "Resend all sensor values" also resends the slow sensors, and a reconnect stops the old push channel task.

## [0.3.4] - 2026-12-13

### Changed

- The person card shows the person's Home Assistant picture instead of the icon (unless the card has its own icon).
- The icon picker in the quick panel editor looks like a button, with a "Change" label and an arrow. The default-icon button spans the whole row, and the person icon can be picked (to show it instead of the picture).
- The Windows installer file uses the app icon.

## [0.3.3] - 2026-12-13

### Added

- Option "Keep the quick panel loaded in the background" (on by default): opens at once. Off, the idle app uses about 50 MB instead of 200 MB or more, and the panel opens in 1 to 2 seconds.

## [0.3.2] - 2026-12-13

### Changed

- Idle memory: the toast window is created only while a toast is shown, so a tray-only app holds no webview.

### Fixed

- Toasts of the app's own notification window stack again, and the window grows for notifications with an image instead of scrolling.

## [0.3.1] - 2026-12-13

### Changed

- The dashboard URL may be another address than the Home Assistant URL (for example your local one while HA is set to its external URL). The settings page only shows a warning.

### Fixed

- Browser login: a second attempt failed because Home Assistant refuses a long-lived token name that is already used. Each login now uses a new name, and an error shows Home Assistant's reason.
- Browser login: a stalled or broken local connection no longer ends the login.

### Security

- `set_check_updates_on_start` checks that it is called from the settings window.
- The external IP lookup limits the bytes it reads, also without a `Content-Length` header.
- The updater signing key is only available to the build step of the release workflow.

## [0.3.0] - 2026-12-13

### Added

- Every card can have its own icon and a colour for its "on" state. The icon picker shows the icons and accepts any Home Assistant (Material Design) icon by name, or the icon HA sets on the entity.
- New card types: lock (asks before unlocking), vacuum, humidifier, alarm panel (arm home, away, night, disarm; no code entry), weather (display) and media player (cover art, play/pause, previous/next, seek and volume in a popup).
- Sensor card with a graph of the last 1 to 168 hours (from HA's history), for `sensor` and `input_number` entities.
- "Search network" on the connection page finds Home Assistant via mDNS.
- "Sign in with browser" on the connection page: log in on Home Assistant's own page instead of pasting a token.
- New sensors (off by default): Wi-Fi network name and signal strength, latency to Home Assistant, external IP address.
- Script sensors: run your own programs on a schedule and send their output (number, text or JSON with attributes) as sensors.

## [0.2.0] - 2026-12-12

### Added

- A language setting (system, German, English) on the General page. It also drives the tray menu (after a restart).

- Person cards can open a map in a popup over the quick panel (OpenStreetMap tiles; drag to move, wheel or buttons to zoom). Off by default; the tile server sees your IP address and the map area. The map follows the person and shows when HA last updated it.
- Popups are now a card in the middle of the quick panel with a margin, so the panel stays visible around it. The quick panel editor now works on the card preview itself: click a card to edit it, drag to reorder, undo with a button or Ctrl+Z. Every card can have its own name (empty: the name from Home Assistant). Camera cards open a bigger, refreshing image.
- Climate and cover cards with details: a click toggles as before, the ⋯ menu opens the popup. The camera popup reloads every second.
- Climate range mode (`target_temp_low`/`high`) with two steppers. Cover quick positions are editable per card (default 20/50/100 %), and the layer shows the percentage.
- Cover cards: quick positions 20/50/100 %, a position bar on the tile, a fixed layer layout and an optional popup. The person map shows the HA picture as marker and the GPS accuracy circle.
- The tray menu follows the OS language (German or English). The settings window footer shows only the version.
- Climate cards have a "Details in a popup" option for air conditioners: big target stepper, all HVAC modes, fan, swing and preset. Heating keeps the small corner layer.

## [0.1.1] - 2026-12-12

### Added

- The Quick panel settings page shows a preview of the real card grid; the page scrolls while you drag a card near its edge.
- Person cards show their distance to home on click.
- Own Quick panel, Tray and Dashboard pages in the settings; new option "Keep the dashboard loaded in the background" (faster opening, more memory).
- Info page: "Reset all settings" with confirmation; keeps the connection and registration, then restarts.
- PC commands: the Example popup has tabs per command group (basic, volume and media, open URL, custom program, play sound).
- Search page: pattern list is editable in place, example patterns can be added with a click, short explanation of `*`.
- The quick panel is larger by default (460 x 640 px).
- Quick panel cards: new switch cards are 2 wide, camera cards 3 x 2; sizes 3x1 and 3x2 can be chosen.
- Notification sound: system sound, silent, or your own sound file (wav, mp3, ogg, flac) (with a test button), under Notifications.
- System notification sounds can be picked by name (as in the ntfy app), with a test button.
- Sensors > Advanced: the update interval (normal and fast) can be changed.
- Quick panel cards show a spinner and the new state at once after a click; without confirmation from HA after 6 s the click is taken back and an error is shown.
- The entity filter on the Search page suggests entities (by name or entity id) while you type.
- Sensor "Audio playing" (off by default): whether sound plays on the default output.
- Sensor "VPN active" (off by default): a VPN-like network interface exists (judged by name).
- Sensors page: choose the drive for the disk sensor and the interface for the network rates (default: system drive, all interfaces summed).
- Disconnect button on the Connection page: stops sending and forgets the access token; the device stays registered in HA, so connecting again does not create a duplicate.
- Custom PC command arguments can contain spaces when put in double quotes.
- PC commands `command_play_sound` and `command_stop_sound`: HA can play a sound file (wav, mp3, ogg, flac) from its own server on the PC (off by default).
- Subtle animations: popups fade in, buttons and cards react to presses and state changes, connecting dots pulse. Disabled when the system asks for reduced motion.
- A second tray click now swaps the popups in both directions: with the dashboard as left-click target it closes the dashboard and opens the quick panel.
- Quick panel editor: drag cards by the grip to reorder them (the arrow buttons stay).
- A system notification names the error when the sensors or the push channel stop working (can be switched off under General). The tray menu no longer grows wide with long error texts; the full text is in the tray tooltip.
- Quick panel and dashboard can optionally be moved and resized (Tray page, off by default). Position and size are remembered, with a reset button.
- Search overlay: optional entity filter (hide or show only listed entities, ids or `*` patterns).
- The quick panel shows typed cards on a grid of 2 to 6 columns (up to 24 cards, sizes up to 3x3): entity, button, switch, person, light (brightness slider), cover (open, stop, close, position), climate (target temperature and mode), camera (still image, reloaded every 5 to 300 seconds while the panel is open) and custom (one allowlisted service call). Edit them on the Quick panel page: type, size, order, columns.
- Every service call from the app now passes one allowlist of domains and services. Custom cards cannot call anything else and cannot choose a target.
- The favorites list now follows the quick panel cards (their switchable entities) and is migrated into plain 1x1 entity cards on first start.
- Quick panel: light, cover and climate cards can be 1x1. A click on the tile switches; a corner button opens a layer with brightness, a colour picker (hue and saturation sliders, no system dialog), cover controls or the climate target stepper and modes. Climate cards got a new look with state colours.

### Changed

- Sensors page: the drive and interface selects sit inline in the sensor row.
- The quick panel editor and its window options moved from Overview and Tray to the new Quick panel page; "favorites" wording is gone from the settings.
- PC commands page: shorter labels and a cleaner row layout.
- Search page: the domain selection is removed (the entity filter replaces it); stored domain settings still apply.
- A second click on the tray icon while the quick panel is open closes it and opens the dashboard (if enabled).
- The dashboard window can no longer be resized unless "Resizable" is on.
- License is now Apache-2.0 (previously AGPL-3.0-or-later). The contributor license agreement is dropped; contributions are accepted under Apache-2.0, section 5. Release 0.1.0 stays under the AGPL.

### Fixed

- Large Home Assistant installations no longer break the push channel: the WebSocket message limit is 16 MiB.
- A damaged settings file is copied to `settings.json.bak` instead of being silently overwritten with defaults.
- Double clicks on the tray icon or hotkey no longer try to open a popup window twice.
- The command counter on the overview shows the right total, and settings pages show current values after switching pages.
- Ticking a built-in PC command works even while a custom command row is unfinished.
- Toast notifications stay on screen when several have images, and their timers and content are cleared correctly.
- Windows: the sleep command puts the PC to sleep instead of hibernating it.
- Linux: lock state and log off also work when `XDG_SESSION_ID` is not set; now playing accepts players that send an unsigned track length; idle time also works on KDE.
- The sensor list opens faster and no longer starts `nvidia-smi` on every visit; the camera and microphone scan only runs when one of them is on.

### Security

- The API and WebSocket clients now trust the operating system's certificate store, so a Home Assistant certificate from a local CA works.
- `settings.json` is written with mode 0600 on Linux, and the Home Assistant URL may no longer contain a user name or password.
- The webhook id returned by Home Assistant is validated before it is used in a request path.
- Connection, command allowlist, update installation, hotkeys, autostart and external images can only be changed from the settings window.
- CI checks the Rust and npm dependencies for known advisories.
- Settings, favorites, search and tray changes can only come from the settings window; the stored webhook id is checked at start; image URLs with credentials are refused; external notification images cannot point to this PC or the local network; images load without delaying other notifications; custom command ids and programs are trimmed; Home Assistant URLs with `?` or `#` are rejected.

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

[Unreleased]: https://github.com/JamDevLab/hacd/compare/v0.5.1...HEAD
[0.5.1]: https://github.com/JamDevLab/hacd/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/JamDevLab/hacd/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/JamDevLab/hacd/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/JamDevLab/hacd/compare/v0.3.4...v0.4.0
[0.3.4]: https://github.com/JamDevLab/hacd/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/JamDevLab/hacd/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/JamDevLab/hacd/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/JamDevLab/hacd/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/JamDevLab/hacd/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/JamDevLab/hacd/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/JamDevLab/hacd/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/JamDevLab/hacd/releases/tag/v0.1.0
