# Changelog

[English](CHANGELOG.md) · **Deutsch**

Alle wichtigen Änderungen stehen hier. Das Format folgt [Keep a Changelog](https://keepachangelog.com/de/1.1.0/), die Versionsnummern folgen [Semantic Versioning](https://semver.org/lang/de/).

## [Unreleased]

## [0.5.1] - 2027-01-01

### Hinzugefügt

- Sensoren: Regeln für den Titel des aktiven Fensters (Windows). Du gibst einen Text wie „Zoom“ ein, und Home Assistant bekommt an oder aus. Der Titel wird auf dem PC geprüft und nicht gesendet.

### Geändert

- **Prüfe deine Automationen:** Der Sensor „Aktives Fenster“ sendet jetzt nur noch das Programm, zum Beispiel `firefox.exe`, und nicht mehr den Fenstertitel. Der Titel hat den eigenen Sensor „Titel des aktiven Fensters“, der nach dem Update aus ist. Nutzt eine Automation den Titel, schalte diesen Sensor ein oder lege eine Titel-Regel an. Bereits gesendete Titel bleiben im Verlauf von Home Assistant.
- Verbindung: Die zweite Adresse steht unten auf der Seite und ist eingeklappt. Ist eine eingetragen, zeigt die Titelzeile die gerade benutzte Adresse.

### Behoben

- PC-Befehle: Die Grenze von einer Ausführung pro 5 Sekunden ließ sich mit einer wechselnden `id` im Befehl umgehen. Nur deine eigenen Programme werden jetzt pro ID begrenzt.
- „Alle Einstellungen zurücksetzen“ löschte deine WLAN-Namen für zuhause, behielt aber die Adresse. Die App hätte ihr Token damit wieder in jedem WLAN an eine `http://`-Adresse geschickt. Die Namen bleiben jetzt erhalten.
- Ließ sich die Einstellungsdatei nicht schreiben, konnte ein PC-Befehl oder die Option für externe Bilder eingeschaltet bleiben, obwohl die Einstellungen „aus“ zeigten.
- Bilder von anderen Servern in Benachrichtigungen: Weitere Schreibweisen lokaler Adressen sind gesperrt, zum Beispiel `[::ffff:192.168.1.1]`.
- Linux (.deb): Der leichte Schnellzugriff war installiert, wurde aber nicht gefunden. Stattdessen öffnete sich der Web-Schnellzugriff.
- Linux (.deb): „Installieren und neu starten“ schlug fehl, weil der App das AppImage angeboten wurde. Das klappt ab dem Update auf 0.5.1.
- Linux: `<` und `&` in Benachrichtigungen erscheinen auch auf Desktops mit Markup-Unterstützung als Text.
- Die WLAN-Sensoren behielten nach dem Trennen das letzte Netz und Signal. Jetzt werden sie „nicht verfügbar“.
- Skript-Sensoren: Nach einer Änderung läuft das Programm sofort. Vorher konnte der alte Wert stehen bleiben, bis das alte Intervall abgelaufen war.
- Integration: Befehle erreichen den richtigen PC, auch wenn du ihn umbenennst oder zwei Geräte gleich heißen.
- Windows: Der WLAN-Name wird in jeder Anzeigesprache gelesen. Bisher ging das nur auf Englisch und Deutsch, in anderen Sprachen schützten die WLAN-Namen für zuhause das Token nicht.
- Sind WLAN-Namen für zuhause eingetragen, senden die Browser-Anmeldung und ein Dashboard mit eigener `http://`-Adresse in fremden WLANs nichts mehr. Das gilt auch über ein VPN.
- Beim Wiederherstellen einer Sicherung nennt die App auch neue PC-Befehle und Serveradressen, bisher nur Programme. Bei einer neuen Home-Assistant-Adresse vergisst sie das gespeicherte Token. Sicherungen mit einem Ton auf einer Netzwerkfreigabe werden abgelehnt.
- „Trennen“ löscht auch das Token einer älteren Installation, das beim nächsten Start zurückkommen konnte.
- Herunterfahren und Neustart brechen ab, wenn das Fenster mit dem Abbrechen-Knopf verloren geht, du die Verbindung trennst oder den Befehl während des Countdowns ausschaltest.
- Viele Benachrichtigungen, Töne oder Bilder auf einmal füllen nicht mehr den Speicher. Antworten vom Server haben eine Größengrenze. Höchstens 32 Benachrichtigungen und 16 Befehle laufen gleichzeitig, der Rest wird verworfen.
- Bilder von anderen Servern: Namen, die auf eine lokale Adresse führen, sind gesperrt, ebenso Tailscale-Adressen (`100.64.0.0/10`). Mit einem Proxy auf einer lokalen Adresse laden diese Bilder nicht mehr.
- Die Browser-Anmeldung hängt nicht mehr, wenn ein anderes Programm eine Verbindung zu ihrem lokalen Port offen hält.
- Integration: Der Lautstärkeregler zeigt die echte Lautstärke, wenn der Sensor „Lautstärke“ eingeschaltet ist.
- Integration: Die PC-Liste zeigt, welcher Benutzer ein Gerät registriert hat.
- Linux: `zbus` und `zvariant` sind wegen RUSTSEC-2026-0724, RUSTSEC-2026-0740, RUSTSEC-2026-0741 und RUSTSEC-2026-0752 aktualisiert.

## [0.5.0] - 2026-12-25

### Hinzugefügt

- Leichter Schnellzugriff: Das „…“ auf einer Licht-, Heizungs-, Rollladen- oder Mediaplayer-Kachel öffnet die Details (Helligkeit und Farbe, Zieltemperatur und Modi, Position, Lautstärke und Stelle im Titel).
- Leichter Schnellzugriff: Die letzten 3 Benachrichtigungen stehen unter den Kacheln.
- Leichter Schnellzugriff: Verlaufsgrafik auf Sensor-Kacheln, Kamerabild, Cover, Profilbilder und die Personenkarte.
- Kamera-Karten: Das Bild lässt sich um 90, 180 oder 270 Grad drehen.
- Leichter Schnellzugriff: Eine Kamera öffnet sich auf bis zu einem Viertel des Bildschirms und nach einem weiteren Klick im Vollbild.
- Leichter Schnellzugriff: Die Größe lässt sich ändern und wird gemerkt, und er kann im Hintergrund geladen bleiben (standardmäßig aus).
- Sensor-Karten: Ein Klick öffnet die Verlaufsgrafik mit Skala und Zeiten, und mit der Maus siehst du Wert und Uhrzeit eines Punkts (in beiden Schnellzugriffen).
- Personenkarten: die Entfernung nach Hause in der Ecke (Option der Karte).
- Kamera-Karten: Du wählst, welchen Teil des Bildes die Karte zeigt, zum Beispiel bei einer Kamera im Hochformat.
- Hotkeys können das Ereignis `hacd_hotkey` an Home Assistant senden, statt eine Entität zu schalten. „Beispiel“ zeigt die passende Automation.
- PC-Befehl `command_brightness` stellt die Bildschirmhelligkeit ein: Laptop-Bildschirme unter Windows und Linux, externe Monitore unter Windows, wenn sie DDC/CI können. Mit der Integration ist es ein Regler.
- Zweite Adresse für Home Assistant (Seite Verbindung), zum Beispiel die externe für einen Laptop. Die App nutzt sie, solange die erste nicht antwortet. Nutzt die erste `http://`, kannst du sie auf deine WLANs zuhause beschränken.
- Karte „3D-Drucker“ für Klipper-Drucker mit der Moonraker-Integration: Fortschritt, Restzeit, Temperaturen, Webcam und Knöpfe zum Pausieren, Fortsetzen und Abbrechen.
- Sensoren für gekoppelte Bluetooth-Geräte (verbunden oder nicht, Windows und Linux) und für offene Fenster eines Programms (Windows).

### Geändert

- Neue Installationen nutzen den leichten Schnellzugriff. Nach einem Update bleibt dein bisheriger; umschalten kannst du unter Schnellzugriff > „Leichter Schnellzugriff“.
- Kann der leichte Schnellzugriff sein Fenster nicht öffnen (kein OpenGL 2, etwa in manchen virtuellen Maschinen), öffnet die App stattdessen den als Web-View.
- Leichter Schnellzugriff: Namen sind halbfett, und der Text nutzt die Systemschrift von Windows 11.
- Leichter Schnellzugriff: Eine Heizung mit nur einem Feld zeigt aktuelle und Zieltemperatur mit größeren Knöpfen und ist beim Heizen orange, beim Kühlen blau.
- Das Einstellungsfenster öffnet sich größer und merkt sich seine Größe. Die Seiten zeigen ihre Bereiche nebeneinander, und beim Bearbeiten des Schnellzugriffs stehen die Optionen der gewählten Karte neben der Vorschau.
- Lange Erklärungen in den Einstellungen stehen hinter einem „?“.
- PC-Befehle: „Beispiel“ zeigt nur noch das YAML zum jeweiligen Befehl.

### Behoben

- Der Sensor „Monitor an“ konnte unter Windows nicht verfügbar sein, weil die App ihn las, bevor Windows den Zustand gemeldet hatte.
- Personenkarten zeigen eine Person, die ohne Koordinaten zuhause ist, an der Home-Zone. Ist die Karte aus oder fehlt der Standort, steht das jetzt dort.
- Mediaplayer-Karten zeigen Cover aus dem Internet (aus der Kopie in Home Assistant).
- Die Personen-Landkarte blieb in einem großen Schnellzugriff leer. Kartenkacheln, die nicht geladen wurden, fordert die App erneut an.
- Skript-Sensoren und eigene Programme: Ein Programm, das ein anderes im Hintergrund weiterlaufen lässt, blockiert die App nicht mehr, und Ausgaben mit Zeichen aus einer alten Windows-Codepage gehen nicht mehr verloren.
- Dashboard: Eine vollständige Adresse auf Home Assistant wechselt jetzt auch auf die zweite Adresse.
- Schnellzugriff: Wählst du für eine Kamera- oder Sensor-Karte eine andere Entität oder für den Verlauf eine andere Stundenzahl, siehst du sofort das neue Bild oder den neuen Verlauf.
- Kamerabilder und Verläufe verschwinden nicht mehr, wenn ein einzelnes Nachladen fehlschlägt.
- Mediaplayer-Karten laden das Cover neu, wenn es erst nach dem Titel ankommt, und zeigen nicht mehr das Cover des vorherigen Titels.
- Integration: Der Mediaplayer zeigt keine alte Lautstärke mehr, wenn der PC keine meldet.

## [0.4.1] - 2026-12-23

### Hinzugefügt

- Assist: sprechen statt tippen. Halte einen Hotkey gedrückt, solange du redest, oder klicke im Assist-Fenster auf das Mikrofon. Es antwortet dein bevorzugter Sprachassistent in Home Assistant, und die App kann die Antwort vorlesen. Aus, bis du einen Hotkey festlegst oder auf das Mikrofon klickst.
- Werte im Tray: bis zu drei Sensoren aus Home Assistant als Zahl, jeder mit eigenem Symbol und eigener Farbe.
- PC-Befehl `command_monitor_on` weckt die Bildschirme (Windows), und der Sensor „Monitor an“ zeigt, ob ein Bildschirm an ist. Der Sensor ist standardmäßig aus.
- Sensoren für weitere Laufwerke, Netzwerkadapter und laufende Programme und Windows-Dienste, bis zu 10 je Art.
- Windows-Sensoren für ausstehende Updates, einen nötigen Neustart und Druckaufträge. Standardmäßig aus.
- PC-Befehle `command_audio_input` (Standard-Mikrofon) und `command_app_volume` (Lautstärke eines einzelnen Programms). Mit der Integration ist das Mikrofon eine Auswahl-Entität.
- Schnellzugriff-Karte „PC-Befehl“: startet eines deiner eigenen Programme auf diesem PC, ohne Home Assistant.
- GPU-Auslastung für AMD und Intel unter Windows (experimentell, ohne Temperatur).
- Integration: Button, der den PC über das Netzwerk einschaltet (Wake-on-LAN). Dafür meldet die App die MAC-Adresse des PCs an Home Assistant.
- Fertige Beispiele für Skript-Sensoren unter Linux, etwa ausstehende Updates oder der Status eines Dienstes.
- Knopf „Testen“ für Skript-Sensoren: startet das Programm einmal und zeigt den Wert oder den Fehler.
- Die Einrichtung beim ersten Start fragt, welche Funktionen du nutzen willst.

### Geändert

- „Alle Einstellungen zurücksetzen“ zeigt nach dem Neustart wieder die Einrichtung.
- Seite Sensoren: Selbst hinzugefügte Laufwerke, Adapter, Programme, Dienste und Skript-Sensoren zeigen ihren aktuellen Wert.
- Seite Verbindung: Du schaltest zwischen Anmeldung per Browser und per Token um und siehst nur die Felder dafür. Die aktuelle Verbindung steht oben.

### Behoben

- Windows: Der Startmenü-Eintrag heißt jetzt „HA Companion Desktop (hacd)“. Die Suche findet ihn damit auch über „hacd“.
- Entitätsauswahl: Lange Namen und Entitäts-IDs werden umbrochen und laufen nicht mehr ineinander.
- Hotkeys: Mehrere schnelle Tastendrücke hintereinander schalten jetzt jedes Mal um. Bisher verwarf die App Drücke innerhalb einer halben Sekunde, und Home Assistant rechnete beim zweiten Umschalten mit dem alten Zustand, bis das Gerät geantwortet hatte.
- Skript-Sensoren: Wer einen neuen Sensor direkt nach dem Speichern umbenennt, bekommt keine zweite Entität in Home Assistant mehr.
- Hotkeys: Strg+Pause funktioniert unter Windows. Während du eine Taste aufnimmst, sind alle Hotkeys aus. So lässt sich auch eine bereits belegte Taste aufnehmen.
- Hotkeys unter Windows: Tasten wie `#`, `ü` oder `-` und die vertauschten Y und Z funktionieren auf deutschen und anderen Tastaturen ohne US-Belegung. Die Seite zeigt das Zeichen, das auf der Taste steht.
- Linux: „Mikrofon in Benutzung“ funktioniert jetzt auch mit Bluetooth-Headsets (braucht `pactl`).
- Windows: „Mikrofon in Benutzung“ und „Kamera in Benutzung“ konnten während eines Anrufs aus bleiben, zum Beispiel in Discord. Die App fragt Windows jetzt direkt, ob ein Eingabegerät aufnimmt oder eine Kamera läuft. Die Registry nutzt sie nur noch, wenn Windows nicht antwortet.

## [0.4.0] - 2026-12-22

### Hinzugefügt

- Optionale Home-Assistant-Integration (`custom_components/hacd`, per HACS installierbar): Buttons, Mediaplayer, Lautstärke, Stumm, Wachhalten und Audioausgabe als Entitäten am Gerät des PCs. Sie sendet dieselben `command_*`-Nachrichten wie bisher; die App führt weiterhin nur aus, was du eingeschaltet hast. Siehe [Integration](docs/INTEGRATION.de.md).
- Diagnose-Sensor `hacd_capabilities`: die eingeschalteten Befehle und die Audioausgänge, gelesen von der Integration.
- Der Mediaplayer der Integration spielt Audiodateien von Home Assistant und gesprochenen Text (TTS), mit Medienbrowser.
- Benachrichtigungs-Aktionen mit Textfeld (`REPLY` oder `behavior: textInput`); der Text kommt als `reply_text` zurück.
- Option „Home Assistant melden, ob dieser PC zuhause ist“: füllt den `device_tracker` des PCs. Standardmäßig aus, ohne Koordinaten.
- PC-Befehl `command_tts`: liest am PC einen Text vor. Die Sprache erzeugt Home Assistant, die Integration ist nicht nötig.
- Assist: Satz in ein kleines Fenster tippen (Tray-Menü, „assist“ in der Suche, eine Karte im Schnellzugriff oder Hotkey), Home Assistant führt ihn aus und antwortet.
- Einrichtung beim ersten Start: drei kurze Schritte mit einem Beispiel des Schnellzugriffs zum Ausprobieren.
- Tray-Menü: Einträge lassen sich ausblenden und verschieben (Seite Tray). Einstellungen bleibt immer.
- Suchfeld auf den Seiten Sensoren und PC-Befehle; es findet auch Namen wie `command_tts`. „Nur eingeschaltete“ blendet den Rest aus.
- Sicherung der Einstellungen: in eine Datei speichern und wiederherstellen. Token und Geräte-ID sind nicht dabei.
- Integration: Binärsensor „Online“, und die Sensoren des PCs werden nicht verfügbar, wenn der PC weg ist, auch nach einem Absturz oder im Standby.
- Platzhalter-Karte: eine leere Zelle für Lücken im Raster des Schnellzugriffs.
- Experimenteller „Leichter Schnellzugriff“: ein kleines natives Fenster (eigenes Programm `hacd-light-panel`, in den Installern enthalten) statt des Web-View-Panels. Er hat Raster, Kartengrößen, Farben und Symbole des Web-Panels, Knöpfe und Regler für die gängigen Kartentypen, ein helles und ein dunkles Design und einen Knopf für das Dashboard.
- Befehle `command_keep_awake` und `command_allow_sleep` halten den PC wach (Windows `SetThreadExecutionState`, Linux `systemd-inhibit`). Standardmäßig aus.
- Befehl `command_audio_output` schaltet die Standard-Audioausgabe per Gerätename um (Windows Core Audio, Linux `pactl`). Standardmäßig aus.
- Sensor „Vollbild-App“ (Windows, standardmäßig aus).
- Ein Stopp-Knopf neben dem Soundtest, ein Schalter, der den Schnellzugriff abschaltet, und Knöpfe für Log-Ordner, Fehlermeldung und Funktionswunsch (Seite Info).
- Sendet Home Assistant einen abgeschalteten Befehl, erscheint einmal pro Befehl ein Hinweis.

### Geändert

- Der im Hintergrund geladene Schnellzugriff wird 10 Sekunden nach dem Schließen pausiert (Windows: WebView2 suspendiert) und braucht so weniger Speicher und keine CPU.
- Editor des Schnellzugriffs: Ein Klick auf eine Karte in der Vorschau öffnet sie, Karten lassen sich duplizieren, Pfeiltasten und Entf funktionieren, ungespeicherte Änderungen werden angezeigt und Abbrechen fragt vorher nach. Ein Mülltonnen-Symbol entfernt eine Karte, und die Knöpfe haben Tooltips.
- Editor des Schnellzugriffs: Die Entität einer Karte lässt sich ändern, die Felder haben sichtbare Beschriftungen, Platzhalter sind markiert, und die Felder schließen mit dem X, Esc oder einem zweiten Klick auf die Karte. Ein anderer Kartentyp behält Größe, Symbol und Farbe.
- Beim Beenden der App und beim Herunterfahren des PCs werden ihre Sensoren in Home Assistant „nicht verfügbar“, statt den letzten Wert zu behalten.

### Behoben

- Einstellungen: Änderungen auf Seiten mit Speichern-Knopf (Hotkeys, eigene Programme, Skript-Sensoren, Dashboard, Editor des Schnellzugriffs) gehen nicht mehr stillschweigend verloren. Beim Seitenwechsel und beim Schließen des Fensters wird gefragt, ob sie gespeichert oder verworfen werden sollen.
- Im Editor des Schnellzugriffs reagierte nur der obere Teil einer Karte auf Klicks und Ziehen.
- Nach einem Neustart von Home Assistant blieben Benachrichtigungen, Befehle und Schnellzugriff aus, bis die App neu gestartet wurde, wenn Home Assistant schon antwortete, bevor sein Mobile-App-Teil bereit war.
- Bei kurzem Sensor-Intervall wurden langsame Messungen für ein Aufwachen aus dem Standby gehalten und alle Werte erneut gesendet.
- Eine unlesbare Einstellungsdatei bleibt als `.bak` erhalten, bevor Standardwerte gelten, und Einstellungen liegen sicher auf der Platte, bevor sie die alte Datei ersetzen.
- Schließt man die Herunterfahr-Benachrichtigung mit ×, wird der Befehl jetzt abgebrochen statt offen zu bleiben.
- „Alle Sensorwerte erneut senden“ sendet auch die langsamen Sensoren, und ein Neuverbinden beendet die alte Push-Kanal-Aufgabe.

## [0.3.4] - 2026-12-13

### Geändert

- Die Personen-Karte zeigt das Home-Assistant-Bild der Person statt des Symbols (außer die Karte hat ein eigenes Symbol).
- Die Symbolauswahl im Editor des Schnellzugriffs sieht wie ein Knopf aus, mit „Ändern“ und einem Pfeil. Der Knopf für das Standardsymbol belegt die ganze Zeile, und das Personen-Symbol lässt sich wählen (um es statt des Bildes zu zeigen).
- Die Setup-Datei des Windows-Installers hat das App-Symbol.

## [0.3.3] - 2026-12-13

### Hinzugefügt

- Option „Schnellzugriff im Hintergrund geladen halten“ (standardmäßig an): öffnet sofort. Aus braucht die ruhende App etwa 50 MB statt 200 MB und mehr, und der Schnellzugriff öffnet in 1 bis 2 Sekunden.

## [0.3.2] - 2026-12-13

### Geändert

- Ruhespeicher: Das Toast-Fenster entsteht nur noch, solange ein Toast angezeigt wird. Eine reine Tray-App hält kein WebView.

### Behoben

- Toasts des eigenen Benachrichtigungsfensters stapeln sich wieder, und das Fenster wird bei Benachrichtigungen mit Bild größer, statt zu scrollen.

## [0.3.1] - 2026-12-13

### Geändert

- Die Dashboard-URL darf eine andere Adresse als die Home-Assistant-URL sein (zum Beispiel deine lokale, während HA auf die externe URL eingestellt ist). Die Einstellungsseite zeigt nur eine Warnung.

### Behoben

- Anmeldung per Browser: Ein zweiter Versuch scheiterte, weil Home Assistant einen schon benutzten Namen für ein Langzeit-Token ablehnt. Jede Anmeldung nutzt jetzt einen neuen Namen, und eine Fehlermeldung zeigt den Grund von Home Assistant.
- Anmeldung per Browser: Eine hängende oder fehlerhafte lokale Verbindung beendet die Anmeldung nicht mehr.

### Sicherheit

- `set_check_updates_on_start` prüft, dass der Aufruf aus dem Einstellungsfenster kommt.
- Die Abfrage der externen IP begrenzt die gelesenen Bytes, auch ohne `Content-Length`-Header.
- Der Signierschlüssel für Updates steht nur dem Build-Schritt des Release-Workflows zur Verfügung.

## [0.3.0] - 2026-12-13

### Hinzugefügt

- Jede Karte kann ein eigenes Symbol und eine Farbe für den Zustand „an“ haben. Die Symbolauswahl zeigt die Symbole und nimmt jedes Home-Assistant-Symbol (Material Design) per Namen oder das von HA gesetzte Entity-Symbol.
- Neue Kartentypen: Schloss (fragt vor dem Entriegeln), Staubsauger, Luftbefeuchter, Alarmanlage (zuhause, abwesend, Nacht, aus; ohne Code-Eingabe), Wetter (Anzeige) und Mediaplayer (Cover, Wiedergabe/Pause, Titel wechseln, Position und Lautstärke im Popup).
- Sensor-Karte mit Verlaufsgrafik der letzten 1 bis 168 Stunden (aus dem Verlauf von HA) für `sensor` und `input_number`.
- „Im Netzwerk suchen“ auf der Verbindungsseite findet Home Assistant per mDNS.
- „Per Browser anmelden“ auf der Verbindungsseite: Anmeldung auf der Seite von Home Assistant statt ein Token einzufügen.
- Neue Sensoren (standardmäßig aus): WLAN-Name und Signalstärke, Latenz zu Home Assistant, externe IP-Adresse.
- Skript-Sensoren: eigene Programme nach Zeitplan starten und ihre Ausgabe (Zahl, Text oder JSON mit Attributen) als Sensor senden.

## [0.2.0] - 2026-12-12

### Hinzugefügt

- Eine Spracheinstellung (System, Deutsch, English) auf der Seite Allgemein. Sie steuert auch das Tray-Menü (nach einem Neustart).

- Personenkarten können eine Karte in einem Popup über dem Schnellzugriff öffnen (OpenStreetMap-Kacheln; Ziehen verschiebt, Mausrad oder Knöpfe zoomen). Standardmäßig aus; der Kachelserver sieht deine IP-Adresse und den Kartenausschnitt. Die Karte folgt der Person und zeigt, wann HA sie zuletzt aktualisiert hat.
- Popups sind jetzt eine Karte in der Mitte des Schnellzugriffs mit Rand, der Schnellzugriff bleibt ringsum sichtbar. Der Editor arbeitet jetzt direkt an der Kartenvorschau: Karte anklicken zum Bearbeiten, ziehen zum Umsortieren, rückgängig per Knopf oder Strg+Z. Jede Karte kann einen eigenen Namen haben (leer: Name aus Home Assistant). Kamerakarten öffnen ein größeres, aktualisiertes Bild.
- Klima- und Rollladenkarten mit Details: Ein Klick schaltet wie bisher, das ⋯-Menü öffnet das Popup. Das Kamera-Popup lädt jede Sekunde neu.
- Klima-Bereichsmodus (`target_temp_low`/`high`) mit zwei Reglern. Die Schnellpositionen der Rollläden sind pro Karte änderbar (Standard 20/50/100 %), die Ebene zeigt die Prozent.
- Rollladenkarten: Schnellpositionen 20/50/100 %, Positionsbalken auf der Kachel, korrigiertes Layout der Ebene und optional ein Popup. Die Personenkarte zeigt das HA-Bild als Marker und den GPS-Genauigkeitskreis.
- Das Tray-Menü folgt der Systemsprache (Deutsch oder Englisch). Die Fußzeile der Einstellungen zeigt nur die Version.
- Klimakarten haben die Option „Details im Popup“ für Klimaanlagen: großer Sollwert-Regler, alle Modi, Lüfter, Lamellen und Voreinstellung. Die Heizung behält die kleine Ebene.

## [0.1.1] - 2026-12-12

### Hinzugefügt

- Die Seite Schnellzugriff zeigt eine Vorschau des echten Kartenrasters; die Seite scrollt beim Ziehen einer Karte nahe am Rand mit.
- Personenkarten zeigen per Klick ihre Entfernung zu Hause.
- Eigene Seiten Schnellzugriff, Tray und Dashboard in den Einstellungen; neue Option „Dashboard im Hintergrund geladen halten“ (öffnet schneller, braucht mehr Speicher).
- Seite Info: „Alle Einstellungen zurücksetzen“ mit Rückfrage; behält Verbindung und Registrierung, startet danach neu.
- PC-Befehle: Das Beispiel-Fenster hat Reiter je Befehlsgruppe (Basis, Lautstärke und Medien, URL öffnen, eigenes Programm, Sound abspielen).
- Seite Suche: Die Musterliste ist direkt bearbeitbar, Beispielmuster lassen sich per Klick hinzufügen, kurze Erklärung zu `*`.
- Der Schnellzugriff ist standardmäßig größer (460 x 640 px).
- Der zweite Tray-Klick tauscht die Popups in beide Richtungen: Ist das Dashboard das Linksklick-Ziel, schließt er das Dashboard und öffnet den Schnellzugriff.
- Karten im Schnellzugriff: neue Schalter-Karten sind 2 breit, Kamera-Karten 3 x 2; die Größen 3x1 und 3x2 sind wählbar.
- Benachrichtigungston: Systemton, stumm oder eine eigene Sounddatei (wav, mp3, ogg, flac; mit Test-Knopf) unter Benachrichtigungen.
- Systemtöne für Benachrichtigungen lassen sich wie in der ntfy-App per Name wählen, mit Test-Knopf.
- Sensoren > Erweitert: das Aktualisierungsintervall (normal und schnell) lässt sich ändern.
- Karten im Schnellzugriff zeigen nach dem Klick einen Spinner und sofort den neuen Zustand; ohne Bestätigung von HA nach 6 s wird der Klick zurückgenommen und ein Fehler gezeigt.
- Der Entity-Filter auf der Suchseite schlägt beim Tippen Entities vor (nach Name oder Entity-ID).
- Sensor „Audio läuft“ (standardmäßig aus): ob auf dem Standardausgang Ton abgespielt wird.
- Sensor „VPN aktiv“ (standardmäßig aus): eine VPN-artige Netzwerkschnittstelle existiert (nach Namen beurteilt).
- Sensorseite: Laufwerk für den Platten-Sensor und Schnittstelle für die Netzwerkraten wählbar (Standard: Systemlaufwerk, alle Schnittstellen summiert).
- Trennen-Button auf der Verbindungsseite: beendet das Senden und vergisst das Zugriffstoken; das Gerät bleibt in HA registriert, ein erneutes Verbinden erzeugt kein Duplikat.
- Argumente eigener PC-Befehle dürfen Leerzeichen enthalten, wenn sie in doppelten Anführungszeichen stehen.
- PC-Befehle `command_play_sound` und `command_stop_sound`: HA kann eine Sounddatei (wav, mp3, ogg, flac) von seinem eigenen Server am PC abspielen (standardmäßig aus).
- Dezente Animationen: Popups blenden ein, Buttons und Karten reagieren auf Klicks und Zustandswechsel, Verbindungspunkte pulsieren. Aus, wenn das System reduzierte Bewegung verlangt.
- Editor für den Schnellzugriff: Karten lassen sich am Griff ziehen und neu ordnen (die Pfeil-Buttons bleiben).
- Bei Verbindungsproblemen (Sensoren oder Push-Kanal) erscheint eine Benachrichtigung mit dem Fehler; abschaltbar unter Allgemein. Das Tray-Menü wird bei langen Fehlertexten nicht mehr extrem breit, den vollen Text zeigt der Tooltip.
- Schnellzugriff und Dashboard lassen sich optional verschieben und in der Größe ändern (Seite Tray, standardmäßig aus). Position und Größe werden gemerkt, mit Zurücksetzen-Knopf.
- Suche: optionaler Entitätsfilter (gelistete Entitäten ausblenden oder nur diese anzeigen, IDs oder Muster mit `*`).
- Der Schnellzugriff zeigt Karten verschiedener Typen auf einem Raster mit 2 bis 6 Spalten (bis zu 24 Karten, Größen bis 3x3): Entität, Taste, Schalter, Person, Licht (Helligkeitsregler), Rollladen (auf, stopp, zu, Position), Klima (Solltemperatur und Modus), Kamera (Standbild, alle 5 bis 300 Sekunden neu geladen, solange der Schnellzugriff offen ist) und Eigene Aktion (ein erlaubter Dienstaufruf). Bearbeiten auf der Seite Schnellzugriff: Typ, Größe, Reihenfolge, Spalten.
- Jeder Dienstaufruf der App läuft jetzt durch eine Positivliste aus Domains und Diensten. Eigene Aktionen können nichts anderes aufrufen und kein Ziel wählen.
- Die Favoritenliste folgt jetzt den Karten des Schnellzugriffs (deren schaltbare Entitäten) und wird beim ersten Start in einfache 1x1-Entitätskarten übernommen.
- Schnellzugriff: Licht-, Rollo- und Klima-Karten gibt es auch in 1x1. Ein Klick auf die Kachel schaltet; ein Eck-Button öffnet eine Ebene mit Helligkeit, Farbauswahl (Regler für Farbton und Sättigung, ohne System-Dialog), Rollo-Steuerung oder Zieltemperatur und Modi. Klima-Karten sehen jetzt besser aus und zeigen den Zustand farbig.

### Geändert

- Sensorseite: Laufwerk- und Schnittstellenauswahl stehen direkt in der Sensorzeile.
- Der Editor des Schnellzugriffs und seine Fensteroptionen sind von Übersicht und Tray auf die neue Seite Schnellzugriff gewandert; „Favoriten“ kommt in den Einstellungen nicht mehr vor.
- Seite PC-Befehle: kürzere Bezeichnungen und saubereres Zeilenlayout.
- Seite Suche: Die Bereichsauswahl entfällt (der Entitätsfilter ersetzt sie); gespeicherte Bereiche gelten weiter.
- Ein zweiter Klick auf das Tray-Symbol bei offenem Schnellzugriff schließt ihn und öffnet das Dashboard (falls aktiviert).
- Das Dashboard-Fenster lässt sich nur noch skalieren, wenn „Größe änderbar“ an ist.
- Die Lizenz ist jetzt Apache-2.0 (vorher AGPL-3.0-or-later). Die Beitragsvereinbarung (CLA) entfällt; Beiträge werden unter Apache-2.0, Abschnitt 5, angenommen. Version 0.1.0 bleibt unter der AGPL.

### Behoben

- Große Home-Assistant-Installationen legen den Push-Kanal nicht mehr lahm: Das WebSocket-Limit liegt bei 16 MiB.
- Eine beschädigte Einstellungsdatei wird nach `settings.json.bak` kopiert, statt unbemerkt mit Standardwerten überschrieben zu werden.
- Doppelklicks auf das Tray-Symbol oder den Hotkey öffnen ein Popup-Fenster nicht mehr zweimal.
- Der Zähler der PC-Befehle in der Übersicht zeigt die richtige Gesamtzahl, und Einstellungsseiten zeigen nach einem Seitenwechsel die aktuellen Werte.
- Das Anhaken eines eingebauten PC-Befehls klappt auch, wenn eine eigene Befehlszeile noch unfertig ist.
- Toast-Benachrichtigungen bleiben auf dem Bildschirm, auch wenn mehrere Bilder haben, und ihre Timer und Inhalte werden korrekt geleert.
- Windows: Der Befehl Ruhezustand versetzt den PC in den Standby statt in den Ruhezustand (Hibernate).
- Linux: Sperrstatus und Abmelden funktionieren auch ohne `XDG_SESSION_ID`; die Wiedergabe versteht Player mit vorzeichenloser Titellänge; die Leerlaufzeit klappt auch unter KDE.
- Die Sensorliste öffnet schneller und startet nicht bei jedem Besuch `nvidia-smi`; der Kamera- und Mikrofon-Scan läuft nur, wenn einer der beiden Sensoren an ist.

### Sicherheit

- Die API- und WebSocket-Clients vertrauen jetzt dem Zertifikatsspeicher des Betriebssystems, damit ein Zertifikat aus einer lokalen CA funktioniert.
- `settings.json` wird unter Linux mit Modus 0600 geschrieben; die Home-Assistant-URL darf keinen Benutzernamen und kein Passwort mehr enthalten.
- Die von Home Assistant gelieferte Webhook-ID wird geprüft, bevor sie in einem Anfragepfad landet.
- Verbindung, Befehls-Allowlist, Update-Installation, Hotkeys, Autostart und externe Bilder lassen sich nur noch im Einstellungsfenster ändern.
- Die CI prüft die Rust- und npm-Abhängigkeiten auf bekannte Schwachstellen.
- Einstellungen, Favoriten, Suche und Tray-Änderungen kommen nur noch vom Einstellungsfenster; die gespeicherte Webhook-ID wird beim Start geprüft; Bild-URLs mit Zugangsdaten werden abgelehnt; externe Benachrichtigungsbilder dürfen nicht auf diesen PC oder das lokale Netz zeigen; Bilder laden, ohne andere Benachrichtigungen aufzuhalten; IDs und Programme eigener Befehle werden von Leerzeichen befreit; Home-Assistant-URLs mit `?` oder `#` werden abgelehnt.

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

[Unreleased]: https://github.com/JamDevLab/hacd/compare/v0.5.1...HEAD
[0.5.1]: https://github.com/JamDevLab/hacd/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/JamDevLab/hacd/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/JamDevLab/hacd/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/JamDevLab/hacd/compare/v0.3.4...v0.4.0
[0.3.4]: https://github.com/JamDevLab/hacd/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/JamDevLab/hacd/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/JamDevLab/hacd/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/JamDevLab/hacd/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/JamDevLab/hacd/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/JamDevLab/hacd/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/JamDevLab/hacd/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/JamDevLab/hacd/releases/tag/v0.1.0
