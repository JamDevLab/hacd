# Home Assistant integration (optional)

> **Experimental**, work in progress.

The app works without it. Commands already work through `notify.mobile_app_<pc>`, see [Configuration](CONFIGURATION.md). The integration only gives you real entities for them: buttons, sliders for volume and screen brightness, switches and pickers for the audio output and microphone, on the same device as the PC's sensors.

It sends the same `command_*` messages. Nothing changes in the security model: the app runs a command only if you switched it on in **Commands**.

## Install

1. Install through HACS as a custom repository (`https://github.com/JamDevLab/hacd`, type Integration), or copy `custom_components/hacd` into your Home Assistant `config/custom_components/`.
2. Restart Home Assistant.
3. **Settings → Devices & services → Add integration → HA Companion Desktop**, pick your PC. The PC must be connected, with the app running.

## Entities

Only commands you switched on in the app get an entity. The app reports them in the diagnostic sensor `hacd_capabilities` ("hacd commands"); when you change the settings, the entities follow within a sensor round.

| Entity | Command |
|---|---|
| Buttons: lock, sleep, hibernate, shut down, restart, sign out, turn screens off and on, media keys, stop sound | `command_lock`, `command_sleep`, ... |
| Button: turn on (Wake-on-LAN) | none, Home Assistant sends the packet itself |
| Number: volume | `command_volume` |
| Number: screen brightness | `command_brightness` |
| Switch: mute, keep awake | `command_mute` / `command_unmute`, `command_keep_awake` / `command_allow_sleep` |
| Select: audio output, microphone | `command_audio_output`, `command_audio_input` |
| Media player: play/pause, next, previous, stop, volume, mute, play a file | the media, volume and sound commands |

The media player shows title, artist and state from the sensors "Now playing" (off by default, switch it on under Sensors), "Volume level" and "Volume muted". Without them it still sends the keys, but shows no state.

The volume slider follows the PC when the sensor "Volume level" is on (off by default). If you switch the sensor on later, reload the integration once.

Screen brightness, mute, keep awake, the audio output and the microphone are "assumed state", and so is the volume slider without that sensor: Home Assistant shows what it last sent, not what the PC reports. If you change them on the PC, the entity does not follow.

### Turning the PC on (Wake-on-LAN)

The button appears once the app (0.4.1 or newer) has reported the PC's MAC address. Home Assistant keeps the address, so the button also works after a restart while the PC is off. No command has to be enabled for it.

- Switch on Wake-on-LAN in the BIOS/UEFI and for the network adapter in the operating system.
- Home Assistant and the PC must be in the same network. The packet is a broadcast and does not cross routers or VLANs.
- Use a network cable. Most PCs do not wake over Wi-Fi.
- If a Windows PC wakes from sleep but does not start after a shutdown, try switching off "Fast startup" in the power options.

The address belongs to the adapter the PC uses at that moment. While a VPN hides it, the last known address stays. The packet carries no password, and Home Assistant gets no confirmation; **Online** shows whether the PC came up.

### Online, and values of a PC that is gone

The binary sensor **Online** shows whether the app is connected to Home Assistant. When it goes off, the integration also sets the PC's sensors to "unavailable", so no old values stay behind. This works without the app's help, for example after a crash, a power cut or in standby.

- App quit or PC shut down normally: off within about 15 seconds.
- Crash, power cut, standby or network loss: usually after 1 to 2 minutes. Short drops are ignored.

When the app is back, it sends all values again. The buttons and other command entities stay available.

## Files and spoken text

With "Play a sound file from Home Assistant" switched on in the app, the media player plays audio from the media browser and spoken text (TTS). Home Assistant makes the speech file, the PC downloads and plays it. Files from other servers are refused.

```yaml
action: tts.speak
target:
  entity_id: tts.my_engine
data:
  media_player_entity_id: media_player.my_pc
  message: The washing machine is done
```

Not tested with a real TTS engine yet.

## Tests

```bash
python3 -m venv .venv && .venv/bin/pip install -r requirements-test.txt && .venv/bin/pytest
```
