# Home-Assistant-Integration (optional)

> **Experimentell**, in Arbeit.

Die App funktioniert auch ohne sie. Befehle laufen schon über `notify.mobile_app_<pc>`, siehe [Konfiguration](CONFIGURATION.de.md). Die Integration gibt dafür echte Entitäten: Buttons, Regler für Lautstärke und Bildschirmhelligkeit, Schalter und Auswahlfelder für Audioausgabe und Mikrofon, am selben Gerät wie die Sensoren des PCs.

Sie sendet dieselben `command_*`-Nachrichten. Am Sicherheitsmodell ändert sich nichts: Die App führt einen Befehl nur aus, wenn du ihn unter **Befehle** eingeschaltet hast.

## Installation

1. Per HACS als eigenes Repository (`https://github.com/JamDevLab/hacd`, Typ Integration) installieren, oder `custom_components/hacd` nach `config/custom_components/` von Home Assistant kopieren.
2. Home Assistant neu starten.
3. **Einstellungen → Geräte & Dienste → Integration hinzufügen → HA Companion Desktop**, den PC wählen. Die App muss auf dem PC laufen und verbunden sein.

## Entitäten

Nur eingeschaltete Befehle bekommen eine Entität. Die App meldet sie im Diagnose-Sensor `hacd_capabilities` („hacd commands“). Änderst du die Einstellungen, ziehen die Entitäten innerhalb einer Sensor-Runde nach.

| Entität | Befehl |
|---|---|
| Buttons: Sperren, Standby, Ruhezustand, Herunterfahren, Neustart, Abmelden, Bildschirme aus und an, Medientasten, Ton stoppen | `command_lock`, `command_sleep`, ... |
| Button: Einschalten (Wake-on-LAN) | keiner, Home Assistant sendet das Paket selbst |
| Zahl: Lautstärke | `command_volume` |
| Zahl: Bildschirmhelligkeit | `command_brightness` |
| Schalter: Stumm, Wachhalten | `command_mute` / `command_unmute`, `command_keep_awake` / `command_allow_sleep` |
| Auswahl: Audioausgabe, Mikrofon | `command_audio_output`, `command_audio_input` |
| Mediaplayer: Wiedergabe/Pause, Weiter, Zurück, Stopp, Lautstärke, Stumm, Datei abspielen | die Medien-, Lautstärke- und Sound-Befehle |

Der Mediaplayer zeigt Titel, Interpret und Zustand aus den Sensoren „Now playing“ (standardmäßig aus, unter Sensoren einschalten), „Volume level“ und „Volume muted“. Ohne sie sendet er die Tasten trotzdem, zeigt aber keinen Zustand.

Der Lautstärkeregler folgt dem PC, wenn der Sensor „Lautstärke“ eingeschaltet ist (standardmäßig aus). Schaltest du den Sensor erst später ein, lade die Integration einmal neu.

Bildschirmhelligkeit, Stumm, Wachhalten, Audioausgabe und Mikrofon sind „angenommener Zustand“, ohne diesen Sensor auch der Lautstärkeregler: Home Assistant zeigt, was es zuletzt gesendet hat, nicht was der PC meldet. Änderst du sie am PC, zieht die Entität nicht nach.

### PC einschalten (Wake-on-LAN)

Der Button erscheint, sobald die App (ab 0.4.1) die MAC-Adresse des PCs gemeldet hat. Home Assistant merkt sie sich, deshalb geht er auch nach einem Neustart von Home Assistant, während der PC aus ist. Du musst dafür keinen Befehl einschalten.

- Wake-on-LAN im BIOS/UEFI und beim Netzwerkadapter im Betriebssystem einschalten.
- Home Assistant und der PC müssen im selben Netzwerk sein. Das Paket ist ein Broadcast und geht nicht über Router oder VLANs hinweg.
- Netzwerkkabel verwenden. Über WLAN wachen die meisten PCs nicht auf.
- Wacht ein Windows-PC aus dem Standby auf, startet aber nach dem Herunterfahren nicht, schalte testweise in den Energieoptionen den „Schnellstart“ aus.

Die Adresse gehört zu dem Adapter, den der PC gerade benutzt. Verdeckt ein VPN sie, bleibt die letzte bekannte erhalten. Das Paket enthält kein Passwort, und Home Assistant bekommt keine Bestätigung; ob der PC gestartet ist, zeigt **Online**.

### Online und die Werte eines PCs, der weg ist

Der Binärsensor **Online** zeigt, ob die App mit Home Assistant verbunden ist. Geht er aus, setzt die Integration auch die Sensoren des PCs auf „nicht verfügbar“, damit keine alten Werte stehen bleiben. Das klappt ohne Zutun der App, also auch nach Absturz, Stromausfall oder im Standby.

- App beendet oder PC normal heruntergefahren: aus nach höchstens etwa 15 Sekunden.
- Absturz, Stromausfall, Standby oder Netzwerkausfall: meist nach 1 bis 2 Minuten. Kurze Aussetzer werden ignoriert.

Ist die App wieder da, sendet sie alle Werte neu. Die Buttons und anderen Befehls-Entitäten bleiben verfügbar.

## Dateien und gesprochener Text

Ist in der App der Befehl zum Abspielen einer Sounddatei von Home Assistant eingeschaltet, spielt der Mediaplayer Audio aus dem Medienbrowser und gesprochenen Text (TTS). Home Assistant erzeugt die Sprachdatei, der PC lädt sie und spielt sie ab. Dateien von anderen Servern lehnt er ab.

```yaml
action: tts.speak
target:
  entity_id: tts.meine_engine
data:
  media_player_entity_id: media_player.my_pc
  message: Die Waschmaschine ist fertig
```

Noch nicht mit einer echten TTS-Engine getestet.

## Tests

```bash
python3 -m venv .venv && .venv/bin/pip install -r requirements-test.txt && .venv/bin/pytest
```
