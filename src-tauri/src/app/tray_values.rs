//! Extra tray icons that show a sensor value. They sit next to the app icon and share its menu.

use super::util::{lock, require_main};
use super::{AppState, flyout};
use crate::ha::entities::Entity;
use crate::tray_value::{self, MAX_VALUES, TrayValue};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WebviewWindow};

/// What each icon shows now (text, color, tooltip), so an unchanged value costs nothing.
static SHOWN: Mutex<[Option<[String; 3]>; MAX_VALUES]> = Mutex::new([None, None, None]);

/// Brings the icons in line with the settings and the entity store.
pub fn refresh(app: &AppHandle) {
    let handle = app.clone();
    // The tray belongs to the main thread; there the calls also run one after another.
    let queued = app.run_on_main_thread(move || {
        let values = lock(&handle.state::<AppState>().settings)
            .tray_values
            .clone();
        for i in 0..MAX_VALUES {
            if let Err(e) = show(&handle, i, values.get(i)) {
                log::warn!("tray value {}: {e}", i + 1);
            }
        }
    });
    if let Err(e) = queued {
        log::warn!("tray values: {e}");
    }
}

fn show(app: &AppHandle, i: usize, value: Option<&TrayValue>) -> tauri::Result<()> {
    let id = format!("value-{i}");
    let shown = &mut lock(&SHOWN)[i];
    let Some(value) = value else {
        if shown.take().is_some() {
            app.remove_tray_by_id(&id);
        }
        return Ok(());
    };
    let entity = app.state::<AppState>().link.entity(&value.entity_id);
    let state = entity.as_ref().map_or("", |e| e.state.as_str());
    let next = [
        tray_value::short(state),
        value.color.clone(),
        tooltip(value, entity.as_ref()),
    ];
    if shown.as_ref() == Some(&next) {
        return Ok(());
    }
    let same_icon = shown.as_ref().is_some_and(|s| s[..2] == next[..2]);
    let scale = app.primary_monitor()?.map_or(1.0, |m| m.scale_factor());
    let size = crate::os::tray_icon_px(scale);
    let icon = || Image::new_owned(tray_value::render(&next[0], &next[1], size), size, size);
    match app.tray_by_id(&id) {
        Some(tray) => {
            if !same_icon {
                tray.set_icon(Some(icon()))?;
            }
            tray.set_tooltip(Some(&next[2]))?;
        }
        None => {
            // Menu clicks reach the handler of the app icon: Tauri sends them to all of them.
            TrayIconBuilder::with_id(id)
                .menu(&app.state::<AppState>().tray.menu)
                .show_menu_on_left_click(false)
                .icon(icon())
                .tooltip(&next[2])
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        position,
                        rect,
                        ..
                    } = event
                    {
                        flyout::toggle_async(tray.app_handle(), Some((position, rect)));
                    }
                })
                .build(app)?;
        }
    }
    *shown = Some(next);
    Ok(())
}

fn tooltip(value: &TrayValue, entity: Option<&Entity>) -> String {
    let Some(e) = entity else {
        return format!("{}\n-", value.entity_id);
    };
    let unit = e.attrs.get("unit_of_measurement").and_then(|u| u.as_str());
    format!("{}\n{} {}", e.name, e.state, unit.unwrap_or_default())
        .trim_end()
        .into()
}

#[tauri::command]
pub fn get_tray_values(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Vec<TrayValue>, String> {
    require_main(&window)?;
    Ok(lock(&state.settings).tray_values.clone())
}

/// Entities with a number, for the picker.
#[tauri::command]
pub fn get_tray_value_entities(
    window: WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Vec<Entity>, String> {
    require_main(&window)?;
    let mut entities = state.link.entities();
    entities.retain(|e| {
        tray_value::is_candidate(&e.entity_id)
            && (e.attrs.contains_key("unit_of_measurement") || e.state.parse::<f64>().is_ok())
    });
    Ok(entities)
}

#[tauri::command]
pub fn set_tray_values(
    window: WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    values: Vec<TrayValue>,
) -> Result<(), String> {
    require_main(&window)?;
    tray_value::check(&values)?;
    {
        let mut s = lock(&state.settings);
        s.tray_values = values;
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    refresh(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tooltip_has_the_exact_value_and_unit() {
        let value = TrayValue {
            entity_id: "sensor.pv".into(),
            color: "#03669c".into(),
        };
        assert_eq!(tooltip(&value, None), "sensor.pv\n-");
        let mut store = crate::ha::entities::Entities::default();
        store.apply(&json!({"a": {"sensor.pv": {"s": "4235.4",
            "a": {"friendly_name": "PV", "unit_of_measurement": "W"}}}}));
        let e = store.get("sensor.pv");
        assert_eq!(tooltip(&value, e.as_ref()), "PV\n4235.4 W");
    }
}
