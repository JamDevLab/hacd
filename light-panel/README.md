# hacd-light-panel

First version of the light quick panel: a native egui window (no web view) that runs as its own process.

- stdin: one JSON line per panel state, `{"columns":3,"cards":[{"id":"light.desk","title":"Desk","state":"on","on":true}]}`. The newest line replaces the old one.
- stdout: `{"toggle":"<card id>"}` when a card is clicked.
- `--demo` shows sample cards without a main app. Closes on Escape or focus loss.

The main app starts it from the tray (option "Light quick panel"); installers ship it next to the app (`npm run build:light-panel` for a source checkout). The HA token never reaches this process; the app would send ready-made card state and run the toggle itself.

```bash
cd light-panel && cargo test && cargo run -- --demo
```
