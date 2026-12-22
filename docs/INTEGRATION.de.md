# Home-Assistant-Integration (optional)

> **Experimentell**, in Arbeit.

Die App funktioniert auch ohne sie. Befehle laufen schon über `notify.mobile_app_<pc>`, siehe [Konfiguration](CONFIGURATION.de.md). Die Integration gibt dafür echte Entitäten: Buttons, einen Lautstärke-Regler, Schalter und eine Auswahl der Audioausgabe, am selben Gerät wie die Sensoren des PCs.

Sie sendet dieselben `command_*`-Nachrichten. Am Sicherheitsmodell ändert sich nichts: Die App führt einen Befehl nur aus, wenn du ihn unter **Befehle** eingeschaltet hast.

## Installation

1. Per HACS als eigenes Repository (`https://github.com/JamDevLab/hacd`, Typ Integration) installieren, oder `custom_components/hacd` nach `config/custom_components/` von Home Assistant kopieren.
2. Home Assistant neu starten.
3. **Einstellungen → Geräte & Dienste → Integration hinzufügen → HA Companion Desktop**, den PC wählen. Der PC muss verbunden sein, die App läuft.

## Entitäten

Nur eingeschaltete Befehle bekommen eine Entität. Die App meldet sie im Diagnose-Sensor `hacd_capabilities` („hacd commands“). Änderst du die Einstellungen, ziehen die Entitäten innerhalb einer Sensor-Runde nach.

| Entität | Befehl |
|---|---|
| Buttons: Sperren, Standby, Ruhezustand, Herunterfahren, Neustart, Abmelden, Bildschirme aus, Medientasten, Ton stoppen | `command_lock`, `command_sleep`, ... |
| Zahl: Lautstärke | `command_volume` |
| Schalter: Stumm, Wachhalten | `command_mute` / `command_unmute`, `command_keep_awake` / `command_allow_sleep` |
| Auswahl: Audioausgabe | `command_audio_output` |
| Mediaplayer: Wiedergabe/Pause, Weiter, Zurück, Stopp, Lautstärke, Stumm | die Medien- und Lautstärke-Befehle |

Der Mediaplayer zeigt Titel, Interpret und Zustand aus den Sensoren „Now playing“ (standardmäßig aus, unter Sensoren einschalten), „Volume level“ und „Volume muted“. Ohne sie sendet er die Tasten trotzdem, zeigt aber keinen Zustand.

Lautstärke, Stumm, Wachhalten und Audioausgabe sind „angenommener Zustand“: Home Assistant zeigt, was es zuletzt gesendet hat, nicht was der PC meldet. Änderst du sie am PC, zieht die Entität nicht nach.

## Tests

```bash
python3 -m venv .venv && .venv/bin/pip install -r requirements-test.txt && .venv/bin/pytest
```
