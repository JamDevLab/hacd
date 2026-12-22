# HASS.Agent gap analysis

As of 2026-12-22: hacd 0.4.0 against HASS.Agent 2.2.1.

Sources: the enums `SensorType.cs`, `CommandType.cs` and `HassDomain.cs` in the HASS.Agent source (tag 2.2.1), its README and [docs](https://www.hass-agent.io/2.2/), and for hacd the sensor catalog and command list in the code. HASS.Agent was not run. The issues in section 2 were fetched 2026-12 via `gh` (275 issues of hass-agent/HASS.Agent and the top issues of the archived LAB02-Research/HASS.Agent). The 2.3.0 betas are not covered.

Key architectural fact: HASS.Agent sends sensors and commands over **MQTT discovery**. [Without MQTT only its quick actions work](https://www.hass-agent.io/2.2/getting-started/installation/), and notifications and the media player need its HA integration. hacd uses `mobile_app` for sensors, notifications and commands without anything extra in HA. Command entities and the media player need the optional [hacd integration](../INTEGRATION.md).

## 1. Feature comparison

Legend: have / partial / missing, seen from hacd. "Script sensor" means a sensor from the user's own program can cover it.

### Sensors
| HASS.Agent | hacd |
|---|---|
| CpuLoad, MemoryUsage, LastBoot, LastActive, Battery | have (idle time on Linux: GNOME only) |
| Storage (all drives), Network (all cards) | partial: one selectable drive, one selectable interface or the sum |
| WebcamActive, MicrophoneActive | have |
| WebcamProcess, MicrophoneProcess | missing on purpose (privacy) |
| ActiveWindow | have, Windows only |
| NamedWindow, NamedActiveWindow, WindowState | missing |
| GpuLoad, GpuTemperature | partial: NVIDIA (`nvidia-smi`), AMD on Linux |
| CurrentClockSpeed | missing (script sensor) |
| CurrentVolume, Audio | partial: volume, muted, audio playing, output devices; no input devices or per-app data |
| SessionState | partial: locked or not |
| LoggedUser, LoggedUsers, LastSystemStateChange | missing |
| UserNotificationState | partial: full-screen app, Windows only |
| MonitorPowerState, Display, Screenshot | missing |
| WindowsUpdates, Printers, ProcessActive, ServiceState | missing (script sensor) |
| BluetoothDevices, BluetoothLeDevices | missing |
| ActiveDesktop, AccentColor | missing |
| GeoLocation | partial: home or away only, no coordinates |
| Powershell, WmiQuery, PerformanceCounter | partial: script sensor |
| InternalDevice, Dummy | not compared |

Only in hacd: CPU temperature (experimental), VPN active, Wi-Fi name and signal as own sensors, latency to HA, external IP, now playing as a sensor. All sensors can be switched on and off one by one.

### Commands
| HASS.Agent | hacd |
|---|---|
| Lock, Sleep, Hibernate, LogOff, Shutdown, Restart | have |
| Custom, CustomExecutor, Powershell | have, as fixed entries in the local allowlist (no shell text from HA) |
| LaunchUrl | have |
| SetVolume, MediaMute, MediaVolumeUp/Down | have (level instead of up/down) |
| SetApplicationVolume | missing |
| SetAudioOutput | have |
| SetAudioInput | missing |
| MediaPlayPause, MediaNext, MediaPrevious | have, plus stop |
| MonitorSleep | have, Windows only |
| MonitorWake | missing |
| Key, MultipleKeys | missing |
| SendWindowToFront, SwitchDesktop, Radio | missing |
| WebView, TrayWebView | missing as a command |
| PublishAllSensors | have (`command_resend_sensors`) |
| Commands as HA entities | have with the integration |

Only in hacd: play and stop a sound, `command_tts` without an integration, keep awake as a command.

### Notifications
| HASS.Agent | hacd |
|---|---|
| Windows toast, images, action buttons | have, without an integration; also an own toast window and a history |
| Text input | have |
| Speech on the PC (media player) | have: `command_tts`, or the media player of the integration |

### Media player
| HASS.Agent | hacd |
|---|---|
| Media player entity through its integration | have with the integration: play/pause, next, previous, stop, volume, mute, play a file, TTS |

### Quick actions
| HASS.Agent | hacd |
|---|---|
| Quick actions window by hotkey or tray | have: quick panel with cards, entity search |
| Hotkey per action | have (Linux: X11 only) |
| Domains: automation, climate, cover, input boolean, light, media player, scene, script, switch, button, input button, fan | have, plus lock, vacuum, humidifier, alarm, weather, sensor graph, camera, person |
| Run an own PC command from a quick action | missing |

### Other
| HASS.Agent | hacd |
|---|---|
| Web view with a dashboard at the tray icon | have (optional) |
| Satellite service (works while nobody is logged in) | missing; planned for later, see PLAN.md |
| Onboarding | have, plus mDNS search and browser sign-in |
| Autostart, single instance, update check | have |
| 10 UI languages | partial: German and English |
| Windows only | Windows and Linux |
| Config backup (#524 is a wish there) | have |

### Related project: HASS.Agent .NET10

[HASS.Agent .NET10](https://community.home-assistant.io/t/hass-agent-net10-a-windows-companion-with-real-windows-notifications-display-brightness-as-a-light-hotkeys-and-more/1027737) is a separate project. According to its author's forum post (nothing else was checked) it works over MQTT or the HA WebSocket API, so it needs no broker, and adds the display as a light (brightness, sleep, wake), per-app volume, hotkeys as events, toasts with text fields and a media player with browsing. "No MQTT" does not set hacd apart from it; Linux and the quick panel do.

## 2. User wishes and complaints

Numbers refer to hass-agent/HASS.Agent unless noted. Reaction counts are low; "comments" shows interest.

### Wishes that fit us
1. [#267 CPU temperature](https://github.com/hass-agent/HASS.Agent/issues/267): 10 comments, top feature wish. Plain sensor. **hacd:** Have (experimental; on Windows often needs admin rights).
2. [#293 FilteredActiveWindow sensor](https://github.com/hass-agent/HASS.Agent/issues/293): active window title, filtered by process. Presence/automation use. **hacd:** Active window: have on Windows. Filter by process: missing.
3. [#310 Linux support](https://github.com/hass-agent/HASS.Agent/issues/310): our core advantage; mention in README. **hacd:** Have.
4. [#309 Media is playing sensor](https://github.com/hass-agent/HASS.Agent/issues/309): binary_sensor, used for "PC is in use" automations. **hacd:** Have (`now_playing`, `audio_playing`).
5. [#324 Media player support through MQTT](https://github.com/hass-agent/HASS.Agent/issues/324) and [#399 multiple media players](https://github.com/hass-agent/HASS.Agent/issues/399): now playing and control. **hacd:** Have: now playing and control, one player.
6. [#349 Individual drives and networks selection](https://github.com/hass-agent/HASS.Agent/issues/349): per-drive/per-NIC picker. **hacd:** Partial: one drive and one interface.
7. [#464 Detect VPN connected](https://github.com/hass-agent/HASS.Agent/issues/464): binary_sensor from interface names. **hacd:** Have (`vpn_active`).
8. [#216 Choose audio devices other than default](https://github.com/hass-agent/HASS.Agent/issues/216) and #373 peak volume: audio-playing detection. **hacd:** Partial: audio playing on the default output, output can be switched.
9. [#305 Monitor sleep commands](https://github.com/hass-agent/HASS.Agent/issues/305), #182 MonitorWake broken on 24H2: monitor on/off via notify command. **hacd:** Off: have on Windows. Wake: missing.
10. [#271 User confirmation of notification popup on PC](https://github.com/hass-agent/HASS.Agent/issues/271): button/reply result back to HA (we have actions). **hacd:** Have (buttons and text reply).
11. [#59 Don't send sensor state if value is null](https://github.com/hass-agent/HASS.Agent/issues/59): send `unavailable`/skip, avoid fake zeros. **hacd:** Have for a normal quit; after a crash only with the integration.
12. [#53 Disable sensors without deleting them](https://github.com/hass-agent/HASS.Agent/issues/53): we have the switches; keep it. **hacd:** Have.
13. [#323 KeyCommand hold key](https://github.com/hass-agent/HASS.Agent/issues/323) and LAB02 #323 stuck keys: media/key presses as commands. **hacd:** Media keys: have. Other keys: missing.
14. [#357 Own tray icon](https://github.com/hass-agent/HASS.Agent/issues/357) and [#262 no-tray / cannot be closed](https://github.com/hass-agent/HASS.Agent/issues/262): tray options. **hacd:** Partial: tray icon styles, no own icon file.
15. [#190 Send parameter to a command](https://github.com/hass-agent/HASS.Agent/issues/190) and [#38 custom sensor from JSON](https://github.com/hass-agent/HASS.Agent/issues/38): parameterised commands, custom sensors. **hacd:** Have: fixed typed parameters, script sensors with JSON.
16. [#223 winget distribution](https://github.com/hass-agent/HASS.Agent/issues/223), [#524 config backup](https://github.com/hass-agent/HASS.Agent/issues/524), [#153 multi-GPU](https://github.com/hass-agent/HASS.Agent/issues/153), [#390 on-demand screenshot](https://github.com/hass-agent/HASS.Agent/issues/390). **hacd:** Config backup: have. winget, multi-GPU, screenshot: missing.

### Complaints and bugs to avoid
- **Antivirus false positives from the Satellite Service driver** (#235 Defender block, 12 reactions; #355, #329, #332, #43, #260, #163 "vulnerable driver"; LAB02 #441, #434). Biggest pain. Avoid kernel drivers, services and unsigned helper binaries; keep one user-space process.
- **MQTT reconnect and "entities unavailable"** (#35, #145, #171, #396, #478, #194; LAB02 #162, #272, #301, #195 after hibernation). We have no MQTT, but must handle HA restarts, sleep/resume and webhook errors: re-register on 404/410, resend all states on resume, never leave sensors stuck.
- **Reconnect notifications spam** (#145, #131): no user-facing toast for transient connection loss.
- **Crashes/resource use**: LAB02 #156 keeps crashing, #207 / #333 high CPU after disconnect, #245 Device Association Service CPU. Keep polling cheap, back off when offline.
- **Camera/mic sensors wrong on Windows 11** (#498, LAB02 #350, #99): registry-based detection breaks between Windows versions. Test on 11 24H2/25H2.
- **Notifications stop working after Windows or HA updates** (#374, #362, #382, #435, #203). Toast AppUserModelID registration is fragile; keep our identifier stable (see CLAUDE.md).
- **Image notifications** (#209, #178 `/media/local`, LAB02 #344 camera thumbnails): auth for HA image URLs and signed paths must work.
- **Webview/dashboard**: #508 and #465 window stays open, #217 scrollbars, #415 Edge kiosk URL launch broken. Keep the webview closable (Esc, focus-loss) and optional.
- **Hotkeys/typing**: #424 quick action rejects "ö", #62 default Ctrl+Alt+Q blocks "@" on German keyboards. Do not choose AltGr-colliding defaults; test non-US layouts.
- **Entity naming**: #361 and LAB02 #337/#345 (HA deprecations of `object_id`, device-name prefixes). Our `unique_id`s are fixed; set `name` without the device prefix and rely on `has_entity_name`.
- **Platform/install friction**: #215 .NET EOL, #317 x86, #63 multi-user install, #421 Smart App Control blocks the build, #438 crash on resolution change. A static Rust binary helps; our Windows installer is not code-signed, so SmartScreen and Smart App Control remain a risk.

## 3. What is still missing (ranked)

The first shortlist (media, active window, Windows volume, temperatures, lock state, monitor off, VPN, resend) is done except for the leftovers below.

| # | Feature | Fit | Effort |
|---|---|---|---|
| 1 | Monitor wake command and monitor state sensor | Medium (#305, #182) | S-M on Windows, desktop-specific on Linux |
| 2 | More than one drive or network interface | Medium (#349) | S-M |
| 3 | Process running sensor (user picks the program) | Medium, common for "gaming" automations | S |
| 4 | Per-app volume, audio input device | Medium | M |
| 5 | Run an own PC command from a quick panel card | Medium | S-M |
| 6 | GPU values for AMD and Intel on Windows | Medium (#153) | M |
| 7 | Service that works while nobody is logged in | High for some users, large risk | L, see PLAN.md |

Skip list: virtual desktop switching and accent colour (niche, Windows only), arbitrary key presses and shell text from HA (conflicts with the allowlist rule), names of programs that use camera or microphone (privacy).
