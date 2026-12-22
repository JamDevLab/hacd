//! Entries of the tray menu: which are shown and in what order (user's choice).

use super::AppState;
use super::util::{lock, require_main};
use crate::os::locale::is_german;
use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{App, AppHandle, State, Wry};

/// The way back into the settings, so it can be moved but never hidden.
const LOCKED: &str = "open";

/// Default order: id, English label, German label.
const ENTRIES: [(&str, &str, &str); 7] = [
    ("open", "Settings", "Einstellungen"),
    ("panel", "Quick panel", "Schnellzugriff"),
    ("dashboard", "Dashboard", "Dashboard"),
    ("search", "Search entities", "Entitäten suchen"),
    ("assist", "Ask Assist", "Assist fragen"),
    ("restart", "Restart", "Neu starten"),
    ("quit", "Quit", "Beenden"),
];

/// The id stays a string, so an entry of a newer version does not make the settings unreadable.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrayEntry {
    pub id: String,
    pub on: bool,
}

/// Every known entry exactly once: unknown and repeated ones go, missing ones are added at the end.
fn complete(saved: &[TrayEntry]) -> Vec<TrayEntry> {
    let mut all: Vec<TrayEntry> = Vec::new();
    let defaults = ENTRIES.map(|(id, ..)| TrayEntry {
        id: id.into(),
        on: true,
    });
    for e in saved.iter().chain(&defaults) {
        let known = defaults.iter().any(|d| d.id == e.id);
        if known && all.iter().all(|a| a.id != e.id) {
            all.push(TrayEntry {
                on: e.on || e.id == LOCKED,
                ..e.clone()
            });
        }
    }
    all
}

fn label(id: &str) -> &'static str {
    let entry = ENTRIES.iter().find(|(known, ..)| *known == id);
    entry.map_or("", |(_, en, de)| if is_german() { de } else { en })
}

/// Restart and quit act on the app itself; a line separates them from the entries that open something.
fn ends_app(id: &str) -> bool {
    ["restart", "quit"].contains(&id)
}

/// The live menu. Status line and dashboard entry are kept, because their text and state change.
pub struct TrayMenu {
    pub menu: Menu<Wry>,
    status: MenuItem<Wry>,
    dashboard: MenuItem<Wry>,
}

impl TrayMenu {
    pub fn new(app: &App, dashboard_on: bool, entries: &[TrayEntry]) -> tauri::Result<Self> {
        let status = if is_german() {
            "Nicht verbunden"
        } else {
            "Not connected"
        };
        let item = |id: &str, text: &str, on| MenuItem::with_id(app, id, text, on, None::<&str>);
        let this = Self {
            menu: Menu::new(app)?,
            status: item("status", status, false)?,
            dashboard: item("dashboard", label("dashboard"), dashboard_on)?,
        };
        this.fill(app.handle(), entries)?;
        Ok(this)
    }

    pub fn set_status(&self, text: &str) {
        let _ = self.status.set_text(text);
    }

    /// The dashboard entry is greyed out while the dashboard is off.
    pub fn enable_dashboard(&self, on: bool) {
        let _ = self.dashboard.set_enabled(on);
    }

    fn fill(&self, app: &AppHandle, entries: &[TrayEntry]) -> tauri::Result<()> {
        for old in self.menu.items()? {
            self.menu.remove(&old)?;
        }
        self.menu.append(&self.status)?;
        self.menu.append(&PredefinedMenuItem::separator(app)?)?;
        let shown: Vec<_> = complete(entries).into_iter().filter(|e| e.on).collect();
        for (i, e) in shown.iter().enumerate() {
            if i > 0 && ends_app(&e.id) != ends_app(&shown[i - 1].id) {
                self.menu.append(&PredefinedMenuItem::separator(app)?)?;
            }
            if e.id == "dashboard" {
                self.menu.append(&self.dashboard)?;
            } else {
                let item = MenuItem::with_id(app, &e.id, label(&e.id), true, None::<&str>)?;
                self.menu.append(&item)?;
            }
        }
        Ok(())
    }
}

/// One row of the editor on the tray page.
#[derive(Serialize)]
pub struct EntryView {
    #[serde(flatten)]
    entry: TrayEntry,
    label: &'static str,
    locked: bool,
}

fn view(entries: &[TrayEntry]) -> Vec<EntryView> {
    let row = |entry: TrayEntry| EntryView {
        label: label(&entry.id),
        locked: entry.id == LOCKED,
        entry,
    };
    complete(entries).into_iter().map(row).collect()
}

#[tauri::command]
pub fn get_tray_menu(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<Vec<EntryView>, String> {
    require_main(&window)?;
    Ok(view(&lock(&state.settings).tray_menu))
}

/// Saves the menu and shows it at once. An empty list restores the default.
#[tauri::command]
pub fn set_tray_menu(
    window: tauri::WebviewWindow,
    app: AppHandle,
    state: State<'_, AppState>,
    entries: Vec<TrayEntry>,
) -> Result<Vec<EntryView>, String> {
    require_main(&window)?;
    let entries = if entries.is_empty() {
        entries
    } else {
        complete(&entries)
    };
    {
        let mut s = lock(&state.settings);
        s.tray_menu = entries.clone();
        s.save(&state.settings_path)
            .map_err(|e| format!("could not save settings: {e}"))?;
    }
    state.tray.fill(&app, &entries).map_err(|e| e.to_string())?;
    Ok(view(&entries))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, on: bool) -> TrayEntry {
        TrayEntry { id: id.into(), on }
    }

    #[test]
    fn default_shows_everything_in_the_fixed_order() {
        let all = complete(&[]);
        assert!(all.iter().all(|e| e.on));
        let ids: Vec<_> = all.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ENTRIES.map(|(id, ..)| id));
    }

    #[test]
    fn settings_entry_can_move_but_not_be_hidden() {
        let all = complete(&[entry("quit", false), entry("open", false)]);
        assert_eq!(all[..2], [entry("quit", false), entry("open", true)]);
        assert_eq!(all.len(), ENTRIES.len());
    }

    #[test]
    fn unknown_and_repeated_entries_are_dropped() {
        let all = complete(&[
            entry("future", true),
            entry("search", false),
            entry("search", true),
        ]);
        assert_eq!(all[0], entry("search", false));
        assert_eq!(all.len(), ENTRIES.len());
    }
}
