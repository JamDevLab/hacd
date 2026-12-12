# Changelog

[English](CHANGELOG.md) · **Deutsch**

Alle wichtigen Änderungen stehen hier. Das Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), die Versionsnummern folgen [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

### Hinzugefügt

- Schnellzugriff und Dashboard lassen sich optional verschieben und in der Größe ändern (Seite Tray, standardmäßig aus). Position und Größe werden gemerkt, mit Zurücksetzen-Knopf.
- Suche: optionaler Entitätsfilter (gelistete Entitäten ausblenden oder nur diese anzeigen, IDs oder Muster mit `*`).

### Geändert

- Ein zweiter Klick auf das Tray-Symbol bei offenem Schnellzugriff schließt ihn und öffnet das Dashboard (falls aktiviert).
- Das Dashboard-Fenster lässt sich nur noch skalieren, wenn „Größe änderbar“ an ist.
- Die Lizenz ist jetzt Apache-2.0 (vorher AGPL-3.0-or-later). Die Beitragsvereinbarung (CLA) entfällt; Beiträge werden unter Apache-2.0, Abschnitt 5, angenommen. Version 0.1.0 bleibt unter der AGPL.

### Sicherheit

- Die API- und WebSocket-Clients vertrauen jetzt dem Zertifikatsspeicher des Betriebssystems, damit ein Zertifikat aus einer lokalen CA funktioniert.
- `settings.json` wird unter Linux mit Modus 0600 geschrieben; die Home-Assistant-URL darf keinen Benutzernamen und kein Passwort mehr enthalten.
- Die von Home Assistant gelieferte Webhook-ID wird geprüft, bevor sie in einem Anfragepfad landet.
- Verbindung, Befehls-Allowlist, Update-Installation, Hotkeys, Autostart und externe Bilder lassen sich nur noch im Einstellungsfenster ändern.
- Die CI prüft die Rust- und npm-Abhängigkeiten auf bekannte Schwachstellen.

## [0.1.0] - 2026-12-07

### Neu

- Meldet den PC über die Integration `mobile_app` bei Home Assistant an. Token und Webhook-ID liegen im Schlüsselbund des Betriebssystems.
- Sensoren: CPU-Auslastung, Speicherauslastung und letzter Start sind standardmäßig an. Datenträgerbelegung, CPU- und GPU-Temperatur, Akku, lokale IP, Netzwerkraten, Leerlaufzeit, Benutzer aktiv, Kamera und Mikrofon in Benutzung, Sitzung gesperrt, aktives Fenster, Lautstärke, stummgeschaltet und Wiedergabe sind optional.
- Benachrichtigungen über den WebSocket-Push-Kanal, mit Bildern und Aktionsbuttons. Sie erscheinen als Systembenachrichtigung oder im eigenen Toast-Fenster der App.
- PC-Befehle, die Home Assistant auslösen kann (Sperren, Ruhezustand, Herunterfahren, Neustart, Lautstärke, Medientasten, URL öffnen und eigene Programme). Alle sind aus, bis du sie aktivierst. Herunterfahren und Neustart haben einen Countdown von 30 Sekunden.
- Schnellzugriff am Tray-Symbol mit Favoriten, den letzten Benachrichtigungen sowie CPU und Speicher.
- Suche und globale Hotkeys, die einen festen Dienst für eine Home-Assistant-Entität aufrufen.
- Optionales Dashboard-Fenster am Tray-Symbol, ohne Zugriff auf die App.
- Update-Prüfung über GitHub Releases, signiert, installiert nie ohne Klick.
- Oberfläche auf Englisch und Deutsch, Autostart, eine einzige Instanz.
- Einstellung „Bilder von anderen Servern laden“ (standardmäßig aus) für Benachrichtigungsbilder.
- Warnung auf der Seite Verbindung, wenn die Home-Assistant-URL `http://` nutzt und nicht auf diesen PC zeigt.

### Sicherheit

- Benachrichtigungsbilder: nur gängige Bildtypen, höchstens 5 MiB und nur von Home Assistant selbst, es sei denn, du erlaubst andere Server.
- WebSocket-Nachrichten sind auf 2 MiB begrenzt.
- `nvidia-smi` wird nach 5 Sekunden beendet.

[Unreleased]: https://github.com/JamDevLab/hacd/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/JamDevLab/hacd/releases/tag/v0.1.0
