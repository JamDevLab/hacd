# Installation

**English** · [Deutsch](INSTALLATION.de.md)

Installers are on the [releases page](https://github.com/JamDevLab/hacd/releases). To build from source instead, see [DEVELOPMENT.md](DEVELOPMENT.md).

## Requirements

- Home Assistant with the `mobile_app` integration (part of the default setup) and a long-lived access token.
- Windows 10 or 11 (WebView2 is part of Windows 11 and installed by the installer on Windows 10), or Linux with GTK 3, WebKitGTK 4.1 and a running Secret Service (for example gnome-keyring or KWallet) for the token.
- Linux: global hotkeys work on X11 only. Media keys need `playerctl`, volume needs PipeWire (`wpctl`). The sound commands (play a sound from HA) need one of `ffplay`, `mpv`, `paplay`, `pw-play` or `aplay` installed (only ffplay and mpv play mp3 reliably). Speaking to Assist needs `parecord` or `arecord`. A tray icon needs an AppIndicator or StatusNotifier host (GNOME: the AppIndicator extension).

## Download and verify

Download the installer from the [latest release](https://github.com/JamDevLab/hacd/releases/latest) together with `SHA256SUMS.txt`, then check it:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing    # Linux
```

```powershell
Get-FileHash .\hacd-<version>-windows-x64-setup.exe -Algorithm SHA256   # compare with SHA256SUMS.txt
```

With the GitHub CLI you can also verify where the file was built: `gh attestation verify <file> --repo JamDevLab/hacd`.

## Install

- **Windows:** run `hacd-<version>-windows-x64-setup.exe`. The installer is not code-signed yet, so SmartScreen may warn.
- **Linux (Debian, Ubuntu):** `sudo apt install ./hacd-<version>-linux-x64.deb`
- **Linux (other):** make `hacd-<version>-linux-x64.AppImage` executable and run it.

On the first start a setup with four short steps opens. You connect to Home Assistant (URL, then browser sign-in or a token), choose which functions you want to use, and set autostart and the tray icon. You can skip it and connect later on the "Connection" page of the settings window.

## Updates

The app checks GitHub Releases (`releases/latest/download/latest.json`) on start (switch under General) and on the Info page. It never installs without a click, and the update must carry a valid signature.

## Where data lives

- Settings: `%APPDATA%\hacd` (Windows), `~/.config/hacd` (Linux).
- Log file and webview data: `%LOCALAPPDATA%\hacd` (log in `logs\`), `~/.local/share/hacd`.
- Token and webhook id: the OS keyring, service `hacd`.
- Installs from before 0.1 (`de.jamdevlab.hacompanion`) are taken over on first start. The old folder stays in place and can be deleted.

To remove the PC completely, delete the device in Home Assistant (Settings → Devices & services → Mobile App), then uninstall the app and delete the folders above.
