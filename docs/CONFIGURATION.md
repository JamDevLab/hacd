# Configuration

**English** · [Deutsch](CONFIGURATION.de.md)

All settings are in the app's settings window (tray icon → Settings). They are stored in a local `settings.json`; the token and webhook id are in the OS keyring.

## Connection

Enter the Home Assistant URL and a device name, then choose how to sign in: "Browser" or "Token", a long-lived access token (HA → Profile → Security). Once connected, the page shows the address and device name at the top. The app sends the token on every connection for push messages and tiles and when it loads images and sounds from HA. Sensor values and events go through the webhook id, without the token.

- "Search network" fills in the URL for you. It listens for 3 seconds for Home Assistant on your local network (mDNS, `_home-assistant._tcp`) and shows what it finds as buttons. It sends nothing to HA, only multicast queries on the LAN. Firewalls or VLANs may block it; then type the URL. Any device on the network can answer the search, so check that the address is yours before you sign in.
- "Browser" needs no token from you. The app opens Home Assistant's sign-in page and receives the answer on a temporary port on `127.0.0.1` (it waits up to 5 minutes). It then creates a long-lived token named "HA Companion Desktop (device name)" for this PC, which you can revoke under your HA profile → Security.
- "Disconnect" stops sending and forgets the token. The device stays registered in HA, so connecting again does not create a duplicate.

> **Device tracker:** Home Assistant creates a `device_tracker.<pc>` for every Mobile App device. It stays `unknown` until you switch on "Tell Home Assistant if this PC is at home", see [Home or away](#home-or-away).

> **Note:** with an `http://` URL the token is sent unencrypted over the network. That is fine on the PC that runs Home Assistant (`localhost`, `127.0.0.1`). For any other host use `https://`. The app shows a warning for `http://` addresses on other hosts.

### Second address

For a laptop that leaves the house, enter a second address of the same Home Assistant under "Second address" at the bottom of the Connection page (click to open), for example the external one. Every 20 seconds the app checks both: it uses the first address whenever that one answers and the second one otherwise. The page shows the address in use.

- The token goes to the address in use, so enter only your own addresses. Before it switches, the app reads a public file (`manifest.json`) without the token and checks that Home Assistant answers there.
- Use `https://` for both addresses if you can. In a foreign network, a local `http://` address can belong to another device, which could pose as Home Assistant and get the token.
- If the first address uses `http://`, enter the names of your home Wi-Fi below the second address. On any other Wi-Fi the app then skips the first address and sends nothing to it. This does not work with a network cable, on a Wi-Fi with the same name as yours, or if the app cannot read the name. Switch on the sensor "Wi-Fi network name" to see if it can; Windows 11 may require location services for it.
- The Wi-Fi names also guard the browser login and a dashboard with its own `http://` address. On any other Wi-Fi such a dashboard does not open, even through a VPN. A dashboard on the second address still opens.
- If the dashboard is loaded when you change networks, its page can try the first address for up to 20 seconds before the app closes it.
- The dashboard needs its own sign-in once per address.
- "Save backup" writes the address into the file, but "Restore from file" does not take it over: this PC keeps the second address it had. It also keeps its home Wi-Fi names if it has any.

## Sensors and privacy

Every sensor beyond CPU, memory and last boot is off by default. The camera and microphone sensors only report "in use" yes or no, never which program uses them and never any picture or sound.

Where the values come from:

- Camera and microphone: on Linux, the camera counts as in use when a process of your user has `/dev/video*` open, the microphone when an ALSA capture stream is running or the sound server (PipeWire or PulseAudio, asked with `pactl`) reports an input device in use. Bluetooth headsets are only detected with `pactl`. On Windows the microphone counts as in use while any program records from an input device, even if you are muted in that program. The camera counts as in use while Windows reports a program streaming from it. If Windows has no such report (old Windows 10 builds, N editions without the Media Feature Pack), the app reads the privacy usage list in the registry, which is less reliable.
- Session locked: Windows checks the input desktop, Linux asks logind (`loginctl`).
- Full-screen app: Windows only (`SHQueryUserNotificationState`: a full-screen app, Direct3D game or presentation is in front). On Linux the sensor is not reported.
- Idle time: on Linux it works on GNOME only (Mutter via D-Bus).
- Volume and muted: Windows Core Audio, Linux `wpctl` (PipeWire).
- Audio playing: on Windows the peak level of the default output, on Linux an uncorked stream in `pactl list sink-inputs`.
- Wi-Fi name and signal: Linux asks NetworkManager (`nmcli`), Windows `netsh wlan show interfaces`.
- Pending updates, restart required and print jobs: Windows only, asked directly from Windows. Updates are counted at most once an hour from the result of the last Windows search, so the first value takes a moment and the number can be up to an hour old. Print jobs are counted for the printers set up on this PC, without printers shared by a print server.
- Latency: how long a TCP connection to your HA host takes.
- External IP: asked from `api.ipify.org` at most every 10 minutes. That service sees your IP address, as with any request, and nothing else. Leave the sensor off if you do not want that.

Script sensors (Sensors page → "Sensors from your own programs") run a program of yours on a schedule and send its output to Home Assistant. You give a name, the full path of the program, arguments, an interval (10 s to 24 h) and an optional unit. "Test" runs the program once, also before you save, and shows the value or why there is none. On Linux, "Add an example …" fills in a finished entry that you can change before saving: pending updates (needs `apt`), restart required, the status of a service or the uptime in hours.

- The program is started directly, never through a shell, with a 10 second limit. Only entries you typed in this window are ever run; Home Assistant cannot add or change them.
- On Windows, avoid `powershell.exe` as the program. hacd starts it without a window, and Microsoft Defender can take that for malware and stop the app.
- The output is a plain number, text (up to 255 characters), or JSON `{"state": 21.5, "attributes": {"room": "office"}}`. If a run fails, the last value stays.
- Entries are checked once per sensor round, so the interval is at least the sensor interval.
- The HA entity is `script_<id>`. The id is fixed when you add the entry, and removing an entry leaves its entity in HA (delete it there).

The **active window** sensor sends the file name of the program in front, for example `firefox.exe`. The window title has its own sensor, **active window title** (cut at 255 characters). Titles can contain document names, web page titles or chat partners, and Home Assistant stores them in its history. Both sensors are off by default and Windows only. If you only need to know whether a certain window is in front, use a title rule (see below) and leave the title sensor off. Switching a sensor off disables its entity in Home Assistant.

Disk and network: under Sensors, the disk sensor can read another drive or mount point and the network rates can count one interface instead of all non-loopback interfaces summed. The choice applies at the next round. Local IP is always the address the OS uses to reach the outside. The diagnostic sensor "hacd commands" also carries the MAC address of that adapter, which the [integration](INTEGRATION.md) needs for Wake-on-LAN. Under "Advanced" the update interval (normal 10 to 3600 s, fast 2 to 60 s for camera, microphone, now playing and audio) can be changed; shorter intervals mean more data and CPU.

"More drives, adapters, programs and devices" on the same page adds sensors next to these, up to 10 of each kind. A drive gives `disk_usage_<drive>`, an adapter `network_received_<adapter>` and `network_sent_<adapter>`, a program `process_<name>` (on while a program with that file name runs), a Windows service `service_<name>` (on while it runs). Enter the "Service name" from the service's properties in `services.msc`, for example `Spooler`, which can differ from the display name. An unplugged drive or adapter and an unknown service are shown as unavailable.

Three more kinds in the same place:

- "Does this program have a window open?" (Windows only) gives `window_<name>`. It is on while the program shows a window, minimized ones included. A program that only sits in the tray counts as closed. Enter the file name, for example `steam.exe`. Apps from the Microsoft Store all belong to `ApplicationFrameHost.exe`, so they cannot be told apart.
- "Does the active window's title contain this text?" (Windows only) gives `title_<text>`. It is on while the title of the window in front contains your text; upper and lower case do not matter. The title is checked on the PC and is not sent. Your text is: it becomes the name of the sensor in Home Assistant. The check runs once per sensor round (every 30 seconds unless you change it), so a window that is in front only briefly can be missed.
- "Is this Bluetooth device connected?" gives `bluetooth_<name>` for a device that is already paired, for example a headset, on Windows and on Linux (BlueZ). The app does not search for devices and does not connect them. A device that is no longer paired and a PC with Bluetooth switched off are shown as unavailable.

The **monitor on** sensor (off by default) is off when every screen is off; a dimmed screen counts as on. Windows reports the display state itself, Linux reads it from `/sys/class/drm`.

The **VPN active** sensor is on when a network interface looks like a VPN by its name (Linux: `tun*`, `tap*`, `wg*`, `ppp*`, `ipsec*` or containing `vpn`; Windows: VPN, TAP, TUN, WireGuard, OpenVPN or Wintun in the adapter name). It cannot see whether the link is up, so an adapter that stays installed while disconnected counts as active.

Experimental hardware sensors (test on your machine; a sensor stays unavailable if nothing is found): CPU temperature uses the OS thermal sensors (Linux hwmon such as k10temp or coretemp; on Windows this often needs admin rights or shows nothing). GPU temperature and load use sysfs for AMD on Linux and `nvidia-smi` for NVIDIA on Linux and Windows (only started while the sensor is on, and stopped after 5 seconds). For AMD and Intel on Windows the load comes from the Windows performance counters (Windows 10 version 1709 or newer), without a temperature. No drivers or services are installed.

The **now playing** sensor reports `playing`, `paused` or `idle` with the attributes `media_title`, `media_artist`, `media_album`, `app` and `media_duration` (seconds). Windows: the system media session; Linux: any MPRIS player on the session bus. It is checked every few seconds.

When the app quits or the PC shuts down, the app sets its sensors to "unavailable" in Home Assistant. After a crash, a power cut or in standby it cannot do that and the last values stay, unless you use the [integration](INTEGRATION.md), which notices it by itself.

### Home or away

Sensors page: "Tell Home Assistant if this PC is at home" (off by default) fills `device_tracker.<pc>` with `home` or `not_home`. The app sends no coordinates. "Home" means that the address of Home Assistant leads into your local network. This works with a network cable (LAN) and with Wi-Fi.

- Without Wi-Fi names the app relies on the DNS answer of the current network, which a foreign network can forge. Entering your home Wi-Fi is safer.
- If your address is always public (for example Nabu Casa) or you use a VPN, enter the names of your home Wi-Fi. While the PC is on Wi-Fi, only these names count as home. With a cable the address still decides.
- "Away" can only be reported if Home Assistant is reachable from outside. Otherwise the last state stays.
- Home Assistant adds the PC's tracker to the person whose account you signed in with. For a person, the tracker that changed last wins, and this one has no coordinates. If the person in the quick panel shows no distance or no map, or "home" while you are out, remove the PC from the person in Home Assistant (Settings > People) and leave only the phone.

## Notifications

HA sends notifications with `notify.mobile_app_<device>`. They show as system notifications or in the app's own toast window (setting "Show notifications as"). Action buttons report back to HA as the event `mobile_app_notification_action`.

An action with the id `REPLY` or with `behavior: textInput` shows a text field. The text arrives in the same event as `reply_text`. These notifications always use the app's own toast window.

```yaml
action: notify.mobile_app_my_pc
data:
  message: Dinner is ready
  data:
    actions:
      - action: REPLY
        title: Answer
```

Sound: under Notifications you pick the system sound (by name), silent, or your own file (wav, mp3, ogg, flac), with a test button. The setting "Notify me about connection problems" (General) shows a system notification when the sensors or the push channel stop working.

Images: a notification image is loaded by the app, never by the window. Only PNG, JPEG, GIF, WebP and BMP up to 5 MiB are shown. By default only images that Home Assistant itself serves (for example `/api/camera_proxy/...`) are loaded. "Load images from other servers" allows other hosts; then that host sees your IP address. The access token is never sent to other hosts.

## PC commands

HA can control the PC through `notify.mobile_app_<device>` with a `command_*` message. Every command is off until you enable it in the settings ("PC commands").

> **Trust:** enabling a command trusts every Home Assistant user who can call `notify.mobile_app_<device>` for this PC. Enable only what you need, and keep custom programs short and fixed. HA never sends program text, only the id.

Shutdown, restart and log off show a 30 second countdown with a Cancel button. Same command at most once per 5 seconds. After each command HA gets the event `hacompanion_command_result` (`command`, `success`, `error`, `device_id`).

| Message | Data | Linux | Windows |
|---|---|---|---|
| `command_lock` | | `loginctl lock-session` | `rundll32 user32.dll,LockWorkStation` |
| `command_sleep` | | `systemctl suspend` | `rundll32 powrprof.dll,SetSuspendState` |
| `command_shutdown` / `command_restart` | | `systemctl poweroff` / `reboot` | `shutdown.exe /s` or `/r /t 0` |
| `command_volume` | `level` 0-100 | `wpctl set-volume` (PipeWire) | Core Audio (default output device) |
| `command_brightness` | `level` 0-100 | built-in laptop screen only, through logind | laptop screen through the display driver, external monitors through DDC/CI (must be on in the monitor's own menu); sets every screen that can be dimmed |
| `command_mute` | | `wpctl set-mute` | Core Audio (default output device) |
| `command_unmute` | | `wpctl set-mute ... 0` | Core Audio (default output device) |
| `command_hibernate` | | `systemctl hibernate` | `shutdown.exe /h` |
| `command_logoff` | | `loginctl terminate-session $XDG_SESSION_ID` | `shutdown.exe /l` |
| `command_monitor_off` | | not supported (no reliable way on Wayland) | `WM_SYSCOMMAND` / `SC_MONITORPOWER` posted to all windows |
| `command_monitor_on` | | not supported | a tiny mouse movement wakes the screens, which also resets the idle time; same switch as `command_monitor_off` |
| `command_media_play_pause` / `_next` / `_previous` / `_stop` | | `playerctl` (must be installed) | media keys via `SendInput` |
| `command_resend_sensors` | | sends all sensor values again on the next round (e.g. after an HA restart) | same |
| `command_play_sound` / `command_stop_sound` | `url` (path or URL on your HA server: wav, mp3, ogg or flac) | `ffplay`, `mpv`, `paplay`, `pw-play` or `aplay` (one must be installed) | decoded by the app, default audio output |
| `command_tts` | `text`, optional `engine` (e.g. `tts.piper`) and `language` (e.g. `en`) | speech made by HA, played like a sound file | same |
| `command_audio_output` | `name` (the device name or a part of it, case ignored; an exact name wins) | `pactl set-default-sink` (PipeWire/PulseAudio) | Core Audio list, default set through the undocumented `IPolicyConfig` for all three roles |
| `command_audio_input` | `name` (microphone, matched like the audio output) | `pactl set-default-source` | like the audio output |
| `command_app_volume` | `name` (program, e.g. `spotify.exe`), `level` 0-100 | `pactl set-sink-input-volume` | volume mixer; on both systems a program is found only after it has opened an audio stream |
| `command_keep_awake` / `command_allow_sleep` | | `systemd-inhibit` (idle and sleep) | `SetThreadExecutionState` (system and display stay on) |
| `command_open_url` | `url` (http/https) | `xdg-open` | `rundll32 url.dll,FileProtocolHandler` |
| `command_run` | `id` of a custom entry | your program | your program |

Custom programs (id, program, arguments) are defined only in the app. HA sends just the id; it can never change the program or its arguments, and nothing runs through a shell. In the arguments field, put an argument that contains spaces in double quotes (`--title "my title"`); use `\"` and `\\` for a quote or backslash inside quotes.

### Why commands go through `notify`

This is the same mechanism the official HA Android app uses for its `command_*` messages. The message travels over the WebSocket push channel the app already holds open, so the PC needs no open port. It is addressed to exactly one device, confirmed by the app, and deduplicated. `mobile_app` cannot register buttons or switches for a device, so there is no entity to press. A script (below) gives you one.

The PC must be online and connected ("Notifications: connected" in the settings). Commands sent while it is offline are not queued and do not run later.

### Examples

Send a command (Developer tools → Actions, or in an automation):

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_volume
  data:
    level: 30
```

Wrap commands in scripts to get buttons for dashboards, voice assistants and automations (Settings → Automations & scenes → Scripts → Edit in YAML):

```yaml
pc_lock:
  alias: Lock PC
  icon: mdi:monitor-lock
  sequence:
    - action: notify.mobile_app_my_pc
      data:
        message: command_lock

pc_open_dashboard:
  alias: Open HA on the PC
  icon: mdi:open-in-new
  sequence:
    - action: notify.mobile_app_my_pc
      data:
        message: command_open_url
        data:
          url: "https://ha.example.org/lovelace/0"

pc_backup:
  alias: Start backup on the PC
  icon: mdi:backup-restore
  sequence:
    - action: notify.mobile_app_my_pc
      data:
        message: command_run
        data:
          id: backup   # must match the id of a custom command in the app
```

Get told when a command fails (disabled, unknown id, rate limited, cancelled, program not found):

```yaml
triggers:
  - trigger: event
    event_type: hacompanion_command_result
    event_data:
      success: false
actions:
  - action: persistent_notification.create
    data:
      message: "PC command {{ trigger.event.data.command }} failed: {{ trigger.event.data.error }}"
```

Replace `my_pc` with your device name as HA shows it in `notify.mobile_app_...` (lower case, spaces become `_`).

### Play a sound on the PC

Enable "Play sound & read text aloud (TTS)" under PC commands. The file must be wav, mp3, ogg or flac (at most 30 MB) on your HA server, for example `config/www/chime.wav`, served as `/local/chime.wav`. The app downloads it with its token (only from your HA server, never from other hosts) and plays it. On Windows the app decodes the formats itself; on Linux it starts the first installed player of ffplay, mpv, paplay, pw-play, aplay (only ffplay and mpv play mp3 reliably). A new sound replaces the running one.

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_play_sound
  data:
    url: /local/chime.wav
```

`command_stop_sound` stops it.

### Read a text aloud

`command_tts` uses the same switch and needs no integration. Home Assistant turns the text (at most 512 characters) into speech, and the PC plays the file.

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_tts
  data:
    text: The washing machine is done
```

Home Assistant needs a text-to-speech engine, for example Piper (local) or Google Translate (sends the text to Google). Without `engine` the app takes Home Assistant Cloud if you have it, otherwise the first `tts` entity. With the optional [integration](INTEGRATION.md#files-and-spoken-text), `tts.speak` works too.

### Media player in HA

HA's `universal` media player can turn the sensors and commands into one `media_player` entity. In the app, Sensors, next to "Now playing", the button "Media player YAML" shows this with your device name filled in. Switch on the sensors "Now playing" and "Volume muted" and enable the media and volume commands first. Put it in `configuration.yaml` and restart HA (YAML platforms are not reloaded live).

```yaml
media_player:
  - platform: universal
    name: "My PC Media"
    state_template: "{{ states('sensor.my_pc_now_playing') }}"
    attributes:
      media_title: sensor.my_pc_now_playing|media_title
      media_artist: sensor.my_pc_now_playing|media_artist
      is_volume_muted: binary_sensor.my_pc_volume_muted
    commands:
      media_play_pause:
        action: notify.mobile_app_my_pc
        data:
          message: command_media_play_pause
      # media_play, media_pause: same as media_play_pause
      # media_next_track / media_previous_track / media_stop: command_media_next / _previous / _stop
      volume_set:
        action: notify.mobile_app_my_pc
        data:
          message: command_volume
          data:
            level: "{{ (volume_level * 100) | round(0) | int }}"
      volume_mute:
        action: notify.mobile_app_my_pc
        data:
          message: "{{ 'command_mute' if is_volume_muted else 'command_unmute' }}"
```

The volume slider works but shows no current value: `universal` copies `volume_level` from another entity unchanged and expects 0-1, while the sensor is 0-100.

## Quick panel

The quick panel is a small popup at the tray icon with a grid of cards and the last 3 notifications. It closes on Escape or when it loses focus.

- A left click on the tray icon opens it. The Tray page chooses whether a left click opens the quick panel or the dashboard (if enabled), and the tray icon style. A second click while one is open closes it and opens the other.
- The app keeps it loaded in the background so that it opens at once. "Keep the quick panel loaded in the background" on the Quick panel page turns that off and saves memory.
- "Use the quick panel" on the same page switches it off completely. A tray click then opens the settings.

On Linux some tray implementations (AppIndicator) open the menu on left click and never report the click. Use the tray menu entry "Quick panel" there; it opens in the bottom right corner of the primary monitor.

Edit the cards on the Quick panel page ("Edit", or click a card in the preview). The page shows a preview of the real card grid with 2 to 6 columns and up to 24 cards.

- Add a card with the entity search. The type defaults from the entity's domain and can be changed.
- Sizes go from 1x1 to 3x3; which ones fit depends on the type and the columns.
- Drag a card by its grip, or use up/down or the arrow keys, to change the order. While you drag near the top or bottom edge the page scrolls.
- Del or the bin button removes the selected card, Ctrl+Z undoes the last change, and a button duplicates the card.
- Changes apply when you save. Cancel asks first if there are unsaved ones.

The switchable entities of the cards come first in the search overlay. Settings files from before cards are migrated on first start: each favorite becomes a 1x1 entity card.

| Card type | Shows and does |
|---|---|
| Entity | Icon, name, state. A click switches if the domain supports it, otherwise display only. |
| Button | Scene, script, button or input button: click runs it. |
| Switch | Switch, input boolean, fan or automation: click toggles. |
| Person | Name and zone. A click shows the distance to home. "Show the distance to home in the corner" puts it on the card itself. A person at home without coordinates is shown at your home zone. With "Show a map on person cards" (Quick panel page, off by default) a click opens a popup over the quick panel with an OpenStreetMap map, zone and distance (drag to move, mouse wheel or buttons to zoom, a button jumps back to the person; Esc or a click outside closes it). The tiles come from openstreetmap.org, which sees your IP address and the map area; they are cached on disk for 7 days. |
| Light | Toggle and a brightness slider (`light.turn_on` with `brightness_pct`) for dimmable lights. |
| Cover | Open, stop, close, a position slider and quick positions (default 20/50/100 %, editable per card) if the cover reports its position. "Details in a popup" opens the same controls bigger from the ⋯ menu (a click still toggles). |
| Climate | Current and target temperature, minus/plus in 0.5 steps, HVAC mode. With "Details in a popup" (for air conditioners) a click still switches on/off and the ⋯ menu opens a popup with a big target stepper, all modes, fan, swing and preset instead. Thermostats in heat/cool mode with a range show two targets (min and max). |
| Lock | A click locks; unlocking asks first. |
| Vacuum | Click starts or pauses; the layer has start, pause, stop, back to base and locate. |
| Humidifier | Click switches; the layer sets the target humidity in 5 % steps. |
| Alarm panel | The layer arms home, away, night or disarms. Panels that need a code are refused by HA. |
| Weather | Display only: condition, temperature, humidity, wind. |
| Assist | Opens the [Assist](#assist) window. Has no entity. Add it with "Add Assist". |
| Spacer | Empty cell without an entity, to leave gaps in the grid. Add it with "Add spacer". |
| PC command | Starts one of your own programs from the "PC commands" page on this PC, without Home Assistant. Has no entity. Add it with "Add PC command". |
| Media player | Click toggles play/pause; the popup shows cover art, seek, previous/next and volume. |
| Sensor | Current value with unit and a graph of the last 1 to 168 hours (default 24), loaded from HA's history every 5 minutes. A click opens the graph with a scale and times; the mouse shows value and time of a point. Numeric states only. |
| Camera | Still image from HA, reloaded every 5 to 300 seconds, only while the quick panel is open. A click opens a bigger view that reloads every second. "Rotate picture" turns it by 90, 180 or 270 degrees. "Visible part of the picture" moves the part you see on the card if the picture does not fit, for example an upright one. No video stream. |
| 3D printer | For Klipper printers with the [Moonraker integration](https://github.com/marcolivierarsenault/moonraker-home-assistant). Shows progress, time left, temperatures and, on two rows, the webcam (without one, the preview of the file). A click opens a bigger picture, file, layer, nozzle and bed with their targets, and buttons to pause, resume and cancel. Cancelling asks first. Add it with "Add 3D printer"; the app finds the printer's entities itself. With several printers it takes the first one; choose another under "Entity" > "Change" (any entity of that printer that is offered there). |
| Custom | Label, icon and one service call `domain.service` on one entity with a small JSON data object (for example `light.turn_on` with `{"brightness_pct": 30}`). |

In the editor every card can get its own name, one of 30 icons and a colour for its "on" state. "Entity" > "Change" swaps the entity and keeps the look; if the card type does not fit the new entity, its default type is used. X, Esc or a second click on the card closes its fields.

Light, cover and climate cards can be 1x1: a click on the tile switches, a corner button opens a layer with brightness and colour (hue and saturation sliders), cover controls or the climate target and modes. After a click a card shows a spinner and the new state at once; if HA does not confirm within 6 seconds the click is taken back and an error is shown.

Safety: the panel only sends a card id and one value; the service, entity and data come from the saved card. A PC command card starts only the program saved under its id on this PC. Every service call (also custom cards and hotkeys) must be on a fixed list: light, switch, fan, input_boolean, automation toggles, cover, lock, vacuum, humidifier, alarm_control_panel, climate (temperature, mode, fan, swing, preset), scene, script, button, input_button, media_player basics and `homeassistant.toggle/turn_on/turn_off`. Data cannot name another target (`entity_id`, `device_id`, `area_id`). Camera images come from the same HA server only (type and size checked like notification images).

"Light quick panel" on the same page shows the cards as a small native window (separate program `hacd-light-panel`, no web view). The tiles have the same sizes, colours and gaps as in the web panel, light or dark like the system. A click switches; cards that are wide enough get sliders and buttons. Icons (the card icon, else the entity icon, else the type default) are drawn from a bundled icon font. If the dashboard is enabled, a button in the header opens it.

The "…" in the corner of a light, thermostat, cover or media player tile opens its details in the same window: brightness and colour, target temperature with mode, fan, swing and preset, position with the quick positions, or place in the title, volume and mute. Escape or the arrow goes back to the tiles.

Sensor tiles show the history graph, camera tiles the still image and media player tiles the cover art. A click on a camera opens it on up to a quarter of the screen and reloads it every second. Another click shows it on the full screen; a click or Esc goes back. A click on a person opens the map if "Show a map on person cards" is on: drag to move, mouse wheel or + and − to zoom. Covers from the internet come from the copy in Home Assistant. Pictures must be JPEG, PNG or WebP; with other formats the tile keeps its icon.

A thermostat in one cell shows the current and the target temperature ("20.5° › 21°"). It is orange while heating and blue while cooling, unless the card has its own colour.

The last 3 notifications are under the tiles; hover one for the full text (up to 300 characters). They are gone after a restart of the app.

The light panel always opens at the tray icon and is as high as your cards need, up to 640 pixels. With "Resizable (remembers the size)" on the same page you drag an edge or a corner, and it keeps that size until "Reset size".

"Keep the quick panel loaded in the background" is a separate setting for the light panel and off by default. When it is on, the panel only hides after the first time and then opens at once, but its memory stays in use. On Linux with Wayland it always starts again.

New installs use the light panel. After an update from 0.4.1 or older the web panel stays until you switch over. The light panel needs OpenGL 2. If it cannot open its window, for example in a virtual machine without a graphics driver, the app opens the web panel instead and tries the light one again after a restart.

It is part of the installers. When running from source, build it with `npm run build:light-panel` and put it next to the app.

## Search overlay

Press `Ctrl+Shift+H` (changeable or off on the Hotkeys page) to search all supported entities by name or id. Arrow keys select, Enter switches, Escape closes. With an empty search the switchable entities of the quick panel come first. On Linux global hotkeys work on X11 only.

Search page: the entity filter hides single entities ("Hide these entities") or lists only some ("Show only these entities"). Entries are entity ids (`light.desk`) or patterns with `*` (`light.kitchen_*`, `switch.*`); edit them in place, delete or add them, or click an example. The quick panel entities always show; hotkeys are not affected. Mode "Off" keeps the list but ignores it.

## Hotkeys

In the "Hotkeys" page a global key or combination (for example `Pause` or `Ctrl+Alt+L`) is bound to a Home Assistant entity. Pressing it calls one fixed service over the existing WebSocket connection: `toggle` for light, switch, fan, input_boolean, automation and cover, `media_play_pause` for media_player, `turn_on` for scene and script, `press` for button and input_button. The entity comes only from your settings. For light, switch, fan and input_boolean the app sends `turn_on` or `turn_off` instead of `toggle` when the state is known, so quick presses in a row work. Single keys and `F13`-`F24` work without a modifier. While you record a key, all hotkeys are off, so you can also press one that is already in use, for example to swap two. If a call fails, a short notification shows the error.

"Hotkey for an event" does not need an entity. The key sends the event `hacd_hotkey` to Home Assistant with the name you typed, the keys and the device id of the PC. An automation decides what happens. "Example" next to the name shows it ready to copy:

```yaml
triggers:
  - trigger: event
    event_type: hacd_hotkey
    event_data:
      name: movie night
actions:
  - action: scene.turn_on
    target:
      entity_id: scene.movie_night
```

On Linux, global hotkeys work on X11 only, not on Wayland. Symbols, umlauts and the keys Y and Z only work there with a US keyboard layout.

## Assist

A small window where you type or speak a sentence, for example "Turn off the kitchen light", and Home Assistant runs it and answers. Open it with "Ask Assist" in the tray menu, by typing "assist" in the entity search, with an Assist card in the quick panel or with a hotkey (Hotkeys page, off by default). Enter sends, Escape closes; follow-up questions belong to the same conversation while the window is open.

The built-in agent of Home Assistant answers typed sentences. It works locally and reaches only the entities you exposed to Assist. Another agent that you chose for a voice assistant is not used here: the interface for companion apps does not allow choosing one. The language is German on a German system, otherwise English.

To speak, click the microphone in the window or set a hotkey for it (Hotkeys page, off by default):

- Hold the hotkey while you talk and let go at the end, or press it once and just stop talking. Home Assistant notices the pause. A second press also ends the sentence. `Ctrl+Pause` only works by pressing it once.
- Your preferred voice assistant in Home Assistant answers (Settings → Voice assistants), in the language set there. It needs a speech-to-text engine.
- The microphone is only open while the window shows "Listening …", for at most 30 seconds. The app sends the recording to your Home Assistant and stores nothing. What happens to it there depends on the engine: a cloud engine gets the recording. Closing the window discards the question.
- The sensor "Microphone in use" also turns on while you talk to Assist.

The speaker button next to the microphone has answers read aloud on this PC, to typed and spoken questions alike (off by default). Home Assistant makes the speech: for spoken questions with the voice of your voice assistant, for typed ones with the same engine as [Read a text aloud](#read-a-text-aloud). If that fails, the window shows the error. Clicking the button again also stops the speech.

The app records the default microphone. On Linux this needs `parecord` (package `pulseaudio-utils`) or `arecord` (`alsa-utils`).

## Dashboard

Optional (Settings, "Dashboard" page, off by default): a window at the tray icon that shows your Home Assistant dashboard. It is its own small window: tray menu "Dashboard" or the dashboard button in the quick panel opens it, the same again or losing focus (optional) hides it. Hiding keeps the page loaded, so reopening is instant.

- Login: the normal Home Assistant login page. Tick "Keep me logged in"; the session stays in the app's webview profile.
- URL: empty opens the HA start page. For your own slim dashboard use a path on the HA URL, for example `/lovelace/pc`. A full address also works, such as your local `http://homeassistant.local:8123` when HA is set to its external URL; the settings page then shows a warning, so only use pages you trust. Add `?kiosk` with [kiosk-mode](https://github.com/NemesisRE/kiosk-mode) to hide the HA header and sidebar.
- Safety: the window has no access to this app (no IPC) and can only navigate on the HA host and port. Other links open in your browser.
- Resources: while hidden the page is paused (Windows: WebView2 suspended with low memory target; Linux: only hidden). After 30 minutes hidden it is closed completely and loads again on the next open, unless "Keep the dashboard loaded in the background" is on (faster opening, more memory). The window size is remembered.
- Window style: see "Moving and resizing popups" below. By default there is no title bar and the window cannot be resized.

## Values in the tray

Tray page, "Values in the tray": up to three sensors from Home Assistant appear as numbers next to the clock, for example the solar power or a temperature. Each gets its own icon with a background color you choose. `sensor`, `number` and `input_number` entities work.

An icon has room for about three characters. The app therefore shortens the number: 21.53 becomes 22, and 4235 becomes 4.2 (thousands). A dash means that there is no number, for example because the sensor is unavailable. Point at the icon to see the name, the exact value and the unit. A click opens the quick panel.

Windows 11 hides new icons behind the arrow in the taskbar at first. Drag them out once. On Linux many desktops show no tooltip, and a click opens the tray menu.

## Tray menu

Tray page, "Tray menu": untick an entry to hide it in the right-click menu, move it with the arrows. "Settings" cannot be hidden, so you always get back into the app. "Restore default" brings back all entries in the original order. The change applies at once.

## Moving and resizing popups

Settings, "Quick panel" and "Dashboard" pages, section "Window": the quick panel and the dashboard open at the tray icon. On some desktops (for example Ubuntu with the panel at the top) that spot is wrong, so each window has two options, both off by default:

- Movable: the quick panel is dragged by its header, the dashboard gets a normal title bar. The last position is remembered and used instead of the tray position. If it is no longer on a connected monitor, the tray position is used again.
- Resizable: the window can be resized at its edges and the last size is remembered (the dashboard size fields above follow it).

"Reset position and size" forgets both and closes the window; it reopens at the default. Popups still close (quick panel) or hide (dashboard, if "hide on focus loss" is on) when they lose focus; dragging by the title bar or header keeps the focus.

## Language

General page, "Language": system language (default), German or English. The windows switch at once; the tray menu follows after a restart of the app.

## Backup

Info page: "Save backup" writes all settings, cards, hotkeys and own commands to a file in your downloads folder. "Restore from file" checks the file, lists the programs, PC commands and server addresses it would add, asks, and restarts the app. If the file brings another Home Assistant address, the app forgets the saved token and you sign in again. A file whose notification sound is on a network share is refused.

Not in the file: the Home Assistant token, the webhook id and the device id. The connection of the PC stays as it is on restore. On a new PC, connect first, then restore. Autostart is not included either; it is an entry of the operating system.

## Reset all settings

Info page, "Reset all settings" (with a confirmation): sets every setting back to its default, restarts the app and shows the setup steps again. The Home Assistant addresses, your home Wi-Fi names, the device name and the registration (token, webhook id, device id) are kept, so the device is not registered twice. The autostart entry of the OS is not touched.
