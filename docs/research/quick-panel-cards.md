# Quick panel: cards and grid (built, drag and drop still open)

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

1. Done: layout setting plus migration from `favorites`, grid with column count and spans, `entity` card (`src-tauri/src/panel/`, `src/lib/cards/PanelGrid.svelte`).
2. Done: `button`, `switch`, `person` (`TileCard.svelte`).
3. Done: `light` and `cover` (`panel/actions.rs`, `LightCard.svelte`, `CoverCard.svelte`).
4. Done: `climate`, `custom`.
5. Done: `camera`.
6. Done: drag and drop in the settings editor (`src/lib/PanelEditor.svelte`, next to the up/down buttons).

## As built (differences from the draft)

- `favorites` is derived: the toggleable entities of the cards, rewritten on every save and on load. Only a file without `panel_layout` reads `favorites` as the source (migration into 1x1 `entity` cards, 3 columns).
- The UI never sends a service. `panel_action` gets a card id, an action name and one value; Rust looks the card up and builds the call (`panel/actions.rs`). The allowlist is `ha/services.rs`; `ServiceRequest::new` is the only constructor, so hotkeys and the overlay use it too.
- Camera: the path is built from the entity id (`/api/camera_proxy/<entity_id>`, bearer token, `HaClient::fetch_image` with external hosts off) instead of the `entity_picture` attribute, which carries a rotating `?token=` and is an HA-supplied string.
- Entity attributes kept for the cards (HA core names): `brightness` (0-255), `supported_color_modes`, `current_position`, `temperature`, `current_temperature`, `hvac_modes`, `min_temp`, `max_temp`.
- Light, cover and climate cards may be 1x1 (`CardShell.svelte`): the whole tile is the main button (light/cover `toggle`, climate `on`/`off` = `climate.turn_on`/`turn_off`, which HA core maps to a default mode). A corner button opens a layer over the card (closes on a second click, Esc, click outside) with brightness, colour (hue 0-360 and saturation 0-100 sliders, no native colour dialog because it steals focus and hides the popup), cover controls or the climate stepper and mode chips.
- Colour goes through the card action `color` with value `[hue, sat]`; Rust validates the ranges and builds `light.turn_on` with `hs_color`. The layer shows colour only if `supported_color_modes` has hs, xy, rgb, rgbw or rgbww, brightness for any mode but `onoff`. Extra attributes kept: `hs_color`, `rgb_color`, `target_temp_step`, `hvac_action`.
- Climate accent: `hvac_action` heating or state `heat` uses `--heat`, cooling or `cool` uses `--cool` (theme.css), off is muted. The stepper step is at least 0.5 because the service snaps to half degrees.
- No `col`/`row` free placement; order in the array is the placement order.
