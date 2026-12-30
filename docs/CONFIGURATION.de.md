# Konfiguration

[English](CONFIGURATION.md) · **Deutsch**

Alle Einstellungen findest du im Einstellungsfenster der App (Tray-Symbol → Einstellungen). Sie liegen in einer lokalen `settings.json`. Token und Webhook-ID liegen im Schlüsselbund des Betriebssystems.

## Verbindung

Trage die Home-Assistant-URL und einen Gerätenamen ein und wähle die Anmeldung: „Browser“ oder „Token“, ein Langzeit-Zugriffstoken (HA → Profil → Sicherheit). Ist der PC verbunden, stehen Adresse und Gerätename oben auf der Seite. Die App sendet das Token bei jeder Verbindung für Push-Nachrichten und Kacheln und wenn sie Bilder und Töne von HA lädt. Sensorwerte und Ereignisse laufen über die Webhook-ID, ohne Token.

- „Im Netzwerk suchen“ trägt die URL für dich ein. Die App lauscht 3 Sekunden nach Home Assistant im lokalen Netz (mDNS, `_home-assistant._tcp`) und zeigt Fundstellen als Knöpfe an. Sie sendet dabei nichts an HA, nur Multicast-Anfragen im LAN. Firewalls oder VLANs können die Suche blockieren; trage die URL dann von Hand ein. Jedes Gerät im Netz kann auf die Suche antworten. Prüfe deshalb vor dem Anmelden, ob die Adresse deine ist.
- Bei „Browser“ brauchst du kein eigenes Token. Die App öffnet die Anmeldeseite von Home Assistant und empfängt die Antwort auf einem temporären Port auf `127.0.0.1` (sie wartet bis zu 5 Minuten). Danach legt sie ein Langzeit-Token „HA Companion Desktop (Gerätename)“ für diesen PC an, das du in HA unter Profil → Sicherheit widerrufen kannst.
- „Trennen“ beendet das Senden und vergisst das Token. Das Gerät bleibt in HA registriert, ein erneutes Verbinden legt also kein Duplikat an.

> **Device-Tracker:** Home Assistant legt für jedes Mobile-App-Gerät einen `device_tracker.<pc>` an. Er bleibt `unknown`, bis du „Home Assistant melden, ob dieser PC zuhause ist“ einschaltest, siehe [Zuhause oder abwesend](#zuhause-oder-abwesend).

> **Hinweis:** Bei einer `http://`-URL wird das Token unverschlüsselt durchs Netzwerk gesendet. Auf dem PC, auf dem Home Assistant selbst läuft (`localhost`, `127.0.0.1`), ist das in Ordnung. Für jeden anderen Rechner nutze `https://`. Die App zeigt bei `http://`-Adressen auf anderen Rechnern eine Warnung.

### Zweite Adresse

Für einen Laptop, der auch unterwegs läuft, trägst du unten auf der Seite Verbindung unter „Zweite Adresse“ (zum Aufklappen anklicken) eine weitere Adresse desselben Home Assistant ein, zum Beispiel die externe. Die App prüft alle 20 Sekunden beide: Sie nutzt die erste Adresse, sobald diese antwortet, und sonst die zweite. Die Seite zeigt, welche gerade benutzt wird.

- Das Token geht an die benutzte Adresse, trage also nur eigene ein. Vor dem Wechsel liest die App ohne Token eine öffentliche Datei (`manifest.json`) und prüft, ob dort Home Assistant antwortet.
- Nutze wenn möglich für beide Adressen `https://`. Eine lokale `http://`-Adresse kann in einem fremden Netz zu einem anderen Gerät gehören, das sich als Home Assistant ausgeben und das Token bekommen könnte.
- Nutzt die erste Adresse `http://`, trag unter der zweiten Adresse die Namen deiner WLANs zuhause ein. In jedem anderen WLAN überspringt die App dann die erste Adresse und sendet nichts dorthin. Das wirkt nicht am Netzwerkkabel, in einem WLAN mit demselben Namen wie deinem und wenn die App den Namen nicht lesen kann. Ob sie es kann, zeigt der Sensor „WLAN-Name“; Windows 11 verlangt dafür eventuell die Standortdienste.
- Die WLAN-Namen schützen auch die Browser-Anmeldung und ein Dashboard mit eigener `http://`-Adresse. In jedem anderen WLAN öffnet sich ein solches Dashboard nicht, auch nicht über ein VPN. Ein Dashboard auf der zweiten Adresse öffnet sich weiterhin.
- Ist das Dashboard beim Netzwechsel geladen, kann seine Seite die erste Adresse noch bis zu 20 Sekunden lang ansprechen, bis die App es schließt.
- Im Dashboard meldest du dich für jede Adresse einmal an.
- „Sicherung speichern“ schreibt die Adresse in die Datei, „Aus Datei wiederherstellen“ übernimmt sie aber nicht: Dieser PC behält seine bisherige zweite Adresse. Auch eingetragene WLAN-Namen bleiben erhalten.

## Sensoren und Datenschutz

Jeder Sensor außer CPU, Speicher und letztem Start ist standardmäßig aus. Die Sensoren für Kamera und Mikrofon melden nur „in Benutzung“ ja oder nein, nie welches Programm sie nutzt und nie ein Bild oder einen Ton.

Woher die Werte kommen:

- Kamera und Mikrofon: Unter Linux gilt die Kamera als benutzt, wenn ein Prozess deines Benutzers `/dev/video*` geöffnet hat, das Mikrofon, wenn ein ALSA-Aufnahmestrom läuft oder der Audiodienst (PipeWire oder PulseAudio, abgefragt mit `pactl`) ein benutztes Eingabegerät meldet. Bluetooth-Headsets erkennt die App nur mit `pactl`. Unter Windows gilt das Mikrofon als benutzt, solange ein Programm von einem Eingabegerät aufnimmt, auch wenn du dort stummgeschaltet bist. Die Kamera gilt als benutzt, solange Windows ein Programm meldet, das ihr Bild abruft. Liefert Windows keine solche Meldung (alte Windows-10-Versionen, N-Editionen ohne Media Feature Pack), liest die App die Nutzungsliste der Datenschutzeinstellungen in der Registry, die weniger zuverlässig ist.
- Sitzung gesperrt: Windows prüft den Eingabedesktop, Linux fragt logind (`loginctl`).
- Vollbild-App: nur Windows (`SHQueryUserNotificationState`: eine Vollbild-App, ein Direct3D-Spiel oder eine Präsentation ist vorn). Unter Linux wird der Sensor nicht gemeldet.
- Leerlaufzeit: funktioniert unter Linux nur mit GNOME (Mutter über D-Bus).
- Lautstärke und stumm: Windows Core Audio, Linux `wpctl` (PipeWire).
- „Audio läuft“: unter Windows der Pegel des Standardausgangs, unter Linux ein nicht pausierter Strom in `pactl list sink-inputs`.
- WLAN-Name und Signal: Linux fragt NetworkManager (`nmcli`), Windows `netsh wlan show interfaces`.
- Ausstehende Updates, Neustart nötig und Druckaufträge: nur Windows, direkt bei Windows abgefragt. Updates zählt die App höchstens einmal pro Stunde aus dem Ergebnis der letzten Windows-Suche. Der erste Wert braucht deshalb einen Moment, und die Zahl kann bis zu einer Stunde alt sein. Druckaufträge zählt sie für die auf diesem PC eingerichteten Drucker, ohne Freigaben eines Druckservers.
- Latenz: wie lange eine TCP-Verbindung zu deinem HA-Rechner dauert.
- Externe IP: wird höchstens alle 10 Minuten bei `api.ipify.org` erfragt. Dieser Dienst sieht deine IP-Adresse, wie bei jeder Anfrage, und sonst nichts. Lass den Sensor aus, wenn du das nicht willst.

Skript-Sensoren (Seite Sensoren → „Sensoren aus eigenen Programmen“) starten ein eigenes Programm nach Zeitplan und senden seine Ausgabe an Home Assistant. Du gibst Name, vollständigen Pfad des Programms, Argumente, ein Intervall (10 s bis 24 h) und optional eine Einheit an. „Testen“ startet das Programm einmal, auch vor dem Speichern, und zeigt den Wert oder den Grund, warum es keinen gibt. Unter Linux füllt „Beispiel hinzufügen …“ einen fertigen Eintrag aus, den du vor dem Speichern ändern kannst: ausstehende Updates (braucht `apt`), Neustart nötig, den Status eines Dienstes oder die Laufzeit in Stunden.

- Das Programm wird direkt gestartet, nie über eine Shell, mit 10 Sekunden Limit. Es laufen nur Einträge, die du in diesem Fenster selbst angelegt hast; Home Assistant kann sie weder anlegen noch ändern.
- Nimm unter Windows besser nicht `powershell.exe` als Programm. hacd startet es ohne Fenster, und Microsoft Defender kann das für Schadsoftware halten und die App beenden.
- Die Ausgabe ist eine Zahl, Text (bis 255 Zeichen) oder JSON `{"state": 21.5, "attributes": {"raum": "Büro"}}`. Schlägt ein Lauf fehl, bleibt der letzte Wert.
- Die Einträge werden einmal pro Sensor-Runde geprüft, das Intervall ist also mindestens das Sensor-Intervall.
- Die HA-Entität heißt `script_<id>`. Die ID wird beim Anlegen festgelegt, und ein entfernter Eintrag lässt seine Entität in HA zurück (dort löschen).

Der Sensor **Aktives Fenster** sendet den Dateinamen des Programms im Vordergrund, zum Beispiel `firefox.exe`. Der Fenstertitel hat einen eigenen Sensor, **Titel des aktiven Fensters** (auf 255 Zeichen gekürzt). Titel können Dokumentnamen, Webseitentitel oder Chatpartner enthalten, und Home Assistant speichert sie im Verlauf. Beide Sensoren sind standardmäßig aus und nur unter Windows verfügbar. Willst du nur wissen, ob ein bestimmtes Fenster vorne ist, nimm eine Titel-Regel (siehe unten) und lass den Titel-Sensor aus. Wer einen Sensor ausschaltet, deaktiviert seine Entität in Home Assistant.

Platte und Netzwerk: Unter Sensoren kann der Platten-Sensor ein anderes Laufwerk oder einen anderen Mountpunkt lesen, und die Netzwerkraten zählen eine Schnittstelle statt aller summierten Nicht-Loopback-Schnittstellen. Die Wahl gilt ab der nächsten Runde. Die lokale IP ist immer die Adresse, mit der das Betriebssystem nach außen geht. Der Diagnose-Sensor „hacd commands“ enthält außerdem die MAC-Adresse dieses Adapters, die die [Integration](INTEGRATION.de.md) für Wake-on-LAN braucht. Unter „Erweitert“ lässt sich das Aktualisierungsintervall ändern (normal 10 bis 3600 s, schnell 2 bis 60 s für Kamera, Mikrofon, Gerade läuft und Audio); kürzere Intervalle bedeuten mehr Daten und CPU.

„Weitere Laufwerke, Adapter, Programme und Geräte“ auf derselben Seite legt zusätzliche Sensoren an, bis zu 10 je Art. Ein Laufwerk ergibt `disk_usage_<laufwerk>`, ein Adapter `network_received_<adapter>` und `network_sent_<adapter>`, ein Programm `process_<name>` (an, solange ein Programm mit diesem Dateinamen läuft), ein Windows-Dienst `service_<name>` (an, solange er läuft). Gib den „Dienstnamen“ aus den Eigenschaften des Dienstes in `services.msc` ein, zum Beispiel `Spooler`; er kann vom Anzeigenamen abweichen. Ein abgezogenes Laufwerk, ein fehlender Adapter und ein unbekannter Dienst werden als nicht verfügbar angezeigt.

An derselben Stelle gibt es drei weitere Arten:

- „Hat dieses Programm ein Fenster offen?“ (nur Windows) ergibt `window_<name>`. Der Sensor ist an, solange das Programm ein Fenster hat, auch ein minimiertes. Ein Programm, das nur im Tray sitzt, zählt als geschlossen. Gib den Dateinamen ein, zum Beispiel `steam.exe`. Apps aus dem Microsoft Store gehören alle zu `ApplicationFrameHost.exe` und lassen sich deshalb nicht unterscheiden.
- „Enthält der Titel des aktiven Fensters diesen Text?“ (nur Windows) ergibt `title_<text>`. Der Sensor ist an, solange der Titel des Fensters im Vordergrund deinen Text enthält; Groß- und Kleinschreibung sind egal. Der Titel wird auf dem PC geprüft und nicht gesendet. Dein Text schon: Er wird in Home Assistant zum Namen des Sensors. Geprüft wird einmal pro Sensor-Runde (alle 30 Sekunden, wenn du nichts änderst). Ein Fenster, das nur kurz vorne ist, kann deshalb übersehen werden.
- „Ist dieses Bluetooth-Gerät verbunden?“ ergibt `bluetooth_<name>` für ein bereits gekoppeltes Gerät, zum Beispiel ein Headset, unter Windows und Linux (BlueZ). Die App sucht keine Geräte und verbindet auch keine. Ein nicht mehr gekoppeltes Gerät und ein PC mit ausgeschaltetem Bluetooth werden als nicht verfügbar angezeigt.

Der Sensor **Monitor an** (standardmäßig aus) ist aus, wenn alle Bildschirme aus sind; ein gedimmter Bildschirm zählt als an. Windows meldet den Zustand selbst, unter Linux kommt er aus `/sys/class/drm`.

Der Sensor **VPN aktiv** ist an, wenn eine Netzwerkschnittstelle am Namen wie ein VPN aussieht (Linux: `tun*`, `tap*`, `wg*`, `ppp*`, `ipsec*` oder mit `vpn` im Namen; Windows: VPN, TAP, TUN, WireGuard, OpenVPN oder Wintun im Adapternamen). Ob die Verbindung steht, sieht er nicht: Ein Adapter, der im getrennten Zustand installiert bleibt, zählt als aktiv.

Experimentelle Hardware-Sensoren (teste sie auf deinem Rechner; ein Sensor bleibt nicht verfügbar, wenn nichts gefunden wird): Die CPU-Temperatur nutzt die Temperatursensoren des Betriebssystems (Linux hwmon, etwa k10temp oder coretemp; unter Windows braucht das oft Administratorrechte oder zeigt nichts). GPU-Temperatur und -Last nutzen sysfs bei AMD unter Linux und `nvidia-smi` bei NVIDIA unter Linux und Windows (wird nur gestartet, solange der Sensor an ist, und nach 5 Sekunden beendet). Bei AMD und Intel unter Windows kommt die Last aus den Leistungsindikatoren von Windows (ab Windows 10 Version 1709), ohne Temperatur. Es werden keine Treiber oder Dienste installiert.

Der Sensor **Gerade läuft** meldet `playing`, `paused` oder `idle` mit den Attributen `media_title`, `media_artist`, `media_album`, `app` und `media_duration` (Sekunden). Windows: die Mediensitzung des Systems. Linux: jeder MPRIS-Player auf dem Session-Bus. Er wird alle paar Sekunden geprüft.

Beim Beenden der App und beim Herunterfahren des PCs setzt die App ihre Sensoren in Home Assistant auf „nicht verfügbar“. Nach Absturz, Stromausfall oder im Standby kann sie das nicht, dann bleiben die letzten Werte stehen, außer du nutzt die [Integration](INTEGRATION.de.md): Sie bemerkt es selbst.

### Zuhause oder abwesend

Seite Sensoren: „Home Assistant melden, ob dieser PC zuhause ist“ (standardmäßig aus) füllt `device_tracker.<pc>` mit `home` oder `not_home`. Die App sendet keine Koordinaten. „Zuhause“ heißt: Die Adresse von Home Assistant führt in dein lokales Netz. Das funktioniert mit Netzwerkkabel (LAN) und WLAN.

- Ohne WLAN-Namen verlässt sich die App auf die DNS-Antwort des aktuellen Netzes, und die kann ein fremdes Netz fälschen. Sicherer ist es, dein WLAN einzutragen.
- Ist deine Adresse immer öffentlich (z. B. Nabu Casa) oder nutzt du ein VPN, trag die Namen deiner WLANs zuhause ein. Ist der PC im WLAN, zählen nur diese Namen als zuhause. Am Kabel entscheidet weiterhin die Adresse.
- „Abwesend“ kann nur gemeldet werden, wenn Home Assistant von außen erreichbar ist. Sonst bleibt der letzte Zustand stehen.
- Home Assistant ordnet den Tracker des PCs der Person zu, mit deren Konto du dich angemeldet hast. Bei einer Person gilt der Tracker, der sich zuletzt geändert hat, und dieser hat keine Koordinaten. Zeigt die Person im Schnellzugriff keine Entfernung oder keine Karte, oder „zuhause“, obwohl du unterwegs bist, entferne den PC in Home Assistant bei der Person (Einstellungen > Personen) und lass dort nur das Handy.

## Benachrichtigungen

HA sendet Benachrichtigungen mit `notify.mobile_app_<gerät>`. Sie erscheinen als Systembenachrichtigung oder im eigenen Toast-Fenster der App (Einstellung „Benachrichtigungen anzeigen als“). Aktionsbuttons melden sich als Event `mobile_app_notification_action` an HA zurück.

Eine Aktion mit der ID `REPLY` oder mit `behavior: textInput` zeigt ein Textfeld. Der Text kommt im selben Event als `reply_text` an. Diese Benachrichtigungen nutzen immer das eigene Toast-Fenster der App.

```yaml
action: notify.mobile_app_my_pc
data:
  message: Das Essen ist fertig
  data:
    actions:
      - action: REPLY
        title: Antworten
```

Ton: Unter Benachrichtigungen wählst du den Systemton (nach Namen), lautlos oder eine eigene Datei (wav, mp3, ogg, flac), mit Test-Button. Die Option „Bei Verbindungsproblemen benachrichtigen“ (Allgemein) zeigt eine Systembenachrichtigung, wenn die Sensoren oder der Push-Kanal ausfallen.

Bilder: Ein Benachrichtigungsbild lädt die App, nie das Fenster. Gezeigt werden nur PNG, JPEG, GIF, WebP und BMP bis 5 MiB. Standardmäßig werden nur Bilder geladen, die Home Assistant selbst ausliefert (zum Beispiel `/api/camera_proxy/...`). „Bilder von anderen Servern laden“ erlaubt andere Rechner. Dann sieht dieser Rechner deine IP-Adresse. Das Zugriffstoken geht nie an andere Rechner.

## PC-Befehle

HA kann den PC über `notify.mobile_app_<gerät>` mit einer Nachricht `command_*` steuern. Jeder Befehl ist aus, bis du ihn in den Einstellungen („PC-Befehle“) aktivierst.

> **Vertrauen:** Wer einen Befehl aktiviert, vertraut jedem Home-Assistant-Nutzer, der `notify.mobile_app_<gerät>` für diesen PC aufrufen kann. Aktiviere nur, was du brauchst, und halte eigene Programme kurz und fest. HA schickt nie Programmtext, nur die ID.

Herunterfahren, Neustart und Abmelden zeigen einen Countdown von 30 Sekunden mit Abbrechen-Button. Derselbe Befehl läuft höchstens einmal alle 5 Sekunden. Nach jedem Befehl bekommt HA das Event `hacompanion_command_result` (`command`, `success`, `error`, `device_id`).

| Nachricht | Daten | Linux | Windows |
|---|---|---|---|
| `command_lock` | | `loginctl lock-session` | `rundll32 user32.dll,LockWorkStation` |
| `command_sleep` | | `systemctl suspend` | `rundll32 powrprof.dll,SetSuspendState` |
| `command_shutdown` / `command_restart` | | `systemctl poweroff` / `reboot` | `shutdown.exe /s` bzw. `/r /t 0` |
| `command_volume` | `level` 0-100 | `wpctl set-volume` (PipeWire) | Core Audio (Standard-Ausgabegerät) |
| `command_brightness` | `level` 0-100 | nur der eingebaute Laptop-Bildschirm, über logind | Laptop-Bildschirm über den Grafiktreiber, externe Monitore über DDC/CI (muss im Menü des Monitors an sein); stellt jeden Bildschirm ein, der sich dimmen lässt |
| `command_mute` | | `wpctl set-mute` | Core Audio (Standard-Ausgabegerät) |
| `command_unmute` | | `wpctl set-mute ... 0` | Core Audio (Standard-Ausgabegerät) |
| `command_hibernate` | | `systemctl hibernate` | `shutdown.exe /h` |
| `command_logoff` | | `loginctl terminate-session $XDG_SESSION_ID` | `shutdown.exe /l` |
| `command_monitor_off` | | nicht unterstützt (unter Wayland gibt es keinen verlässlichen Weg) | `WM_SYSCOMMAND` / `SC_MONITORPOWER` an alle Fenster gesendet |
| `command_monitor_on` | | nicht unterstützt | eine winzige Mausbewegung weckt die Bildschirme und setzt dabei auch die Leerlaufzeit zurück; gleicher Schalter wie `command_monitor_off` |
| `command_media_play_pause` / `_next` / `_previous` / `_stop` | | `playerctl` (muss installiert sein) | Medientasten über `SendInput` |
| `command_resend_sensors` | | sendet in der nächsten Runde alle Sensorwerte erneut (z. B. nach einem HA-Neustart) | wie Linux |
| `command_play_sound` / `command_stop_sound` | `url` (Pfad oder URL auf deinem HA-Server: wav, mp3, ogg oder flac) | `ffplay`, `mpv`, `paplay`, `pw-play` oder `aplay` (eines muss installiert sein) | von der App dekodiert, Standard-Audioausgabe |
| `command_tts` | `text`, optional `engine` (z. B. `tts.piper`) und `language` (z. B. `de`) | Sprache kommt von HA, Wiedergabe wie bei einer Sounddatei | wie Linux |
| `command_audio_output` | `name` (Gerätename oder ein Teil davon, Groß-/Kleinschreibung egal; ein genauer Name gewinnt) | `pactl set-default-sink` (PipeWire/PulseAudio) | Core-Audio-Liste, Standard über das undokumentierte `IPolicyConfig` für alle drei Rollen |
| `command_audio_input` | `name` (Mikrofon, gesucht wie bei der Audioausgabe) | `pactl set-default-source` | wie bei der Audioausgabe |
| `command_app_volume` | `name` (Programm, z. B. `spotify.exe`), `level` 0-100 | `pactl set-sink-input-volume` | Lautstärkemixer; auf beiden Systemen wird ein Programm erst gefunden, wenn es einen Audiostream geöffnet hat |
| `command_keep_awake` / `command_allow_sleep` | | `systemd-inhibit` (Leerlauf und Standby) | `SetThreadExecutionState` (System und Bildschirm bleiben an) |
| `command_open_url` | `url` (http/https) | `xdg-open` | `rundll32 url.dll,FileProtocolHandler` |
| `command_run` | `id` eines eigenen Eintrags | dein Programm | dein Programm |

Eigene Programme (ID, Programm, Argumente) legst du nur in der App fest. HA sendet nur die ID. Es kann Programm und Argumente nie ändern, und nichts läuft über eine Shell. Im Argumentfeld setzt du ein Argument mit Leerzeichen in doppelte Anführungszeichen (`--title "mein Titel"`); `\"` und `\\` stehen für ein Anführungszeichen oder einen Backslash innerhalb der Anführungszeichen.

### Warum Befehle über `notify` laufen

So macht es auch die offizielle HA-Android-App für ihre `command_*`-Nachrichten. Die Nachricht läuft über den WebSocket-Push-Kanal, den die App ohnehin offen hält, also braucht der PC keinen offenen Port. Sie geht an genau ein Gerät, die App bestätigt sie, und Duplikate werden gefiltert. `mobile_app` kann für ein Gerät keine Buttons oder Schalter anlegen, deshalb gibt es keine Entität zum Drücken. Ein Skript (unten) liefert dir eine.

Der PC muss online und verbunden sein („Benachrichtigungen: verbunden“ in den Einstellungen). Befehle, die gesendet werden, während er offline ist, werden nicht gespeichert und laufen später nicht.

### Beispiele

Einen Befehl senden (Entwicklerwerkzeuge → Aktionen, oder in einer Automation):

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_volume
  data:
    level: 30
```

Verpacke Befehle in Skripte, um Buttons für Dashboards, Sprachassistenten und Automationen zu bekommen (Einstellungen → Automationen & Szenen → Skripte → In YAML bearbeiten):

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

Lass dich informieren, wenn ein Befehl fehlschlägt (deaktiviert, unbekannte ID, zu oft, abgebrochen, Programm nicht gefunden):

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

Ersetze `my_pc` durch den Gerätenamen, wie HA ihn in `notify.mobile_app_...` zeigt (Kleinbuchstaben, Leerzeichen werden zu `_`).

### Ton am PC abspielen

Aktiviere unter PC-Befehle „Sound abspielen & Text vorlesen (TTS)“. Die Datei muss wav, mp3, ogg oder flac sein (höchstens 30 MB) auf deinem HA-Server sein, zum Beispiel `config/www/chime.wav`, erreichbar als `/local/chime.wav`. Die App lädt sie mit ihrem Token (nur von deinem HA-Server, nie von anderen Hosts) und spielt sie ab. Unter Windows decodiert die App die Formate selbst; unter Linux startet sie den ersten installierten Player aus ffplay, mpv, paplay, pw-play, aplay (mp3 spielen zuverlässig nur ffplay und mpv). Ein neuer Ton ersetzt den laufenden.

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_play_sound
  data:
    url: /local/chime.wav
```

`command_stop_sound` stoppt ihn.

### Text vorlesen

`command_tts` nutzt denselben Schalter und braucht keine Integration. Home Assistant macht aus dem Text (höchstens 512 Zeichen) Sprache, der PC spielt die Datei ab.

```yaml
action: notify.mobile_app_my_pc
data:
  message: command_tts
  data:
    text: Die Waschmaschine ist fertig
```

In Home Assistant muss eine Sprachausgabe eingerichtet sein, zum Beispiel Piper (lokal) oder Google Translate (schickt den Text an Google). Ohne `engine` nimmt die App Home Assistant Cloud, falls vorhanden, sonst die erste `tts`-Entität. Mit der optionalen [Integration](INTEGRATION.de.md#dateien-und-gesprochener-text) geht auch `tts.speak`.

### Mediaplayer in HA

Der `universal`-Mediaplayer von HA kann aus den Sensoren und Befehlen eine einzige `media_player`-Entität machen. In der App zeigt der Button „Mediaplayer-YAML“ neben „Gerade läuft“ (Seite Sensoren) das Beispiel mit deinem Gerätenamen. Schalte vorher die Sensoren „Gerade läuft“ und „Stumm geschaltet“ ein und aktiviere die Medien- und Lautstärke-Befehle. Trage es in die `configuration.yaml` ein und starte HA neu (YAML-Plattformen werden nicht live neu geladen).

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

Der Lautstärkeregler funktioniert, zeigt aber keinen aktuellen Wert: `universal` übernimmt `volume_level` unverändert aus einer anderen Entität und erwartet 0-1, der Sensor liefert aber 0-100.

## Schnellzugriff

Der Schnellzugriff ist ein kleines Popup am Tray-Symbol mit einem Raster aus Karten und den letzten 3 Benachrichtigungen. Er schließt mit Escape oder bei Fokusverlust.

- Ein Linksklick auf das Tray-Symbol öffnet ihn. Auf der Seite Tray stellst du ein, ob ein Linksklick den Schnellzugriff oder das Dashboard (wenn aktiviert) öffnet, und den Stil des Tray-Symbols. Ein zweiter Klick bei offenem Popup schließt es und öffnet das andere.
- Die App hält ihn im Hintergrund geladen, damit er sofort öffnet. „Schnellzugriff im Hintergrund geladen halten“ auf der Seite Schnellzugriff schaltet das ab und spart Speicher.
- „Schnellzugriff verwenden“ auf derselben Seite schaltet ihn ganz ab. Ein Klick auf das Tray-Symbol öffnet dann die Einstellungen.

Unter Linux öffnen manche Tray-Implementierungen (AppIndicator) bei Linksklick das Menü und melden den Klick nie. Nutze dort den Menüeintrag „Schnellzugriff“. Er öffnet sich unten rechts auf dem Hauptmonitor.

Die Karten bearbeitest du auf der Seite Schnellzugriff („Bearbeiten“ oder Klick auf eine Karte in der Vorschau). Die Seite zeigt eine Vorschau des echten Kartenrasters mit 2 bis 6 Spalten und bis zu 24 Karten.

- Karten fügst du über die Entitätssuche hinzu. Der Typ ergibt sich aus der Domain der Entität und lässt sich ändern.
- Die Größen gehen von 1x1 bis 3x3; welche passen, hängt von Typ und Spalten ab.
- Die Reihenfolge änderst du durch Ziehen am Griff, mit hoch/runter oder mit den Pfeiltasten. Beim Ziehen nahe am oberen oder unteren Rand scrollt die Seite mit.
- Entf oder der Mülleimer-Knopf entfernt die gewählte Karte, Strg+Z macht die letzte Änderung rückgängig, und ein Knopf dupliziert die Karte.
- Änderungen gelten erst nach dem Speichern. Abbrechen fragt vorher nach, wenn es ungespeicherte gibt.

Die schaltbaren Entitäten der Karten stehen in der Suche zuerst. Einstellungen aus der Zeit vor den Karten werden beim ersten Start übernommen: Jeder Favorit wird eine 1x1-Entitätskarte.

| Kartentyp | Zeigt und tut |
|---|---|
| Entität | Symbol, Name, Zustand. Ein Klick schaltet, wenn die Domain das kann, sonst nur Anzeige. |
| Taste | Szene, Skript, Button oder Input-Button: Klick führt aus. |
| Schalter | Schalter, Input-Boolean, Ventilator oder Automation: Klick schaltet um. |
| Person | Name und Zone. Ein Klick zeigt die Entfernung nach Hause. „Entfernung zum Zuhause in der Ecke zeigen“ schreibt sie direkt auf die Karte. Eine Person, die zuhause ist, aber keine Koordinaten hat, erscheint an deiner Home-Zone. Mit „Karte auf Personenkarten zeigen“ (Seite Schnellzugriff, standardmäßig aus) öffnet ein Klick ein Popup über dem Schnellzugriff mit einer OpenStreetMap-Karte, Zone und Entfernung (Ziehen verschiebt, Mausrad oder Knöpfe zoomen, ein Knopf springt zurück zur Person; Esc oder ein Klick daneben schließt es). Die Kacheln kommen von openstreetmap.org, das deine IP-Adresse und den Kartenausschnitt sieht; sie werden 7 Tage auf der Platte zwischengespeichert. |
| Licht | Umschalten und ein Helligkeitsregler (`light.turn_on` mit `brightness_pct`) für dimmbare Lampen. |
| Rollladen | Auf, Stopp, Zu, ein Positionsregler und Schnellpositionen (Standard 20/50/100 %, pro Karte änderbar), wenn der Rollladen seine Position meldet. „Details im Popup“ öffnet dieselben Regler größer über das ⋯-Menü (ein Klick schaltet weiter um). |
| Klima | Ist- und Solltemperatur, Minus/Plus in 0,5er-Schritten, Heiz-/Kühlmodus. Mit „Details im Popup“ (für Klimaanlagen) schaltet ein Klick weiter ein/aus und das ⋯-Menü öffnet ein Popup mit großem Sollwert-Regler, allen Modi, Lüfter, Lamellen und Voreinstellung. Thermostate im Heiz-/Kühlbereich zeigen zwei Zielwerte (Min und Max). |
| Schloss | Ein Klick verriegelt; Entriegeln fragt erst nach. |
| Staubsauger | Klick startet oder pausiert; die Ebene hat Start, Pause, Stopp, zur Station und Finden. |
| Luftbefeuchter | Klick schaltet; die Ebene stellt die Ziel-Feuchte in 5-%-Schritten ein. |
| Alarmanlage | Die Ebene schaltet zuhause, abwesend, Nacht scharf oder aus. Anlagen, die einen Code verlangen, lehnt HA ab. |
| Wetter | Nur Anzeige: Zustand, Temperatur, Feuchte, Wind. |
| Assist | Öffnet das Fenster von [Assist](#assist). Hat keine Entität. Mit „Assist hinzufügen“ einfügen. |
| Platzhalter | Leere Zelle ohne Entität, um Lücken im Raster zu lassen. Mit „Platzhalter hinzufügen“ einfügen. |
| PC-Befehl | Startet eines deiner eigenen Programme von der Seite „PC-Befehle“ auf diesem PC, ohne Home Assistant. Hat keine Entität. Mit „PC-Befehl hinzufügen“ einfügen. |
| Mediaplayer | Klick wechselt Wiedergabe/Pause; das Popup zeigt Cover, Position, Titelwechsel und Lautstärke. |
| Sensor | Aktueller Wert mit Einheit und Verlaufsgrafik der letzten 1 bis 168 Stunden (Standard 24), alle 5 Minuten aus dem Verlauf von HA geladen. Ein Klick öffnet die Grafik mit Skala und Zeiten; mit der Maus siehst du Wert und Uhrzeit eines Punkts. Nur Zahlenwerte. |
| Kamera | Standbild von HA, alle 5 bis 300 Sekunden neu geladen, nur solange der Schnellzugriff offen ist. Ein Klick öffnet eine größere Ansicht, die jede Sekunde neu lädt. „Bild drehen“ dreht es um 90, 180 oder 270 Grad. „Bildausschnitt“ verschiebt den sichtbaren Teil auf der Karte, wenn das Bild nicht ganz hineinpasst, zum Beispiel bei Hochkant. Kein Videostream. |
| 3D-Drucker | Für Klipper-Drucker mit der [Moonraker-Integration](https://github.com/marcolivierarsenault/moonraker-home-assistant). Zeigt Fortschritt, Restzeit, Temperaturen und bei zwei Zeilen die Webcam (ohne Webcam die Vorschau der Datei). Ein Klick öffnet ein größeres Bild, Datei, Schicht, Düse und Bett mit Zielwerten und Knöpfe zum Pausieren, Fortsetzen und Abbrechen. Vor dem Abbrechen fragt die Karte nach. Du fügst sie mit „3D-Drucker hinzufügen“ ein, die Entitäten des Druckers findet die App selbst. Bei mehreren Druckern nimmt sie den ersten; einen anderen wählst du unter „Entität“ > „Ändern“ (irgendeine dort angebotene Entität dieses Druckers). |
| Eigene Aktion | Beschriftung, Symbol und ein Dienstaufruf `domain.service` auf einer Entität mit einem kleinen JSON-Objekt als Daten (zum Beispiel `light.turn_on` mit `{"brightness_pct": 30}`). |

Im Editor bekommt jede Karte auf Wunsch einen eigenen Namen, eines von 30 Symbolen und eine Farbe für den Zustand „an“. „Entität“ > „Ändern“ tauscht die Entität und behält das Aussehen; passt der Kartentyp nicht zur neuen Entität, gilt deren Standardtyp. X, Esc oder ein zweiter Klick auf die Karte schließt ihre Felder.

Lampen-, Rollladen- und Klimakarten können 1x1 sein: Ein Klick auf die Kachel schaltet, ein Eckknopf öffnet eine Ebene mit Helligkeit und Farbe (Regler für Farbton und Sättigung), Rollladen-Bedienung oder Zieltemperatur und Modi. Nach einem Klick zeigt die Karte sofort einen Spinner und den neuen Zustand; bestätigt HA nicht innerhalb von 6 Sekunden, wird der Klick zurückgenommen und ein Fehler angezeigt.

Sicherheit: Der Schnellzugriff sendet nur eine Karten-ID und einen Wert; Dienst, Entität und Daten kommen aus der gespeicherten Karte. Eine PC-Befehl-Karte startet nur das Programm, das auf diesem PC unter ihrer ID gespeichert ist. Jeder Dienstaufruf (auch Eigene Aktionen und Hotkeys) muss auf einer festen Liste stehen: light, switch, fan, input_boolean, automation (umschalten), lock, vacuum, humidifier, alarm_control_panel, cover, climate (Temperatur, Modus, Lüfter, Lamellen, Voreinstellung), scene, script, button, input_button, Grundfunktionen von media_player sowie `homeassistant.toggle/turn_on/turn_off`. Die Daten dürfen kein anderes Ziel nennen (`entity_id`, `device_id`, `area_id`). Kamerabilder kommen nur vom selben HA-Server (Typ und Größe werden wie bei Benachrichtigungsbildern geprüft).

„Leichter Schnellzugriff“ auf derselben Seite zeigt die Karten als kleines natives Fenster (eigenes Programm `hacd-light-panel`, keine Web-View). Die Kacheln haben dieselben Größen, Farben und Lücken wie im Web-Panel, hell oder dunkel wie das System. Ein Klick schaltet; Karten, die breit genug sind, haben Regler und Knöpfe. Symbole (Karten-Symbol, sonst Entity-Symbol, sonst Standard des Typs) kommen aus einer mitgelieferten Symbolschrift. Ist das Dashboard aktiviert, öffnet es ein Knopf im Kopf.

Das „…“ in der Ecke einer Licht-, Heizungs-, Rollladen- oder Mediaplayer-Kachel öffnet die Details im selben Fenster: Helligkeit und Farbe, Zieltemperatur mit Modus, Lüfter, Lamellen und Voreinstellung, Position mit den Schnellpositionen oder Stelle im Titel, Lautstärke und Stummschaltung. Escape oder der Pfeil führt zurück zu den Kacheln.

Sensor-Kacheln zeigen die Verlaufsgrafik, Kamera-Kacheln das Standbild und Mediaplayer-Kacheln das Cover. Ein Klick auf eine Kamera öffnet sie auf bis zu einem Viertel des Bildschirms und lädt sie jede Sekunde neu. Ein weiterer Klick zeigt sie im Vollbild; ein Klick oder Esc führt zurück. Ein Klick auf eine Person öffnet die Karte, wenn „Karte auf Personenkarten zeigen“ an ist: Ziehen verschiebt, Mausrad oder + und − zoomen. Cover aus dem Internet kommen aus der Kopie in Home Assistant. Bilder müssen JPEG, PNG oder WebP sein; bei anderen Formaten behält die Kachel ihr Symbol.

Eine Heizung mit nur einem Feld zeigt aktuelle und Zieltemperatur („20.5° › 21°“). Sie ist beim Heizen orange und beim Kühlen blau, außer die Karte hat eine eigene Farbe.

Unter den Kacheln stehen die letzten 3 Benachrichtigungen. Zeigst du mit der Maus darauf, siehst du den ganzen Text (bis 300 Zeichen). Nach einem Neustart der App ist die Liste leer.

Der leichte Schnellzugriff öffnet immer am Tray-Symbol und ist so hoch, wie deine Karten es brauchen, höchstens 640 Pixel. Mit „Größe änderbar (merkt sich die Größe)“ auf derselben Seite ziehst du an einem Rand oder einer Ecke, und er behält diese Größe bis „Größe zurücksetzen“.

„Schnellzugriff im Hintergrund geladen halten“ ist für den leichten Schnellzugriff eine eigene Einstellung und standardmäßig aus. Ist sie an, versteckt er sich nach dem ersten Mal nur und öffnet dann sofort, sein Speicher bleibt dafür belegt. Unter Linux mit Wayland startet er immer neu.

Neue Installationen nutzen den leichten Schnellzugriff. Nach einem Update von 0.4.1 oder älter bleibt der bisherige, bis du umschaltest. Der leichte braucht OpenGL 2. Kann er sein Fenster nicht öffnen, etwa in einer virtuellen Maschine ohne Grafiktreiber, öffnet die App den bisherigen und versucht es nach einem Neustart wieder mit dem leichten.

Er ist in den Installern enthalten. Beim Start aus dem Quelltext baust du ihn mit `npm run build:light-panel` und legst ihn neben die App.

## Suche

Mit `Strg+Umschalt+H` (auf der Seite Hotkeys änderbar oder abschaltbar) suchst du alle unterstützten Entitäten nach Name oder ID. Pfeiltasten wählen aus, Enter schaltet, Escape schließt. Bei leerer Suche stehen die schaltbaren Entitäten des Schnellzugriffs oben. Unter Linux funktionieren globale Hotkeys nur mit X11.

Auf der Seite Suche kannst du mit dem Entitätsfilter einzelne Entitäten ausblenden („Diese Entitäten ausblenden“) oder nur bestimmte anzeigen („Nur diese Entitäten anzeigen“). Einträge sind Entitäts-IDs (`light.desk`) oder Muster mit `*` (`light.kitchen_*`, `switch.*`); du bearbeitest sie direkt in der Liste, löschst oder fügst welche hinzu oder klickst ein Beispiel an. Die Entitäten des Schnellzugriffs werden immer angezeigt, Hotkeys sind nicht betroffen. Modus „Aus“ behält die Liste, ignoriert sie aber.

## Hotkeys

Auf der Seite „Hotkeys“ verknüpfst du eine globale Taste oder Kombination (zum Beispiel `Pause` oder `Strg+Alt+L`) mit einer Home-Assistant-Entität. Beim Drücken ruft die App über die bestehende WebSocket-Verbindung genau einen festen Dienst auf: `toggle` für Licht, Schalter, Ventilator, input_boolean, Automation und Rollladen, `media_play_pause` für media_player, `turn_on` für Szene und Skript, `press` für button und input_button. Die Entität kommt nur aus deinen Einstellungen. Bei Licht, Schalter, Ventilator und input_boolean sendet die App `turn_on` oder `turn_off` statt `toggle`, wenn der Zustand bekannt ist. So klappen auch schnelle Tastendrücke hintereinander. Einzelne Tasten und `F13`-`F24` funktionieren ohne Zusatztaste. Während du eine Taste aufnimmst, sind alle Hotkeys aus. So kannst du auch eine bereits belegte Taste drücken, etwa um zwei zu tauschen. Schlägt ein Aufruf fehl, zeigt eine kurze Benachrichtigung den Fehler.

„Hotkey für ein Ereignis“ braucht keine Entität. Die Taste sendet das Ereignis `hacd_hotkey` an Home Assistant, mit dem Namen, den du eingegeben hast, den Tasten und der Geräte-ID des PCs. Was dann passiert, legt eine Automation fest. „Beispiel“ neben dem Namen zeigt sie fertig zum Kopieren:

```yaml
triggers:
  - trigger: event
    event_type: hacd_hotkey
    event_data:
      name: Filmabend
actions:
  - action: scene.turn_on
    target:
      entity_id: scene.filmabend
```

Unter Linux funktionieren globale Hotkeys nur mit X11, nicht mit Wayland. Sonderzeichen, Umlaute sowie Y und Z klappen dort nur mit US-Tastaturbelegung.

## Assist

Ein kleines Fenster, in das du einen Satz tippst oder sprichst, zum Beispiel „Schalte das Küchenlicht aus“. Home Assistant führt ihn aus und antwortet. Du öffnest es mit „Assist fragen“ im Tray-Menü, indem du „assist“ in die Entitätensuche tippst, über eine Assist-Karte im Schnellzugriff oder per Hotkey (Seite Hotkeys, standardmäßig aus). Enter sendet, Escape schließt; Rückfragen gehören zum selben Gespräch, solange das Fenster offen ist.

Auf getippte Sätze antwortet der eingebaute Agent von Home Assistant. Er arbeitet lokal und erreicht nur Entitäten, die du für Assist freigegeben hast. Ein anderer Agent, den du für einen Sprachassistenten gewählt hast, wird hier nicht benutzt: Die Schnittstelle für Companion-Apps lässt keine Auswahl zu. Die Sprache ist auf einem deutschen System Deutsch, sonst Englisch.

Zum Sprechen klickst du im Fenster auf das Mikrofon oder legst einen Hotkey dafür fest (Seite Hotkeys, standardmäßig aus):

- Halte den Hotkey gedrückt, solange du redest, und lass ihn am Ende los. Oder drücke ihn einmal und hör am Ende einfach auf zu reden, Home Assistant erkennt die Pause. Ein zweiter Druck beendet den Satz ebenfalls. `Strg+Pause` funktioniert nur mit einmal Drücken.
- Es antwortet dein bevorzugter Sprachassistent in Home Assistant (Einstellungen → Sprachassistenten) in der dort eingestellten Sprache. Er braucht eine Spracherkennung (Speech-to-Text).
- Das Mikrofon ist nur offen, solange im Fenster „Ich höre zu …“ steht, höchstens 30 Sekunden. Die App schickt die Aufnahme an dein Home Assistant und speichert nichts. Was dort damit passiert, hängt von der Spracherkennung ab: Ein Cloud-Dienst bekommt die Aufnahme. Schließt du das Fenster, wird die Frage verworfen.
- Der Sensor „Mikrofon in Benutzung“ geht auch an, während du mit Assist sprichst.

Der Lautsprecher-Knopf neben dem Mikrofon lässt Antworten an diesem PC vorlesen, bei getippten und gesprochenen Fragen (standardmäßig aus). Die Sprache erzeugt Home Assistant: bei gesprochenen Fragen mit der Stimme deines Sprachassistenten, bei getippten mit derselben Sprachausgabe wie bei [Text vorlesen](#text-vorlesen). Klappt das nicht, steht der Fehler im Fenster. Ein weiterer Klick auf den Knopf stoppt auch das Vorlesen.

Die App nimmt das Standard-Mikrofon auf. Unter Linux braucht sie dafür `parecord` (Paket `pulseaudio-utils`) oder `arecord` (`alsa-utils`).

## Dashboard

Optional (Einstellungen, Seite „Dashboard“, standardmäßig aus): ein Fenster am Tray-Symbol, das dein Home-Assistant-Dashboard zeigt. Es ist ein eigenes kleines Fenster. Der Tray-Menüeintrag „Dashboard“ oder der Dashboard-Button im Schnellzugriff öffnet es, derselbe Klick noch einmal oder (optional) Fokusverlust blendet es aus. Ausgeblendet bleibt die Seite geladen, das erneute Öffnen geht also sofort.

- Anmeldung: die normale Anmeldeseite von Home Assistant. Setze „Angemeldet bleiben“. Die Sitzung bleibt im Webview-Profil der App.
- URL: leer öffnet die HA-Startseite. Für ein eigenes schlankes Dashboard nimm einen Pfad auf der HA-URL, zum Beispiel `/lovelace/pc`. Eine vollständige Adresse geht auch, etwa deine lokale `http://homeassistant.local:8123`, wenn HA auf die externe URL eingestellt ist. Die Einstellungsseite zeigt dann eine Warnung; nutze nur vertrauenswürdige Seiten. Hänge `?kiosk` an, zusammen mit [kiosk-mode](https://github.com/NemesisRE/kiosk-mode), um Kopfzeile und Seitenleiste von HA auszublenden.
- Sicherheit: Das Fenster hat keinen Zugriff auf diese App (kein IPC) und kann nur auf dem HA-Host und -Port navigieren. Andere Links öffnen sich im Browser.
- Ressourcen: Ausgeblendet ist die Seite pausiert (Windows: WebView2 suspendiert mit niedrigem Speicherziel; Linux: nur ausgeblendet). Nach 30 Minuten ausgeblendet wird sie ganz geschlossen und beim nächsten Öffnen neu geladen, außer „Dashboard im Hintergrund geladen halten“ ist an (öffnet schneller, braucht mehr Speicher). Die Fenstergröße wird gemerkt.
- Fensterstil: siehe „Popups verschieben und skalieren“ unten. Standardmäßig gibt es keine Titelleiste und die Größe lässt sich nicht ändern.

## Werte im Tray

Seite Tray, „Werte im Tray“: Bis zu drei Sensoren aus Home Assistant stehen als Zahl neben der Uhr, zum Beispiel die PV-Leistung oder eine Temperatur. Jeder bekommt ein eigenes Symbol, die Hintergrundfarbe wählst du selbst. Möglich sind Entitäten vom Typ `sensor`, `number` und `input_number`.

Auf ein Symbol passen etwa drei Zeichen. Die App kürzt die Zahl deshalb: Aus 21.53 wird 22, aus 4235 wird 4.2 (Tausend). Ein Strich heißt, dass es keine Zahl gibt, zum Beispiel weil der Sensor nicht verfügbar ist. Zeigst du mit der Maus auf das Symbol, siehst du Name, genauen Wert und Einheit. Ein Klick öffnet den Schnellzugriff.

Windows 11 versteckt neue Symbole zuerst hinter dem Pfeil in der Taskleiste. Zieh sie einmal heraus. Unter Linux zeigen viele Desktops keinen Hinweistext, und ein Klick öffnet das Tray-Menü.

## Tray-Menü

Seite Tray, „Tray-Menü“: Haken weg blendet einen Eintrag im Rechtsklick-Menü aus, die Pfeile verschieben ihn. „Einstellungen“ lässt sich nicht ausblenden, damit du immer zurück in die App kommst. „Standard wiederherstellen“ holt alle Einträge in der ursprünglichen Reihenfolge zurück. Die Änderung gilt sofort.

## Popups verschieben und skalieren

Einstellungen, Seiten „Schnellzugriff“ und „Dashboard“, Abschnitt „Fenster“: Schnellzugriff und Dashboard öffnen sich am Tray-Symbol. Auf manchen Desktops (zum Beispiel Ubuntu mit der Leiste oben) ist das die falsche Stelle, deshalb hat jedes Fenster zwei Optionen, beide standardmäßig aus:

- Verschiebbar: Der Schnellzugriff wird an der Kopfzeile gezogen, das Dashboard bekommt eine normale Titelleiste. Die letzte Position wird gemerkt und statt der Tray-Position genutzt. Liegt sie auf keinem angeschlossenen Monitor mehr, gilt wieder die Tray-Position.
- Größe änderbar: Das Fenster lässt sich an den Rändern skalieren, die letzte Größe wird gemerkt (die Größenfelder des Dashboards folgen ihr).

„Position und Größe zurücksetzen“ vergisst beides und schließt das Fenster; es öffnet sich wieder an der Standardstelle. Popups schließen (Schnellzugriff) oder verbergen sich (Dashboard, wenn „Dashboard ausblenden, wenn es den Fokus verliert“ an ist) weiterhin bei Fokusverlust; Ziehen an Titelleiste oder Kopfzeile behält den Fokus.

## Sprache

Seite Allgemein, „Sprache“: Systemsprache (Standard), Deutsch oder English. Die Fenster wechseln sofort, das Tray-Menü nach einem Neustart der App.

## Sicherung

Seite Info: „Sicherung speichern“ schreibt alle Einstellungen, Karten, Hotkeys und eigenen Befehle in eine Datei im Download-Ordner. „Aus Datei wiederherstellen“ prüft die Datei, listet die Programme, PC-Befehle und Serveradressen auf, die dazukämen, fragt nach und startet die App neu. Bringt die Datei eine andere Home-Assistant-Adresse mit, vergisst die App das gespeicherte Token und du meldest dich neu an. Eine Datei, deren Benachrichtigungston auf einer Netzwerkfreigabe liegt, wird abgelehnt.

Nicht in der Datei: der Token von Home Assistant, die Webhook-ID und die Geräte-ID. Die Verbindung des PCs bleibt beim Wiederherstellen, wie sie ist. Auf einem neuen PC erst verbinden, dann wiederherstellen. Auch der Autostart ist nicht dabei, er ist ein Eintrag des Betriebssystems.

## Alle Einstellungen zurücksetzen

Seite Info, „Alle Einstellungen zurücksetzen“ (mit Rückfrage): setzt jede Einstellung auf den Standard zurück, startet die App neu und zeigt wieder die Einrichtung. Die Home-Assistant-Adressen, deine WLAN-Namen für zuhause, der Gerätename und die Registrierung (Token, Webhook-ID, Geräte-ID) bleiben erhalten, das Gerät wird also nicht doppelt angelegt. Der Autostart-Eintrag des Betriebssystems bleibt unberührt.
