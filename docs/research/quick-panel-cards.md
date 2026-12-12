# Quick panel: cards and grid (design draft, not built)

Today the panel shows favorites as toggle tiles (`favorites: Vec<String>`, max 12, only entities with a toggle service). This draft extends that to typed cards on a configurable grid, in the spirit of Home Assistant's sections dashboards.

## Data model

Replace the flat list by a layout, migrated from `favorites` on first start (old field stays readable, never renamed):

```json
"panel_layout": {
  "columns": 4,
  "cards": [
    { "id": "c1", "type": "entity", "entity": "light.desk", "col": 0, "row": 0, "w": 1, "h": 1 },
    { "id": "c2", "type": "light", "entity": "light.desk", "w": 2, "h": 1 }
  ]
}
```

- `columns` 2 to 6 (default 3 like today). A card has a span (`w` columns, `h` rows, 1 to 3). Order in the array is the placement order (CSS grid auto-flow); `col`/`row` only if free placement is wanted later.
- Unknown `type` is ignored when loading, so older versions survive a newer settings file.
- Cap on cards (about 24) keeps the panel cheap; the panel is a small popup, not a dashboard.

## Card types

| Type | Shows | Actions (service, from `ha/entities.rs`) | Size |
|---|---|---|---|
| entity | icon, name, state | toggle if supported, else display only | 1x1 |
| button | name, press | `button.press`, `input_button.press`, `script.turn_on`, `scene.turn_on` | 1x1 |
| switch | name, on/off | `homeassistant.toggle` | 1x1 |
| light | name, on/off, brightness slider | `light.turn_on` with `brightness_pct`, toggle | 2x1 |
| cover | name, position, up/stop/down | `cover.open_cover`, `stop_cover`, `close_cover`, `set_cover_position` | 2x1 |
| climate | current and target temperature, plus/minus, mode | `climate.set_temperature`, `set_hvac_mode` | 2x2 |
| person | name, home or away, picture | display only | 1x1 |
| camera | still image, refresh every N seconds | fetch `entity_picture` through the HA origin (same rules as notification images, no stream) | 2x2 |
| custom | label, icon, one service call (domain.service, entity, data) | allowlisted service domains only | 1x1 |

All cards read the existing entity subscription (`entities-changed`), so no extra polling. Camera is the exception: a still image over HTTPS from the HA origin with the bearer token, reloaded on an interval and only while the panel is open.

## Safety

- `custom` and every service call go through one Rust command that checks the domain against an allowlist (light, switch, cover, climate, scene, script, button, input_*, media_player, ...), never a free-form shell or arbitrary service. Same spirit as the PC command allowlist.
- Camera fetches reuse the image rules in `ha/client.rs` (HA origin only, mime allowlist, size cap).

## Editing the grid

Inside the settings window (not in the popup): a preview of the panel with a column count selector, cards as draggable tiles (reorder by drag, size menu 1x1, 2x1, 2x2), "add card" opening the entity picker (the search the app already has) and a card type chooser filtered by domain. This mirrors the section view of HA dashboards without a full editor.

## Build order

1. Layout setting plus migration from `favorites`, grid with column count and spans, `entity` card only (no behavior change).
2. `button`, `switch`, `person` (small).
3. `light` and `cover` (new service calls with data).
4. `climate`, `custom`.
5. `camera`.
6. Drag and drop editing.
