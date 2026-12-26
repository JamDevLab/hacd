//! Non-secret settings, stored as JSON in the app config dir. Add fields with
//! `#[serde(default)]`, never rename (see CLAUDE.md "Must not break").

use super::tray_menu::TrayEntry;
use crate::actions::{CustomAction, EnabledCommands};
use crate::ha::entity_filter::FilterMode;
use crate::panel::PanelLayout;
use crate::sensors::SensorToggles;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where pushed notifications appear.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStyle {
    /// OS notification center; falls back to `Window` where none is available.
    #[default]
    System,
    /// Our own toast window.
    Window,
}

/// What a left click on the tray icon opens.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TrayClick {
    #[default]
    Panel,
    Dashboard,
}

/// UI language: follow the system, or force German or English.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    Auto,
    De,
    En,
}

impl Language {
    /// For `os::locale::set_german`.
    pub fn german(self) -> Option<bool> {
        match self {
            Language::Auto => None,
            Language::De => Some(true),
            Language::En => Some(false),
        }
    }
}

/// Tray icon look: the blue app icon or a white glyph for dark taskbars.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TrayIconStyle {
    #[default]
    Color,
    White,
}

/// Optional move and resize behaviour of a tray popup, with what was remembered.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PopupStyle {
    #[serde(default)]
    pub movable: bool,
    #[serde(default)]
    pub resizable: bool,
    /// Last outer position in physical pixels.
    #[serde(default)]
    pub pos: Option<(i32, i32)>,
    /// Last inner size in logical pixels (quick panel only; the dashboard uses `dashboard_size`).
    #[serde(default)]
    pub size: Option<(u32, u32)>,
}

/// A global key (combination) that calls one fixed service on an HA entity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Hotkey {
    /// Accelerator in the format of `tauri-plugin-global-shortcut`, e.g. `Pause` or `Ctrl+Alt+KeyL`.
    pub keys: String,
    pub entity_id: String,
    /// Fires the event `hacd_hotkey` with this name instead of switching `entity_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
}

/// Inner size of the settings window in logical pixels.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct MainWindow {
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    #[serde(default)]
    pub ha_url: String,
    /// Another address of the same HA, used while `ha_url` does not answer; empty = none.
    #[serde(default)]
    pub ha_url_second: String,
    #[serde(default)]
    pub device_name: String,
    /// Generated once per install; HA dedupes the device on it.
    #[serde(default)]
    pub device_id: String,
    #[serde(default)]
    pub notification_style: NotificationStyle,
    /// Built-in PC commands HA may trigger. All off by default.
    #[serde(default)]
    pub commands: EnabledCommands,
    /// Programs HA may start by id (`command_run`).
    #[serde(default)]
    pub custom_commands: Vec<CustomAction>,
    #[serde(default)]
    pub hotkeys: Vec<Hotkey>,
    /// Derived from `panel_layout` (its toggleable entities) for the overview and the search
    /// overlay. Only read as the source once, to migrate a pre-cards file.
    #[serde(default)]
    pub favorites: Vec<String>,
    /// Cards of the quick panel; `None` only in a file written before cards existed.
    #[serde(default)]
    pub panel_layout: Option<PanelLayout>,
    /// Domains the search overlay lists; empty = all supported domains. Favorites always show.
    #[serde(default)]
    pub search_domains: Vec<String>,
    /// Entity filter of the search overlay (hide or only these); favorites always show.
    #[serde(default)]
    pub search_filter_mode: FilterMode,
    /// Entity ids or `*` patterns for `search_filter_mode`.
    #[serde(default)]
    pub search_filter_entities: Vec<String>,
    /// Opens the search overlay; empty = off.
    #[serde(default = "default_overlay_hotkey")]
    pub overlay_hotkey: String,
    /// Opens the Assist box; empty = off.
    #[serde(default)]
    pub assist_hotkey: String,
    /// Talks to Assist: hold it, or press it once; empty = off.
    #[serde(default)]
    pub voice_hotkey: String,
    /// Have HA speak the answers of Assist.
    #[serde(default)]
    pub assist_speak: bool,
    /// The tray dashboard window; never created while off.
    #[serde(default)]
    pub dashboard_enabled: bool,
    /// Empty = the HA URL. Relative (`/lovelace/pc`, `?kiosk`) or absolute on the HA origin.
    #[serde(default)]
    pub dashboard_url: String,
    /// Logical pixels; `None` = default size.
    #[serde(default)]
    pub dashboard_size: Option<(u32, u32)>,
    #[serde(default = "default_true")]
    pub dashboard_hide_on_blur: bool,
    /// Keep the hidden dashboard window alive instead of destroying it after a while.
    #[serde(default)]
    pub dashboard_keep_loaded: bool,
    /// Keep the hidden quick panel loaded: opens at once, but the web view stays in memory.
    #[serde(default = "default_true")]
    pub flyout_keep_loaded: bool,
    /// Off: tray clicks open the settings instead and no quick panel window is ever built.
    #[serde(default = "default_true")]
    pub flyout_enabled: bool,
    /// Use the light native panel (`hacd-light-panel`) instead of the web view panel, when it is installed.
    #[serde(default)]
    pub flyout_light: bool,
    /// The same for the light panel, which stays hidden after it was opened once.
    #[serde(default)]
    pub flyout_light_keep_loaded: bool,
    /// Person cards show a map (tiles from openstreetmap.org); off because the tile server sees the area.
    #[serde(default)]
    pub person_map: bool,
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub flyout_style: PopupStyle,
    #[serde(default)]
    pub dashboard_style: PopupStyle,
    #[serde(default)]
    pub tray_click: TrayClick,
    #[serde(default)]
    pub tray_icon: TrayIconStyle,
    /// Order and visibility of the tray menu; empty = default.
    #[serde(default)]
    pub tray_menu: Vec<TrayEntry>,
    /// Extra tray icons that show a sensor value.
    #[serde(default)]
    pub tray_values: Vec<crate::tray_value::TrayValue>,
    /// Which sensors are sent; the first three are on by default, all others off.
    #[serde(default)]
    pub sensors: SensorToggles,
    /// Notification images from other hosts than HA; off = only images served by HA itself.
    #[serde(default)]
    pub allow_external_images: bool,
    /// One background update check per start.
    #[serde(default = "default_true")]
    pub check_updates_on_start: bool,
    /// A system notification when sensors or the push channel stop working.
    #[serde(default = "default_true")]
    pub notify_connection_errors: bool,
    /// `default`, `silent` or `file:<path to an audio file>`; see `os::sound::Choice`.
    #[serde(default = "default_sound")]
    pub notification_sound: String,
    /// Mount point of the disk sensor; empty = the system drive.
    #[serde(default)]
    pub disk_mount: String,
    /// Interface of the network rate sensors; empty = all non-loopback interfaces summed.
    #[serde(default)]
    pub network_interface: String,
    /// More drives, interfaces and programs; see `sensors::extra`.
    #[serde(default)]
    pub extra_sensors: crate::sensors::extra::ExtraSensors,
    /// Seconds between sensor rounds (all sensors).
    #[serde(default = "default_sensor_interval")]
    pub sensor_interval_secs: u32,
    /// Programs whose output becomes sensors; see `sensors::script`.
    #[serde(default)]
    pub script_sensors: Vec<crate::sensors::script::ScriptSensor>,
    /// Seconds between rounds while a fast sensor (camera, microphone, now playing, audio) is on.
    #[serde(default = "default_fast_interval")]
    pub sensor_fast_interval_secs: u32,
    /// Show the setup steps although a connection exists; set by "Reset all settings".
    #[serde(default)]
    pub setup_again: bool,
    /// Remembered when the settings window closes.
    #[serde(default)]
    pub main_window: Option<MainWindow>,
    /// Report home/away to the device_tracker of this PC; see `sensors::home`.
    #[serde(default)]
    pub report_location: bool,
    /// Wi-Fi names that count as home; empty = only the address of HA decides.
    #[serde(default)]
    pub home_wifi: Vec<String>,
}

pub const SENSOR_INTERVAL_RANGE: std::ops::RangeInclusive<u32> = 10..=3600;
pub const FAST_INTERVAL_RANGE: std::ops::RangeInclusive<u32> = 2..=60;

fn default_sensor_interval() -> u32 {
    30
}

fn default_fast_interval() -> u32 {
    5
}

fn default_sound() -> String {
    "default".into()
}

fn default_true() -> bool {
    true
}

fn default_overlay_hotkey() -> String {
    "Ctrl+Shift+KeyH".into()
}

impl Default for Settings {
    /// Same as an empty settings file, so fresh installs get the serde defaults too.
    fn default() -> Self {
        serde_json::from_str("{}").expect("all settings fields have defaults")
    }
}

impl Settings {
    /// Hotkeys that open a window: search, Assist, speaking to Assist.
    pub fn popup_keys(&self) -> [&str; 3] {
        [
            &self.overlay_hotkey,
            &self.assist_hotkey,
            &self.voice_hotkey,
        ]
    }

    pub fn path(config_dir: &Path) -> PathBuf {
        config_dir.join("settings.json")
    }

    /// For a new install and "Reset all settings". The light panel is not a serde default: a file
    /// from before 0.4.0 has no `flyout_light`, and an update must not swap the panel.
    pub fn fresh() -> Self {
        Self {
            flyout_light: true,
            ..Self::default()
        }
    }

    /// Missing file gives defaults with a fresh device id. An unparseable file is copied to
    /// `settings.json.bak` first, because the caller saves the defaults over it.
    pub fn load(path: &Path) -> Self {
        let mut s = match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                log::error!("settings file is invalid ({e}); keeping a copy as .bak");
                let _ = std::fs::copy(path, path.with_extension("json.bak"));
                Settings::default()
            }),
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    log::error!("could not read settings: {e}; moving the file to .bak");
                    let _ = std::fs::rename(path, path.with_extension("json.bak"));
                }
                Settings::fresh()
            }
        };
        if s.device_id.is_empty() {
            s.device_id = uuid::Uuid::new_v4().to_string();
        }
        s.normalize_layout();
        s
    }

    /// Migrates `favorites` into a layout once, drops broken cards and re-derives `favorites`.
    fn normalize_layout(&mut self) {
        let layout = match self.panel_layout.take() {
            Some(l) => l.sanitized(),
            None => PanelLayout::from_favorites(&self.favorites),
        };
        self.favorites = layout.favorites();
        self.panel_layout = Some(layout);
    }

    /// Stores a validated layout and keeps `favorites` in step.
    pub fn set_layout(&mut self, layout: PanelLayout) {
        self.favorites = layout.favorites();
        self.panel_layout = Some(layout);
    }

    /// Saves the change first: after a failed save the old settings stay in force, as the UI shows.
    pub fn change(&mut self, path: &Path, edit: impl FnOnce(&mut Self)) -> Result<(), String> {
        let mut new = self.clone();
        edit(&mut new);
        new.save(path)
            .map_err(|e| format!("could not save settings: {e}"))?;
        *self = new;
        Ok(())
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        write_private(&tmp, serde_json::to_string_pretty(self)?.as_bytes())?;
        // Rename is atomic, so a crash never leaves a half-written file.
        std::fs::rename(tmp, path)
    }
}

/// No secrets are stored here, but other users have no business reading the paths and URLs.
pub(super) fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;

    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600); // no window where the file is readable by others
    }
    let mut file = opts.open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Also fixes an existing file from an older version.
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(data)?;
    // On disk before the rename, else a power cut can leave an empty settings file.
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_gives_defaults_with_device_id() {
        let s = Settings::load(Path::new("/nonexistent/settings.json"));
        assert_eq!(s.ha_url, "");
        assert_eq!(s.device_id.len(), 36);
        assert!(s.flyout_light, "new installs get the light panel");
    }

    #[test]
    fn corrupt_file_is_backed_up_before_defaults_are_used() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(&dir).unwrap();
        let path = Settings::path(&dir);
        std::fs::write(&path, b"{ not json \xff").unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.ha_url, "");
        let bak = std::fs::read(path.with_extension("json.bak")).unwrap();
        assert_eq!(bak, b"{ not json \xff");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_and_load_roundtrip_keeps_device_id() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        let path = Settings::path(&dir);
        let s = Settings {
            ha_url: "http://127.0.0.1:8123".into(),
            ha_url_second: "https://ha.example.org".into(),
            device_name: "PC".into(),
            device_id: "abc".into(),
            notification_style: NotificationStyle::Window,
            commands: EnabledCommands {
                lock: true,
                ..Default::default()
            },
            custom_commands: vec![CustomAction {
                id: "backup".into(),
                program: "backup.sh".into(),
                args: vec!["--fast".into()],
            }],
            hotkeys: vec![Hotkey {
                keys: "Pause".into(),
                entity_id: "light.desk".into(),
                event: None,
            }],
            favorites: vec!["light.desk".into()],
            panel_layout: Some(PanelLayout::from_favorites(&["light.desk".into()])),
            search_domains: vec!["light".into(), "scene".into()],
            search_filter_mode: FilterMode::Hide,
            search_filter_entities: vec!["light.kitchen_*".into()],
            overlay_hotkey: String::new(),
            assist_hotkey: "Ctrl+Shift+KeyA".into(),
            voice_hotkey: "Ctrl+Shift+KeyV".into(),
            assist_speak: true,
            dashboard_enabled: true,
            dashboard_url: "?kiosk".into(),
            dashboard_size: Some((800, 600)),
            dashboard_hide_on_blur: false,
            dashboard_keep_loaded: true,
            flyout_keep_loaded: false,
            flyout_enabled: true,
            flyout_light: false,
            flyout_light_keep_loaded: true,
            person_map: true,
            language: Language::De,
            flyout_style: PopupStyle {
                movable: true,
                resizable: true,
                pos: Some((-20, 30)),
                size: Some((420, 600)),
            },
            dashboard_style: PopupStyle::default(),
            tray_click: TrayClick::Dashboard,
            tray_icon: TrayIconStyle::White,
            tray_menu: vec![TrayEntry {
                id: "quit".into(),
                on: false,
            }],
            tray_values: vec![crate::tray_value::TrayValue {
                entity_id: "sensor.pv".into(),
                color: "#03669c".into(),
            }],
            sensors: {
                let mut t = SensorToggles::default();
                t.set("idle_time", true);
                t.set("cpu_usage", false);
                t
            },
            check_updates_on_start: false,
            notify_connection_errors: true,
            notification_sound: default_sound(),
            allow_external_images: true,
            disk_mount: "/mnt/data".into(),
            network_interface: "eth0".into(),
            extra_sensors: Default::default(),
            sensor_interval_secs: 60,
            script_sensors: vec![],
            sensor_fast_interval_secs: 10,
            setup_again: true,
            main_window: Some(MainWindow {
                width: 1200.0,
                height: 800.0,
                maximized: true,
            }),
            report_location: true,
            home_wifi: vec!["Home".into()],
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_save_changes_nothing() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        let mut s = Settings::default();
        // A directory in place of the file: the rename fails.
        std::fs::create_dir_all(dir.join("settings.json")).unwrap();
        assert!(
            s.change(&dir.join("settings.json"), |s| s.commands.lock = true)
                .is_err()
        );
        assert!(!s.commands.lock);
        s.change(&dir.join("ok.json"), |s| s.commands.lock = true)
            .unwrap();
        assert!(s.commands.lock);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn settings_file_is_not_readable_by_other_users() {
        use std::os::unix::fs::PermissionsExt;

        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        let path = Settings::path(&dir);
        Settings::default().save(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_favorites_become_a_layout_and_the_layout_wins_afterwards() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        let path = Settings::path(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"favorites":["light.a","scene.b"]}"#).unwrap();
        let s = Settings::load(&path);
        let layout = s.panel_layout.clone().unwrap();
        assert_eq!(layout.cards.len(), 2);
        assert!(!s.flyout_light, "an update keeps the web panel");
        s.save(&path).unwrap();
        let mut again = Settings::load(&path);
        assert_eq!(again.panel_layout.as_ref(), Some(&layout));
        again.set_layout(PanelLayout::from_favorites(&["fan.c".into()]));
        assert_eq!(again.favorites, ["fan.c"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn external_images_are_off_by_default() {
        assert!(!Settings::default().allow_external_images);
    }

    #[test]
    fn update_check_on_start_defaults_to_true() {
        assert!(Settings::default().check_updates_on_start);
        let s: Settings = serde_json::from_str(r#"{"check_updates_on_start":false}"#).unwrap();
        assert!(!s.check_updates_on_start);
    }

    #[test]
    fn unknown_and_missing_fields_are_tolerated() {
        let s: Settings = serde_json::from_str(r#"{"ha_url":"x","future":1}"#).unwrap();
        assert_eq!(s.ha_url, "x");
        assert_eq!(s.device_name, "");
        assert_eq!(s.notification_style, NotificationStyle::System);
        assert_eq!(s.commands, EnabledCommands::default());
        assert!(s.custom_commands.is_empty());
        assert!(s.hotkeys.is_empty());
        assert!(s.favorites.is_empty());
        assert!(s.search_domains.is_empty());
        assert_eq!(s.overlay_hotkey, "Ctrl+Shift+KeyH");
        assert!(!s.dashboard_enabled);
        assert_eq!(s.dashboard_url, "");
        assert_eq!(s.dashboard_size, None);
        assert!(s.dashboard_hide_on_blur);
        assert!(!s.dashboard_keep_loaded);
        assert!(s.flyout_keep_loaded);
        assert!(s.flyout_enabled);
        assert_eq!(s.tray_click, TrayClick::Panel);
        assert_eq!(s.tray_icon, TrayIconStyle::Color);
        assert_eq!(s.language, Language::Auto);
        assert!(s.sensors.is_on("cpu_usage") && !s.sensors.is_on("idle_time"));
        assert_eq!(Settings::default().overlay_hotkey, "Ctrl+Shift+KeyH");
    }
}
