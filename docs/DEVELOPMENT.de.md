# Entwicklung

[English](DEVELOPMENT.md) · **Deutsch**

Voraussetzungen: Rust (stable), Node 20+, unter Linux die [Tauri-Voraussetzungen](https://v2.tauri.app/start/prerequisites/) und ein laufender Secret Service (z. B. gnome-keyring).

```bash
npm ci
npm run tauri dev                                   # App starten
cd src-tauri && cargo test                          # Unit-Tests
docker compose -f dev/ha/docker-compose.yml up -d   # lokales Test-Home-Assistant auf 127.0.0.1:8123
HA_TEST_URL=http://127.0.0.1:8123 HA_TEST_TOKEN=... cargo test -- --ignored   # Integrationstest
```

## Windows-Installer unter Linux (Cross-Kompilierung)

Nötig sind `clang`, `lld`, `llvm` und `nsis` (apt), `rustup target add x86_64-pc-windows-msvc` und
`cargo install --root .tools/cargo cargo-xwin`. Der erste Build lädt das Windows-SDK nach `.tools/xwin-cache`.

```bash
npm run build:windows   # -> src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe
```

## Linux: Schlüsselbund einrichten

Minimale und headless Linux-Umgebungen (zum Beispiel Container) haben standardmäßig keinen entsperrten Schlüsselbund. Einmal pro Sitzung:

```bash
sudo apt install gnome-keyring          # einmalig
gnome-keyring-daemon --start --components=secrets
python3 dev/create-keyring.py       # nur, wenn noch kein Standard-Schlüsselbund existiert (zeigt einen Passwortdialog)
```

## Prüfungen vor einem Pull Request

```bash
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
cd .. && npm run check
```

Für Code, der nur unter Windows läuft, prüfe das Windows-Ziel von Linux aus: `cd src-tauri && cargo xwin clippy --target x86_64-pc-windows-msvc -- -D warnings` (cargo-xwin wie oben installiert).

## Projektstruktur

- `src-tauri/src/ha/`: HA-Protokoll (Registrierung, Webhook-Payloads, WebSocket). Keine Tauri-Importe, getestet mit Fixtures und einem Mock-Server.
- `src-tauri/src/os/`: ein Trait pro Fähigkeit des Betriebssystems, `cfg`-abhängige Implementierungen und ein Mock.
- `src-tauri/src/panel/`: Layout des Schnellzugriffs (Karten, Prüfung, Migration) und die Kartenaktionen, die zu Dienstaufrufen werden. Ohne Seiteneffekte.
- `src-tauri/src/sensors/`: macht aus `os`-Werten HA-Sensor-Payloads.
- `src-tauri/src/actions/`: erlaubte PC-Befehle, die HA auslösen darf.
- `src-tauri/src/app/`: Tauri-Anbindung (Tray, Fenster, IPC-Befehle, Einstellungen, Verbindung).
- `src/`: Svelte-Oberfläche. Sie zeigt nur an, die Logik liegt in Rust.
- `dev/ha/`: docker compose für ein Test-Home-Assistant auf `127.0.0.1`.
- `docs/research/`: Notizen zum HA-Protokoll und zu ähnlichen Projekten.

## Release

1. Erhöhe die Version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` und `custom_components/hacd/manifest.json` und verschiebe `[Unreleased]` in beiden Changelogs unter die neue Version.
2. Committe `Release X.Y.Z` und setze den Tag `vX.Y.Z`. Der Push des Tags startet `.github/workflows/release.yml`. Der Workflow prüft, dass der Tag zu allen drei Versionen passt, führt die Tests aus, baut die Installer, signiert sie für den Updater und veröffentlicht das Release mit `SHA256SUMS.txt` und `latest.json`.

Einmalige Einrichtung der Update-Signatur:

1. `npm run tauri signer generate -- -w ~/.tauri/hacd.key`. Bewahre den privaten Schlüssel außerhalb des Repositorys auf.
2. Trage den ausgegebenen öffentlichen Schlüssel in `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` ein (statt des Platzhalters). Der Release-Workflow bricht ab, solange dort der Platzhalter steht.
3. Lege die Repository-Secrets `TAURI_SIGNING_PRIVATE_KEY` und `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` an.

Der Release-Workflow schaltet `bundle.createUpdaterArtifacts` selbst ein, lokale Builds brauchen also keinen Schlüssel.

### winget

winget installiert aus der öffentlichen Liste [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). Jede Version kommt dort per Pull Request hinein, mit drei kleinen YAML-Dateien: Download-Adresse, Prüfsumme und Beschreibung. Der Installer selbst bleibt bei den GitHub-Releases.

1. Lade nach dem Release dessen `SHA256SUMS.txt` herunter und starte `node tools/winget-manifest.mjs X.Y.Z SHA256SUMS.txt .tools/winget`. Das Skript gibt den Ordner mit den drei Dateien aus.
2. Prüfe sie unter Windows mit `winget validate <ordner>`. Für eine Testinstallation einmal als Administrator `winget settings --enable LocalManifestFiles` ausführen, danach `winget install --manifest <ordner>`.
3. Forke `microsoft/winget-pkgs`, kopiere den Ordner `manifests` hinein und öffne einen Pull Request, einen je Version. Beim ersten Mal bittet dich ein Bot von Microsoft, die Vereinbarung für Beitragende (CLA) anzunehmen. Automatische Prüfungen scannen und installieren das Paket. Der Installer ist nicht signiert, ein Fehlalarm eines Virenscanners kann es also aufhalten.
4. Nach dem Merge funktioniert `winget install JamDevLab.HACompanionDesktop`.

## Screenshots und Social Preview

`node tools/make-screenshots.mjs` erzeugt die README-Screenshots mit Demo-Daten (Vite-Dev-Server, headless Chrome, gemockte Tauri-API) in `docs/screenshots/{en,de}/` (Einstellungen, Schnellzugriff, Seite Schnellzugriff, Suche, Dashboard, Toast). `light-panel.png` ist eine Aufnahme des Fensters vom leichten Schnellzugriff (`hacd-light-panel --demo`) und kommt nicht aus dem Skript. Passe die `DEMO`-Daten oben im Skript an, wenn Seiten neue Befehle aufrufen. `node tools/make-social.mjs` baut daraus `docs/social-preview.png`. Liegt Chrome nicht an einem Standardort, setze `CHROME`.

`node tools/third-party-notices.mjs` erneuert die Crate-Tabelle in `THIRD-PARTY-NOTICES.md`. Starte es, wenn sich Abhängigkeiten der App oder des leichten Schnellzugriffs ändern.
