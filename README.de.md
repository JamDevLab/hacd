<div align="center">

<img src="docs/icon.svg" width="96" alt="">

# HA Companion Desktop

### Dein Windows- oder Linux-PC als Gerät in Home Assistant, direkt aus dem Tray.

[English](README.md) · **Deutsch**

[![Release](https://badgen.net/github/tag/JamDevLab/hacd?label=release)](https://github.com/JamDevLab/hacd/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE)
[![CI](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml/badge.svg)](https://github.com/JamDevLab/hacd/actions/workflows/ci.yml)

</div>

HA Companion Desktop (`hacd`) ist ein inoffizielles Community-Projekt: eine kleine Tray-App für Windows und Linux (macOS später). Sie meldet deinen PC über die Integration `mobile_app` bei Home Assistant an, sodass der PC als Gerät mit Sensoren erscheint. Benachrichtigungen, Schnellaktionen und PC-Befehle laufen über dieselbe Verbindung, ohne MQTT und ohne offenen Port am PC. Sie ist eine Desktop-App, und in Home Assistant muss nichts zusätzlich installiert werden; eine [optionale Integration](docs/INTEGRATION.de.md) ergänzt Buttons und einen Mediaplayer für den PC. Gedacht ist sie für Home-Assistant-Nutzer, die den PC in ihren Automationen haben wollen.

<p align="center">
  <img src="docs/screenshots/de/settings.png" width="520" alt="Einstellungsfenster, Seite Sensoren">
  <img src="docs/screenshots/de/light-panel.png" width="200" alt="Schnellzugriff am Tray-Icon">
  <img src="docs/screenshots/de/dashboard.png" width="420" alt="Dashboard-Fenster (Demo-Inhalt)">
</p>
<p align="center"><sub>Einstellungen · Schnellzugriff mit Karten · Dashboard: deine Home-Assistant-Oberfläche als Tray-Popup (Webview, Demo-Inhalt)</sub></p>

<details>
<summary>Weitere Screenshots</summary>

<p align="center">
  <img src="docs/screenshots/de/quick-panel-settings.png" width="420" alt="Seite Schnellzugriff mit Karten-Editor">
  <img src="docs/screenshots/de/panel.png" width="200" alt="Der größere Schnellzugriff als Web-View">
  <img src="docs/screenshots/de/overlay.png" width="420" alt="Suche">
  <img src="docs/screenshots/en/toast.png" width="300" alt="Benachrichtigung mit Aktionsbuttons">
</p>

</details>

> **Stand: in Arbeit.** Die App ist benutzbar, wird aber aktiv weiterentwickelt (0.x): Funktionen und Einstellungen können sich noch ändern, und es gibt Ecken und Kanten. Die Home-Assistant-Integration ist experimentell, der leichte Schnellzugriff noch neu. Rückmeldungen und Fehlerberichte sind willkommen. Was funktioniert und was offen ist, steht in [PLAN.md](PLAN.md).

> **Hinweis:** Befehle, die Home Assistant an den PC schickt (Sperren, Herunterfahren, eigene Programme), sind standardmäßig aus. Wer einen Befehl aktiviert, vertraut jedem Home-Assistant-Nutzer, der `notify` für diesen PC aufrufen darf. Siehe [Haftungsausschluss](#haftungsausschluss).

## Funktionen

- **Sensoren**: CPU- und Speicherauslastung und letzter Start sind standardmäßig an. Datenträger, Temperaturen, Akku, Netzwerk, WLAN, Latenz zu HA, externe IP, VPN, Leerlaufzeit, Kamera und Mikrofon in Benutzung, Audio läuft, aktives Fenster, Lautstärke, Wiedergabe, verbundene Bluetooth-Geräte sowie laufende Programme und ihre offenen Fenster sind optional und aus, bis du sie einschaltest. Eigene Programme können außerdem Skript-Sensoren melden.
- **Benachrichtigungen**: mit Bildern, Aktionsbuttons und Textfeld zum Antworten, als Systembenachrichtigung oder im eigenen Toast-Fenster der App. Ton: ein Systemton nach Namen, lautlos oder eine eigene Datei.
- **PC-Befehle**: Sperren, Ruhezustand, Herunterfahren (mit Countdown), Lautstärke, Bildschirmhelligkeit, Medientasten, URL öffnen, eine Sounddatei von HA abspielen, einen Text vorlesen (Sprache erzeugt HA) und eigene Programme. Es laufen nur Befehle, die du aktivierst, und Home Assistant schickt nie Programmtext.
- **Schnellzugriff**: Karten auf einem Raster mit 2 bis 6 Spalten am Tray-Symbol: Entität, Button, Schalter, Person, Licht (Helligkeit, Farbe), Rollladen, Klima, Kamera, Schloss, Staubsauger, Luftbefeuchter, Alarmanlage, Wetter, Mediaplayer (Cover, Spulen, Lautstärke), 3D-Drucker (Klipper), Sensor mit Verlaufsgrafik und eigener Dienstaufruf, jeweils mit frei wählbarem Symbol. Bearbeiten per Drag and Drop auf der Seite Schnellzugriff. Der Schnellzugriff ist ein kleines natives Fenster; einen größeren als Web-View gibt es als Option.
- **Suche**: ein Hotkey, der alle Entitäten durchsucht, mit optionalem Entitätsfilter.
- **Hotkeys**: Eine Taste ruft einen festen Dienst für eine Entität auf oder sendet ein Ereignis für deine Automationen.
- **Assist**: Satz in ein kleines Fenster tippen oder sprechen, Home Assistant führt ihn aus und antwortet. Öffnet sich über Tray-Menü, Suche, Karte oder Hotkey.
- **Zuhause oder abwesend**: Der PC kann seinen `device_tracker` füllen (standardmäßig aus, ohne Koordinaten).
- **Sicherung**: alle Einstellungen in eine Datei speichern und wiederherstellen, ohne den Token.
- **Dashboard**: dein Home-Assistant-Dashboard in einem kleinen Tray-Fenster, optional und ohne Zugriff auf die App.
- **Anmeldung**: Langzeit-Token einfügen oder im Browser anmelden; „Im Netzwerk suchen“ findet Home Assistant per mDNS.
- **Sparsam**: Solange kein Fenster offen ist, läuft nur der Tray.
- Oberfläche auf **Englisch und Deutsch**.

## Datenschutz

- Keine Werbung, kein Tracking, keine Analyse. Die App spricht nur mit deinem Home-Assistant-Server und für die Update-Prüfung mit GitHub (unter Allgemein abschaltbar). Zwei optionale Funktionen kontaktieren andere: der Sensor „Externe IP“ fragt `api.ipify.org`, und die Personenkarte lädt OpenStreetMap-Kacheln.
- Token und Webhook-ID liegen im Schlüsselbund des Betriebssystems, nie in einer Datei.
- Sensoren außer CPU, Speicher und letztem Start sind standardmäßig aus. Kamera und Mikrofon melden nur „in Benutzung“, nie Inhalte. Ton nimmt die App nur auf, während du mit Assist sprichst, und schickt ihn nur an dein Home Assistant. Details: [Konfiguration](docs/CONFIGURATION.de.md#sensoren-und-datenschutz).
- Bei einer `http://`-Adresse läuft das Token unverschlüsselt durchs Netz. Die App warnt, wenn die Adresse nicht dieser PC ist.

## Schnellstart

1. Lade den Installer vom [neuesten Release](https://github.com/JamDevLab/hacd/releases/latest) (Windows `.exe`, Linux `.deb` oder `.AppImage`) und installiere ihn, siehe [Installation](docs/INSTALLATION.de.md). Der Windows-Installer ist noch nicht codesigniert, SmartScreen kann also warnen (Weitere Informationen → Trotzdem ausführen). Prüfe den Download mit `SHA256SUMS.txt` oder `gh attestation verify`.
2. Beim ersten Start öffnet sich eine kurze Einrichtung mit einem Beispiel des Schnellzugriffs. Trage dort Home-Assistant-URL und Gerätenamen ein. Drücke **Per Browser anmelden** oder wechsle zu **Token**, füge ein Langzeit-Zugriffstoken ein (Profil → Sicherheit) und drücke Verbinden.

Unter Linux muss für das Token ein Secret Service laufen (gnome-keyring oder KWallet), und globale Hotkeys funktionieren nur mit X11.

Speicher: Unter Windows 11 braucht die App etwa 30 MB, solange kein Fenster offen ist, und der leichte Schnellzugriff etwa 50 MB zusätzlich, solange er offen ist. Beim Schließen wird er beendet; hältst du ihn im Hintergrund geladen, öffnet er sofort, und die 50 MB bleiben belegt. Alle anderen Fenster sind Webviews (WebView2 unter Windows, WebKitGTK unter Linux) und brauchen einige hundert MB, solange sie offen sind. Sie werden beim Schließen beendet, außer du hältst sie geladen. Nach einem Update von 0.4.1 oder älter hast du noch den Schnellzugriff als Web-View, der standardmäßig geladen bleibt; auf den leichten wechselst du unter Schnellzugriff.

Der PC erscheint jetzt unter Einstellungen → Geräte & Dienste → Mobile App. Der `device_tracker.<pc>`, den Home Assistant für jedes Mobile-App-Gerät anlegt, bleibt `unknown`, bis du [Zuhause oder abwesend](docs/CONFIGURATION.de.md#zuhause-oder-abwesend) einschaltest.

## Dokumentation

- [Integration](docs/INTEGRATION.de.md): optionale HA-Integration mit Buttons, Lautstärke und Audioausgabe als Entitäten.
- [Installation](docs/INSTALLATION.de.md): Voraussetzungen, Download, Prüfsummen, Updates, Speicherorte.
- [Konfiguration](docs/CONFIGURATION.de.md): Sensoren, Benachrichtigungen, PC-Befehle mit YAML-Beispielen, Hotkeys, Dashboard, Mediaplayer.
- [Entwicklung](docs/DEVELOPMENT.de.md): Bauen, Tests, Projektstruktur, Release.

## Entwicklung

Voraussetzungen: Rust (stable), Node 22.17+ und unter Linux die [Tauri-Voraussetzungen](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
npm run tauri dev
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

Mehr in [docs/DEVELOPMENT.de.md](docs/DEVELOPMENT.de.md).

## Mitwirken

Fragen, Ideen und Automations-Beispiele gehören in die [Discussions](https://github.com/JamDevLab/hacd/discussions). Issues und Pull Requests sind willkommen, siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md). Sicherheitslücken bitte privat melden, wie in [SECURITY.md](SECURITY.md) beschrieben.

## KI-Unterstützung

Dieses Projekt wurde mit Hilfe von KI-Werkzeugen (Claude von Anthropic) entwickelt. Anforderungen, Designentscheidungen sowie Prüfung und Test der Ergebnisse liegen beim Maintainer. Der Code ist durch automatische Tests abgedeckt (`cargo test`), aber nicht unabhängig geprüft. Prüfe ihn selbst oder lass ihn prüfen, bevor du ihn mit Befehlen nutzt, die deinen PC herunterfahren oder Programme starten können. Fehler bitte als Issue, Sicherheitslücken privat melden (siehe [SECURITY.md](SECURITY.md)).

## Lizenz

HA Companion Desktop steht unter der [Apache License 2.0](LICENSE). Copyright (C) 2026 JamDevLab. Fremde Komponenten: [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

### Haftungsausschluss

Die Software wird ohne jegliche Gewähr bereitgestellt (Apache-2.0, Abschnitte 7 und 8). Du verantwortest, welche Befehle du aktivierst und wer sie über Home Assistant erreichen kann.

### Marken

Home Assistant ist eine Marke der Open Home Foundation. Dieses Projekt steht in keiner Verbindung zu Home Assistant oder der Open Home Foundation und wird weder von ihnen unterstützt noch gefördert.
