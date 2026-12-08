# Contributing / Mitwirken

**English** · [Deutsch](#deutsch)

## English

Thanks for helping out! For larger changes, please open an issue first so we can agree on the idea.

### Development

- Requirements and build commands: see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).
- Keep it small: please don't add libraries unless there is a strong reason.
- Run `cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check` and `npm run check` before opening a pull request. Core logic gets a unit test.
- UI strings: all texts live in `src/lib/i18n.ts` (English and German).
- If your change affects the look, update the screenshots (see docs/DEVELOPMENT.md).
- Add changes to `CHANGELOG.md` (English) and `CHANGELOG.de.md` (German).

### License

Contributions are accepted under the Apache License 2.0, as described in section 5 of the [LICENSE](LICENSE). If you used AI tools, please say so in the pull request.

## Deutsch

Danke, dass du mithelfen möchtest! Bitte öffne bei größeren Änderungen zuerst ein Issue, damit wir die Idee abstimmen können.

### Entwicklung

- Voraussetzungen und Build-Befehle: siehe [docs/DEVELOPMENT.de.md](docs/DEVELOPMENT.de.md).
- Klein halten: bitte keine Bibliotheken hinzufügen, außer es gibt einen guten Grund.
- Vor dem Pull Request `cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check` und `npm run check` ausführen. Kernlogik bekommt einen Unit-Test.
- Oberflächentexte: alle Texte stehen in `src/lib/i18n.ts` (Englisch und Deutsch).
- Wenn sich das Aussehen ändert, die Screenshots neu erzeugen (siehe docs/DEVELOPMENT.de.md).
- Änderungen in `CHANGELOG.md` (Englisch) und `CHANGELOG.de.md` (Deutsch) eintragen.

### Lizenz

Beiträge werden unter der Apache License 2.0 angenommen, wie in Abschnitt 5 der [LICENSE](LICENSE) beschrieben. Wenn du KI-Werkzeuge genutzt hast, gib das bitte im Pull Request an.
