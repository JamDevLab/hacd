# HASS.Agent gap analysis

Sources: README and docs (hassagent.readthedocs.io) of hass-agent/HASS.Agent (fork, ~1.4k stars, .NET 8, Windows only, MQTT-based), plus 275 issues of the fork and the top issues of LAB02-Research/HASS.Agent (archived, "unmaintained"). Fetched 2026-12 via `gh`. The sensor/command lists are from the docs and prior knowledge of the source tree, not verified line by line.

Key architectural fact: HASS.Agent publishes via **MQTT discovery**, so it can expose buttons, switches, lights, media_player (via its custom HA integration). We use `mobile_app`, which only allows sensor/binary_sensor and notify-driven commands. Features marked "MQTT-only" cannot be copied 1:1.

## 1. Feature comparison

Legend: have / partial / missing.

### Sensors
| HASS.Agent | Us |
|---|---|
| CpuLoad, MemoryUsage, Storage (per drive), LastBoot, LastActive, Battery, Network card (IP, throughput), WebcamActive, MicrophoneActive (+process) | have (disk is one aggregate, see #349) |
| ActiveWindow / FilteredActiveWindow / NamedWindow | missing |
| GpuLoad, GpuTemperature, CpuTemperature, CurrentClockSpeed | missing |
| CurrentVolume, AudioPeakVolume, default audio device, audio devices | missing |
| SessionState, LoggedUser, LastSystemStateChange (lock/unlock/suspend) | missing (lock state is a cheap binary_sensor) |
| MonitorPowerState, DisplayCount, Resolution, Screenshot sensor | missing |
| WindowsUpdates, PrintersCount, ProcessActive, ServiceState, ScheduledTask | missing |
| Active virtual desktop, Windows accent colour, UserNotificationState (DND/fullscreen) | missing |
| Custom: PowershellSensor, WmiQuerySensor, PerformanceCounter, Dataset | missing (custom sensors from a command/script) |
| MediaPlayer "now playing" / media is playing | missing |
| Individual enable/disable per sensor | have (switchable) |

### Commands
| HASS.Agent | Us |
|---|---|
| Lock, Sleep, Hibernate, Logoff, Shutdown, Restart | have (lock/sleep/shutdown/restart); hibernate, logoff missing |
| CustomCommand (run program), Powershell command, CustomExecutor | have, via allowlist ids (by design no free shell) |
| LaunchUrl | have |
| SetVolume, Mute, SetApplicationVolume | partial (Linux only; Windows missing; per-app missing) |
| Media keys (play/pause/next/prev/vol up/down), Key, MultipleKeys | missing |
| MonitorSleep / MonitorWake | missing |
| SwitchDesktop, Radio (wifi/bluetooth) toggles, WebView command | missing / n.a. |
| PublishAllSensors (resend states) | missing, easy to add |
| Commands as HA entities (button/switch, with state) | MQTT-only, not possible |
| Command actions with parameter (#190) | partial, notify `data` could carry a param |

### Notifications
| HASS.Agent | Us |
|---|---|
| Windows toast, images, action buttons | have (also own toast window, history) |
| Actionable notifications via custom integration | have via `mobile_app_notification_action` |
| TTS on the PC (media player `tts.speak`) | missing |
| Input/reply box in a notification | missing (check HA mobile_app `reply` action support) |
| Notification on connection loss | n.a., avoid (see bugs) |

### Media
| HASS.Agent | Us |
|---|---|
| media_player entity (play, pause, volume, TTS, play URL, now playing) | missing; entity is integration/MQTT-only |
| Now-playing as sensor (title/artist/state) | missing, possible as sensor attributes |

### Quick actions
| HASS.Agent | Us |
|---|---|
| Quick Actions window by hotkey (toggle lights, switches, scenes, scripts, fan, ...) | have (hotkeys, search overlay, favorites) |
| Per-action hotkey | have |
| Open on tray left click (#87, #356) | have (tray quick panel) |

### Other
| HASS.Agent | Us |
|---|---|
| WebView popup with HA dashboard (tray) | have (optional) |
| Satellite Service (sensors/commands while nobody is logged in) | missing; Windows service, source of AV false positives |
| Onboarding wizard, auto-discovery of HA | partial (check) |
| Autostart, single instance, update check | have autostart/single instance |
| Linux support | we have it (#310 is an open wish there) |
| Own tray icon (#357), localisation (several languages) | missing |
| Config backup/restore (#524) | missing |

## 2. User wishes and complaints

Numbers refer to hass-agent/HASS.Agent unless noted. Reaction counts are low; "comments" shows interest.

### Wishes that fit us
1. [#267 CPU temperature](https://github.com/hass-agent/HASS.Agent/issues/267): 10 comments, top feature wish. Plain sensor.
2. [#293 FilteredActiveWindow sensor](https://github.com/hass-agent/HASS.Agent/issues/293): active window title, filtered by process. Presence/automation use.
3. [#310 Linux support](https://github.com/hass-agent/HASS.Agent/issues/310): our core advantage; mention in README.
4. [#309 Media is playing sensor](https://github.com/hass-agent/HASS.Agent/issues/309): binary_sensor, used for "PC is in use" automations.
5. [#324 Media player support through MQTT](https://github.com/hass-agent/HASS.Agent/issues/324) and [#399 multiple media players](https://github.com/hass-agent/HASS.Agent/issues/399): now playing and control.
6. [#349 Individual drives and networks selection](https://github.com/hass-agent/HASS.Agent/issues/349): per-drive/per-NIC picker.
7. [#464 Detect VPN connected](https://github.com/hass-agent/HASS.Agent/issues/464): binary_sensor from interface names.
8. [#216 Choose audio devices other than default](https://github.com/hass-agent/HASS.Agent/issues/216) and #373 peak volume: audio-playing detection.
9. [#305 Monitor sleep commands](https://github.com/hass-agent/HASS.Agent/issues/305), #182 MonitorWake broken on 24H2: monitor on/off via notify command.
10. [#271 User confirmation of notification popup on PC](https://github.com/hass-agent/HASS.Agent/issues/271): button/reply result back to HA (we have actions).
11. [#59 Don't send sensor state if value is null](https://github.com/hass-agent/HASS.Agent/issues/59): send `unavailable`/skip, avoid fake zeros.
12. [#53 Disable sensors without deleting them](https://github.com/hass-agent/HASS.Agent/issues/53): we have the switches; keep it.
13. [#323 KeyCommand hold key](https://github.com/hass-agent/HASS.Agent/issues/323) and LAB02 #323 stuck keys: media/key presses as commands.
14. [#357 Own tray icon](https://github.com/hass-agent/HASS.Agent/issues/357) and [#262 no-tray / cannot be closed](https://github.com/hass-agent/HASS.Agent/issues/262): tray options.
15. [#190 Send parameter to a command](https://github.com/hass-agent/HASS.Agent/issues/190) and [#38 custom sensor from JSON](https://github.com/hass-agent/HASS.Agent/issues/38): parameterised commands, custom sensors.
16. [#223 winget distribution](https://github.com/hass-agent/HASS.Agent/issues/223), [#524 config backup](https://github.com/hass-agent/HASS.Agent/issues/524), [#153 multi-GPU](https://github.com/hass-agent/HASS.Agent/issues/153), [#390 on-demand screenshot](https://github.com/hass-agent/HASS.Agent/issues/390).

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
- **Platform/install friction**: #215 .NET EOL, #317 x86, #63 multi-user install, #421 Smart App Control blocks the build, #438 crash on resolution change. Static Rust binary and signed installer help.

## 3. Ranked shortlist (most valuable missing features)

| # | Feature | Fit | Effort | MQTT-only? |
|---|---|---|---|---|
| 1 | Media/now-playing sensor + "media is playing" binary_sensor (Windows SMTC, Linux MPRIS), plus media key commands (play/pause/next/prev) via notify | High: top wish, presence automations | M | No. Sensor with attributes (title, artist, app). A full `media_player` entity is MQTT/integration-only, skip it |
| 2 | Active window sensor (title/process, optional filter) | High (#293) | M (Win32 foreground window; Linux X11 only, Wayland has no portable API) | No |
| 3 | Windows volume + mute commands (Linux already done), then volume level sensor | High: parity with our Linux path | S-M | No (command via notify, level as sensor) |
| 4 | CPU/GPU temperature and GPU load | High (#267, #153) | M (Linux sysfs easy; Windows needs WMI/LHM or vendor APIs, often unreliable without admin) | No |
| 5 | Lock/session state binary_sensor + Linux idle time | Medium-high: reliable "user present" signal | S (Windows) / M (Linux idle: logind or X11 XScreenSaver, Wayland limited) | No |
| 6 | Monitor power (sleep/wake) command and monitor-state sensor | Medium (#305, #182) | S-M (Win32 SendMessage; Linux DPMS/`xset`/compositor-specific) | No |
| 7 | Per-drive and per-NIC selection, VPN-connected binary_sensor | Medium (#349, #464) | S-M | No |
| 8 | "Resend all sensors" command + hibernate/logoff commands, parameterised allowlisted commands (#190) | Medium; also addresses the "entities unavailable" complaints | S | No (commands via notify). Button/switch entities that HASS.Agent offers are impossible for us |

Skip list (poor fit): Satellite Service (AV false positives, needs a Windows service), arbitrary PowerShell/WMI custom sensors (conflicts with the allowlist/no-shell rule; allowlisted script sensor is the safe variant, effort M), HASS.Agent-integration media_player/TTS (MQTT/custom integration only), virtual desktop switching (niche, Windows-only).
