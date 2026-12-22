# Feature research: existing HA desktop companions

Sources (local shallow clones, not committed, read as untrusted data, nothing executed):
HA = hass-agent (C#, WinForms, MQTT + custom integration), IoT = IoTuring (Python, MQTT),
DM = deskmate (Rust + Tauri v2 + React, custom `deskmate_link` integration, MQTT optional),
RD = RikoDEV ha-desktop (C#/Avalonia, mobile_app), IP = iprodanovbg homeassistant-desktop (Electron, webview only),
EL = Elias0505 ha-companion-windows (C#/WinUI 3, mobile_app).
hacd = this project (column added 2026-12-22, state 0.4.0). The other columns are from the first research and were not checked again. Detailed comparison with HASS.Agent 2.2.1: [hass-agent-gaps.md](hass-agent-gaps.md).

Legend: Y = yes, p = partial/opt-in, - = no, `W` = Windows-only in that repo, `L` = Linux supported there, `M` = macOS supported there.
Cells are based on README plus code spot checks; "p" often means "off by default".

## 1. Feature matrix

### Sensors

| Feature | HA | IoT | DM | RD | IP | EL | hacd |
|---|---|---|---|---|---|---|---|
| CPU load | Y W | Y WLM | Y WL | Y WLM | - | - | Y WL |
| CPU temp / fans | p W (GPU temp, perf counters) | Y (temp L/M, fan W?) | Y WL (Win needs helper, "PawnIO") | - | - | - | p WL (temp only, experimental) |
| RAM | Y W | Y WLM | Y WL | Y WLM | - | - | Y WL |
| Disk usage / IO | Y W | Y WLM | Y WL | Y WLM (usage + throughput) | - | - | p WL (usage of one drive) |
| GPU load/temp | Y W | - | Y WL (AMD/Intel on L) | p WLM (nvidia-smi, AMD) | - | - | Y WL (nvidia-smi; AMD on L; load only for AMD/Intel on W) |
| Battery | Y W | Y WLM | Y WL | Y WLM | - | - | Y WL |
| Idle time / last active | Y W (LastActive, timestamp) | - | Y WL (idle, last activity opt-in) | - | - | Y W (idle bool + minutes) | p WL (L: GNOME only) |
| Active window | Y W (+ named window) | Y WLM | p WL? (opt-in; Linux says no) | Y W | - | Y W (process name only) | p W |
| Current user / logged users | Y W | Y WLM | Y WL | - | - | p W (session state) | - |
| Session locked | Y W (SessionState) | - | Y WL | Y W | - | Y W | p WL |
| Camera in use | Y W | - | p W (opt-in) | Y W | - | Y W | p WL |
| Mic in use | Y W | - | p W (opt-in) | Y W | - | Y W | p WL |
| Audio volume / devices | Y W (volume, devices, per-app) | Y LM (volume) | Y WL (volume, mute, device select W) | Y W (devices, in use) | - | p W (audio_playing) | p WL (volume, mute, output select) |
| Media player entity | Y W (needs HA integration) | - | Y WL (MPRIS on L) | - | - | - | p WL (own integration) |
| Network (throughput, Wi-Fi) | Y W | Y WLM (Wifi) | Y WL (Wi-Fi name W) | Y WLM (SSID/BSSID W) | - | - | p WL |
| Uptime / boot time | Y W | Y WLM | Y WL | Y WLM | - | Y W (last_start) | Y WL |
| Monitor / display on | Y W (MonitorPowerState) | Y WL (Monitor, dpms) | Y WL? | p W (count + resolution) | - | Y W (display_on) | Y WL (`monitor_on`) |
| Fullscreen / presenting (user state) | Y W (UserNotificationState) | - | Y W | - | - | Y W | p W |
| Custom (PowerShell / WMI / process / service / window open) | Y W | Y (Terminal cmd) | Y W (custom sensors) | - | - | - | p WL (own programs) |
| Bluetooth, printers, Windows updates, screenshot, device sensors (accel, light...) | Y W | - | - | - | - | - | - |
| Hostname, OS, DE, time | p | Y WLM | Y | - | - | - | - |

### Commands (HA -> PC)

| Feature | HA | IoT | DM | RD | IP | EL | hacd |
|---|---|---|---|---|---|---|---|
| Shutdown / restart | Y W | Y WLM (sudoers on L/M) | Y WL | - | - | Y W (shutdown only) | p WL |
| Sleep / hibernate | Y W | Y WLM | Y WL | - | - | Y W (sleep) | p WL |
| Lock | Y W | Y WLM (per DE on L) | Y WL | - | - | Y W | p WL |
| Sign out | Y W | - | Y W | - | - | - | p WL |
| Monitor off / on | Y W | Y WL | Y W (plus brightness) | - | - | p W (off only) | Y W |
| Launch URL | Y W | - | Y WL | - | - | - | p WL |
| Launch / close app | Y W | - | Y W | - | - | Y W (whitelist, absolute .exe) | p WL (launch, own entries) |
| Custom command / script | Y W (cmd, PowerShell) | Y (Terminal) | Y W (buttons, switches, sliders) | - | - | - | p WL (own entries, no shell) |
| Key presses (single / combo / type text) | Y W | - | Y W (combos, text, presentation) | - | - | - | - |
| Volume set / mute | Y W (+ per-app, in/out device) | Y LM | Y WL | Y W (via notify cmd) | - | Y W | p WL (no per-app, no input device) |
| Media keys / media control | Y W | - | Y WL | - | - | - | p WL |
| Notify on PC (basic) | Y W | Y WLM | Y WL | Y WLM | - | Y W | Y WL |
| Switch virtual desktop, display mode, radios | Y W | p W (DisplayMode) | - | - | - | - | - |
| TTS, clipboard sync, file send | p (TTS via integration) | - | Y W | - | - | - | p WL (TTS only) |

### UI / platform features

| Feature | HA | IoT | DM | RD | IP | EL | hacd |
|---|---|---|---|---|---|---|---|
| Notifications with images | Y W | - | Y WL | p (unverified) | - | p (unverified) | Y WL |
| Notification actions (buttons -> event) | Y W | - | Y WL | Y WLM (`mobile_app_notification_action`) | - | Y W (same event) | Y WL (plus text reply) |
| Notification replace/clear by tag | - | - | Y (tag) | - | - | p (tag parsed) | Y WL |
| Quick actions (popup w/ entities) | Y W (hotkey) | - | Y (panel, tray quick actions) | Y (tray flyout tiles) | - | Y (quick panel) | Y WL (quick panel) |
| Tray + embedded HA dashboard (webview) | Y W (WebView2) | - | Y WL (own window) | - (native tiles, no webview) | Y WLM (Electron) | Y W (WebView2) | p WL |
| Global hotkeys | Y W | - | Y W, X11 only on L | - | Y (toggle window) | Y W | Y W, X11 only on L |
| Satellite service / headless daemon | Y W (Windows service) | Y (it is a CLI) | Y W service + Linux systemd daemon | - | - | - | - (planned) |
| Autostart | Y W | - | Y | Y WLM | Y | Y W | Y WL |
| Auto-update | Y W | - | Y W | Y (checks GitHub) | Y | - | Y WL (asks first) |
| mDNS discovery of HA | - | - | Y | - | Y (bonjour) | Y | Y WL |
| Windows -> HA automation rules inside the app | - | - | - | - | - | Y W | - |
| Local notify rules (entity change -> toast) | - | - | - | Y (history) | - | Y W | - |
| Stream Deck plugin, screen time/family rules | - | - | Y W | - | - | - | - |

### Protocol used

| | HA | IoT | DM | RD | IP | EL | hacd |
|---|---|---|---|---|---|---|---|
| Transport | MQTT + HA integration (HTTP local API :5115 `/notify`) | MQTT (paho) | Custom HA integration over encrypted WS, MQTT optional | `mobile_app` webhook + WS push channel | none (webview) | `mobile_app` webhook + WS push channel, LLAT | `mobile_app` webhook + WS push channel; optional own integration |
| Auth | HA API token for entity list | n/a | Pairing code `DMP1.` | OAuth + PKCE (loopback) | web login in view | Long-lived token (DPAPI) | Long-lived token or browser sign-in, OS keyring |

## 2. Detection per feature (as seen in the repos) and Rust crate suggestions

Crates are "suggestion, unverified": none was checked for current API, maintenance or licence.

| Feature | Windows | Linux | macOS | Rust crates (suggestion, unverified) |
|---|---|---|---|---|
| CPU, RAM, disk, uptime, net throughput, hostname/OS | HA: WMI/PerformanceCounter; RD: PDH query | RD/DM: `/proc/stat`, `/proc/meminfo`, `/sys/class/drm`; IoT: psutil | IoT: psutil | `sysinfo` (DM uses 0.40) |
| Battery | HA: `SystemInformation.PowerStatus`-style; RD custom | `/sys/class/power_supply` (RD) | psutil / IOKit | `starship-battery` or `battery`; or read sysfs directly |
| CPU/GPU temp | HA: perf counters, LibreHW-like; DM: needs kernel driver helper (PawnIO) | hwmon/kernel sensors (DM); GPU via `/sys/class/drm` (AMD/Intel), `nvidia-smi` (RD) | psutil (limited) | `sysinfo::Components`, `nvml-wrapper` |
| Idle time / last active | `GetLastInputInfo` (HA, EL); DM also counts gamepads (XInput) | logind `IdleHint` via D-Bus (DM; set by DE after its idle delay, so can stay "active"); X11 `XScreenSaver` is an alternative | `CGEventSourceSecondsSinceLastEventType` (unverified) | `user-idle`, `zbus`, `windows` |
| Session locked | EL: `WTSRegisterSessionNotification` on own hwnd (SystemEvents.SessionSwitch never fired in unpackaged WinUI); initial state via `OpenInputDesktop` / `WTSQuerySessionInformation(WTSSessionInfoEx)` | logind `LockedHint` (DM) | no stable API (unverified) | `windows`, `zbus` |
| Current user | Environment / WTS | psutil users / logind | same | `whoami`, `sysinfo::Users` |
| Active window | `GetForegroundWindow` + `GetWindowText` (HA), process name via `GetWindowThreadProcessId` (EL) | `xprop -root _NET_ACTIVE_WINDOW` (IoT), X11 only; Wayland has no generic API | `NSWorkspace` (IoT) | `active-win-pos-rs`, `x11rb`, `windows` |
| Camera in use | Registry `HKCU\...\CapabilityAccessManager\ConsentStore\webcam\<app>` (+ `NonPackaged`): `LastUsedTimeStart > LastUsedTimeStop` or Stop==0 (RD, HA, EL). Newer Win11 builds keep a positive Stop while capturing; DM uses Media Foundation sensor activity monitor (Win10 2004+) and falls back to registry. | Not in repos. Idea: any process holds `/dev/video*` open (scan `/proc/*/fd` symlinks, or `fuser`) | not in repos (CMIO, unverified) | `winreg`, `windows` (Win32_Media_MediaFoundation), `procfs` or manual `/proc` walk |
| Mic in use | Registry ConsentStore `microphone` (same logic); DM: active Core Audio session on any active capture endpoint (`IAudioSessionManager2`, `AudioSessionStateActive`) | Not in repos. Idea: PulseAudio/PipeWire source-outputs (`pactl list source-outputs`, or `libpulse` subscribe) non-empty, ignoring monitor sources | not in repos | `windows`, `libpulse-binding`, `pipewire` |
| Audio volume / mute | HA: CoreAudio (NAudio-like); DM: `IAudioEndpointVolume` | DM: `wpctl get-volume @DEFAULT_AUDIO_SINK@` else `pactl get-sink-volume` (fixed args, value clamped 0-100); IoT: `pactl` | IoT: `osascript -e 'get volume settings'` | `windows` (Win32_Media_Audio), `libpulse-binding`, or shell out to `wpctl`/`pactl` |
| Audio device select / in-use | HA: set default in/out device; RD: `WindowsAudioEndpoint` (peak-level check for "output active") | not in repos | not in repos | `windows`, `wasapi`, `cpal` (list only) |
| Media player (title, state, control) | HA: Windows media session (GSMTC) via MediaManager; DM: `Media_Control` (WinRT GlobalSystemMediaTransportControls) | MPRIS on session bus, prefer "Playing" over "Paused" (DM `linux/media.rs`) | MediaRemote (unverified) | `windows` (Media_Control), `mpris` or `zbus` |
| Network / Wi-Fi | HA/RD: NetworkInterface, WLAN API (SSID/BSSID, RD `WindowsWifiInfo`) | IoT: `nmcli`/iwgetid style; DM: counters | IoT: `airport`/networksetup | `sysinfo::Networks`, `wifiscanner`, `if-addrs` |
| Monitor state | HA `MonitorPowerStateSensor`; DM: `RegisterPowerSettingNotification(GUID_CONSOLE_DISPLAY_STATE)` (dimmed counts as on) | IoT: `xset q` (DPMS, X11 only); Wayland: compositor-specific | `pmset`/`caffeinate` (unverified) | `windows` |
| Monitor off/on cmd | `SendMessage(HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER, 2)` (IoT via ctypes) | `xset dpms force off/on` (IoT) | `pmset displaysleepnow` (unverified) | `windows` |
| Fullscreen / presenting | `SHQueryUserNotificationState` (HA, EL: states 2,3,4) | - | - | `windows` |
| Shutdown / restart | `shutdown.exe` / `ExitWindowsEx` (DM: Win32_System_Shutdown) | DM daemon: systemd + polkit rule (`deskmate` user may only suspend, hibernate, poweroff, reboot); IoT: `gnome-session-quit`, `poweroff` + sudoers | IoT: sudoers `/sbin/shutdown` | `system_shutdown`, `zbus` (logind `PowerOff`), `windows` |
| Sleep / hibernate | `rundll32 powrprof.dll,SetSuspendState` (IoT, HA) | logind Suspend/Hibernate; hibernate only offered if logind `CanHibernate` says yes (DM) | `pmset sleepnow` | `zbus`, `windows` |
| Lock | `rundll32 user32.dll,LockWorkStation` (IoT) | `loginctl lock-session`; per-DE fallbacks `gnome-screensaver-command -l`, `qdbus org.freedesktop.ScreenSaver /ScreenSaver Lock` (IoT) | `pmset`/CGSession (unverified) | `windows`, `zbus` |
| Launch URL / app | `Process.Start`, ShellExecute (HA); EL: whitelist of absolute `.exe` paths | `xdg-open` (DM `linux/open.rs`) | `open` | `open`, `tauri-plugin-opener`/`shell` |
| Key presses | HA: `SendKeys`/`keybd_event`; DM: `SendInput` (Win32_UI_Input_KeyboardAndMouse) | X11 only in practice; Wayland blocks synthetic input | CGEvent (needs accessibility perm) | `enigo`, `windows` |
| Custom commands | PowerShell / cmd (HA), shell (IoT Terminal), scripts as buttons/switches/sliders (DM) | shell | shell | `std::process::Command` (never pass raw HA strings through a shell) |
| Notifications (display) | HA: Windows toast; RD: toast via COM activation; DM: WinRT `UI_Notifications` | RD: `notify-send --wait`; DM: D-Bus `org.freedesktop.Notifications` (`linux/notify.rs`) | RD/IoT: `osascript display notification` | `tauri-plugin-notification` (actions on desktop are limited, check), `notify-rust`, `windows` toast |
| Hotkeys | `NHotkey` (HA), `RegisterHotKey` | X11 only (DM); Wayland needs portal `GlobalShortcuts` (unverified) | CGEventTap/Carbon | `tauri-plugin-global-shortcut` (DM uses it) |
| Autostart | registry Run key / task | `~/.config/autostart` (RD), systemd user | LaunchAgent | `tauri-plugin-autostart` |
| Single instance | - | - | - | `tauri-plugin-single-instance` |
| Secret storage | DPAPI (EL, RD), Credential Manager (DM) | `secret-tool` / Secret Service keyring (RD, DM) | Keychain (RD) | `keyring` |
| mDNS discovery | bonjour / mDNS `_home-assistant._tcp` | same | same | `mdns-sd` |
| HA HTTP/WS | - | - | - | `reqwest`, `tokio-tungstenite`, `rumqttc` (DM) |
| Service while logged out | HA: Windows service + named-pipe gRPC; DM: Windows service | DM: systemd unit `deskmate-service`, hardened, own user | - | separate bin in workspace (DM has `crates/core`, `crates/service`) |

## 3. Tech stack and UI approach of the three desktop apps

| | DM (deskmate) | IP (iprodanovbg) | EL (Elias0505) |
|---|---|---|---|
| Stack | Rust + Tauri v2 (tray-icon), React 19 + Vite UI; plugins autostart, single-instance, global-shortcut, updater | Electron 21, plain HTML; `electron-store`, `bonjour-service`, `electron-traywindow-positioner`, `auto-launch` | C# .NET 10, WinUI 3, WebView2, `H.NotifyIcon.WinUI` |
| Platforms | Windows (x64/ARM64), Linux preview | Win/Linux/macOS | Windows 11 only (Core lib is portable) |
| Dashboard embedding | Separate Tauri window: `WebviewWindowBuilder::new(.., WebviewUrl::External(url))`; URL built from HA base plus a path only (rejects `://`, `//`, `\`, other host/scheme) | One `BrowserWindow` (tray popup, optional detached) `loadURL(<HA url>)`; `index.html` is only a URL/instance picker that probes `/auth/providers` | WebView2 in quick panel and dashboards page; real Lovelace 1:1 |
| Login in webview | User logs in once in the HA login page inside the webview; session persists in the app's webview profile (cookie/localStorage). The remote page gets no Tauri capability, so HA JS cannot call `invoke`. | Same: user logs in on HA's own page; Electron profile keeps it. `clearStorageData()` in the "reset" menu item. `nodeIntegration: true`, `contextIsolation: false` on the picker page (a bad idea once a remote page is loaded). | **Auto-login with the long-lived token**: `AddScriptToExecuteOnDocumentCreatedAsync` writes `localStorage["hassTokens"] = {hassUrl, clientId:null, expires:9999999999999, refresh_token:"", access_token:<LLAT>, expires_in:315360000}`. Script runs only if `window.top === window.self` and `location.origin === HA origin`, so iframe cards get nothing. |
| Navigation guard | none beyond external-link handler (`setWindowOpenHandler` -> `shell.openExternal`) | same | Top-level navigation only to HA origin; foreign nav cancelled and opened in system browser only if user-initiated (2 s debounce); `about:blank` blocked (inherits initiator origin); cert-error bypass only for HA origin, evaluated per event |
| Tray | tray menu + quick actions + hotkey -> window | Tray icon hover/click toggles popup, Ctrl/Cmd+Alt+X shortcut, multi-instance switching | Tray, Win+Ctrl+H right-edge quick panel |
| HA data path (non-web) | DM integration (WS), not the webview | none | REST + WS (`mobile_app` push channel) |

Other related apps for the auth question:
- HA (HASS.Agent): WebView2 for its WebView command/tray webview; user logs in inside it (no token injection seen in code; WebView2 profile keeps the session).
- RD does **not** embed HA. It renders its own tiles from WS state and logs in with OAuth (see below).
- OAuth for native clients (RD `HaOAuthLogin`): `client_id=http://127.0.0.1:{port}/`, `redirect_uri=http://127.0.0.1:{port}/callback`, open `{base}/auth/authorize?response_type=code&client_id&redirect_uri&state` in the system browser, catch code on a loopback listener, POST `{base}/auth/token` (PKCE verifier + `state` check). Yields access + refresh token. Pick the free port by binding 0 first, but beware the race where another process grabs the port (they use state + PKCE so a stolen code is useless).
- Suggestion, unverified: for Tauri + OAuth tokens, inject the same `hassTokens` shape with the real `refresh_token`, `expires` (ms epoch), `clientId` equal to the one used at `/auth/authorize`, and `hassUrl`, so the HA frontend refreshes tokens itself. EL's empty-refresh-token trick only works with a LLAT (never expires). A second option the official apps use is HA's `external_auth=1` mode (frontend asks the host app for tokens via `window.externalApp`); not present in any of these repos, needs checking against the frontend source.

## 4. Lessons and pitfalls

Protocol (mobile_app):
- Register once via `POST /api/mobile_app/registrations` (needs bearer token), then use only `/api/webhook/<webhook_id>` (no token needed, the id is the secret; keep it in the secret store). `supports_encryption:false` works. Request `app_data.push_websocket_channel=true` to get notify delivery over WS with no FCM/APNs (RD, EL).
- Subscribe `mobile_app/push_notification_channel` with `webhook_id` and `support_confirm:true`; answer every message with `hass_confirm_id` via `mobile_app/push_notification_confirm` (RD `HaClient`).
- Button taps go back through webhook `fire_event` as `mobile_app_notification_action` (RD, EL).
- Webhook 404/410 means the device was deleted in HA: detect and re-register (RD `MobileAppWebhookNotFoundException`). `registrations` POST always creates a new device; renaming must use webhook `update_registration` (RD comment).
- Remote commands via `notify.mobile_app_<slug>` with `message: command_*` are an app-side convention (RD, EL), not an HA feature: parse them, gate each one behind an opt-in (EL: all off by default, `launch` only whitelisted absolute paths), and bound/dedupe message ids (EL `BoundedIdSet`).
- EL registers sensors as disabled when the user turns reporting off; pushes on state change (coalesced ~500 ms) plus 60 s heartbeat, and a last bounded push before lock/suspend/shutdown. RD polls every 30 s.
- Do not give `is_locked` a `lock` device class (HA's `lock` class means the opposite polarity; EL comment).
- mobile_app has no media player, no per-sensor push of images, and no entities for commands; DM and HA needed their own integration for that. If you want media player/buttons, plan an optional custom integration or MQTT later.

Detection:
- Windows camera/mic registry (ConsentStore): current Win11 builds keep a positive `LastUsedTimeStop` while still capturing, so the old "Stop == 0" test fails. DM issue #4 and HA hit this. RD uses `Start > Stop`, DM prefers live APIs (Media Foundation sensor activity, Core Audio sessions) with registry as fallback; a live "nothing" wins over a stale registry value. Do not use audio peak level for mic (ambient noise).
- Windows session lock: `SystemEvents.SessionSwitch` never fired in unpackaged WinUI (EL); use `WTSRegisterSessionNotification` on a hidden window and probe the initial state once.
- Linux idle via logind is only as good as the desktop's own idle hint; GNOME/KDE set it after their idle delay.
- Linux active window, DPMS state, key presses and global hotkeys are X11-only; plan Wayland as "unsupported/partial" up front (IoT uses `xprop`/`xset`, DM hotkeys X11 only).
- Linux power buttons need polkit or sudoers; Ubuntu 22.04's polkit is too old for JS rules (DM). Ignore power buttons for 5 min after boot/wake so an automation cannot shut the PC down right after connecting (DM).
- Sleep notice to HA can be lost because NetworkManager drops the link before the app's goodbye (DM): show "disconnected", not "sleeping".
- Wi-Fi SSID, active window title and camera/mic reveal private info: opt-in, off by default (DM, RD, EL all do this).

Security / webview:
- Never expose Tauri `invoke` to the remote HA origin (DM: no capability for the remote window; restrict the `capabilities` remote URL list).
- Guard top-level navigation and `window.open` to the HA origin; open foreign links in the system browser only on user gesture; block `about:blank` (EL).
- If injecting tokens: only in the top frame and only on the exact HA origin; Lovelace iframe cards run foreign code.
- Self-signed certs: opt-in, scoped to the HA host, read per event (EL found a stale handler kept accepting bad certs after the toggle was turned off).
- Build HA URLs from base + path, never from a user/HA-supplied full URL (DM `dashboard_url`).
- HA camera proxy (`/api/camera_proxy`) with changing `width/height` distorts permanently in an embedded view; EL ships a script that fixes the size per camera (see `CameraStillFixScript`).
- Electron IP: `nodeIntegration:true` plus loading remote content is a risk; Tauri's capability model avoids this by default.

Packaging / UX:
- Unsigned Windows installers hit SmartScreen (DM, EL); plan signing early.
- MQTT-only tools (IoT, HA) need a broker and, for HA, an HA-side integration for notifications and media; DM's own README says its integration replaces MQTT. For this project mobile_app avoids both and is the lowest friction. (Since 0.4.0 an optional integration adds command entities and a media player.)
- Satellite/service mode (HA, DM) means a second binary, IPC (named pipes/gRPC in HA) and a second credential location. Defer until the core app is stable.
- Keep platform code behind per-OS interfaces with a Null implementation (RD: `ISystemSensorCollector`, `INativeNotifier`, `ISecretStore`, `IAutostartManager`, each with Windows/Linux/Mac/Null classes); DM splits `crates/core` (portable) from `crates/service`.
- Unit-test parsers (DM tests `wpctl`/`pactl` output parsing including locale: German `Stumm: nein` yields None); do not rely on localized CLI output.
