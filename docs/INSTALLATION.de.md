# Installation

[English](INSTALLATION.md) · **Deutsch**

Die Installer liegen auf der [Release-Seite](https://github.com/JamDevLab/hacd/releases). Zum Selbstbauen siehe [DEVELOPMENT.de.md](DEVELOPMENT.de.md).

## Voraussetzungen

- Home Assistant mit der Integration `mobile_app` (gehört zur Standardinstallation) und einem Langzeit-Zugriffstoken.
- Windows 10 oder 11 (WebView2 ist Teil von Windows 11 und wird unter Windows 10 vom Installer nachgeladen) oder Linux mit GTK 3, WebKitGTK 4.1 und einem laufenden Secret Service (zum Beispiel gnome-keyring oder KWallet) für das Token.
- Linux: Globale Hotkeys funktionieren nur mit X11. Medientasten brauchen `playerctl`, die Lautstärke PipeWire (`wpctl`). Die Sound-Befehle (Ton von HA abspielen) brauchen eines der Programme `ffplay`, `mpv`, `paplay`, `pw-play` oder `aplay` (mp3 spielen zuverlässig nur ffplay und mpv). Zum Sprechen mit Assist braucht es `parecord` oder `arecord`. Für das Tray-Symbol braucht es einen AppIndicator- oder StatusNotifier-Host (GNOME: die AppIndicator-Erweiterung).

## Herunterladen und prüfen

Lade den Installer vom [neuesten Release](https://github.com/JamDevLab/hacd/releases/latest) zusammen mit `SHA256SUMS.txt` herunter und prüfe ihn:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing    # Linux
```

```powershell
Get-FileHash .\hacd-<version>-windows-x64-setup.exe -Algorithm SHA256   # mit SHA256SUMS.txt vergleichen
```

Mit der GitHub-CLI prüfst du außerdem, wo die Datei gebaut wurde: `gh attestation verify <datei> --repo JamDevLab/hacd`.

## Installieren

- **Windows:** Starte `hacd-<version>-windows-x64-setup.exe`. Der Installer ist noch nicht codesigniert, SmartScreen kann also warnen.
- **Linux (Debian, Ubuntu):** `sudo apt install ./hacd-<version>-linux-x64.deb`
- **Linux (andere):** Mache `hacd-<version>-linux-x64.AppImage` ausführbar und starte es.

Beim ersten Start öffnet sich eine Einrichtung mit vier kurzen Schritten. Du verbindest dich mit Home Assistant (URL, dann Anmeldung per Browser oder Token), wählst die Funktionen, die du nutzen willst, und stellst Autostart und Tray-Symbol ein. Du kannst sie überspringen und dich später auf der Seite „Verbindung“ im Einstellungsfenster verbinden.

## Updates

Die App prüft beim Start (Schalter unter Allgemein) und auf der Seite Info die GitHub Releases (`releases/latest/download/latest.json`). Sie installiert nie ohne Klick, und das Update muss eine gültige Signatur tragen.

## Wo die Daten liegen

- Einstellungen: `%APPDATA%\hacd` (Windows), `~/.config/hacd` (Linux).
- Logdatei und Webview-Daten: `%LOCALAPPDATA%\hacd` (Log in `logs\`), `~/.local/share/hacd`.
- Token und Webhook-ID: der Schlüsselbund des Betriebssystems, Dienst `hacd`.
- Installationen von vor 0.1 (`de.jamdevlab.hacompanion`) werden beim ersten Start übernommen. Der alte Ordner bleibt liegen und kann gelöscht werden.

Um den PC ganz zu entfernen, lösche das Gerät in Home Assistant (Einstellungen → Geräte & Dienste → Mobile App), deinstalliere die App und lösche die genannten Ordner.
