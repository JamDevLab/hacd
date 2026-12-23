/// Must match `identifier` in tauri.conf.json (also the Windows AppUserModelID).
pub const IDENTIFIER: &str = "de.jamdevlab.hacd";
/// Identifier before 0.1, kept to migrate old installs.
pub const LEGACY_IDENTIFIER: &str = "de.jamdevlab.hacompanion";

pub mod actions;
mod app;
pub mod ha;
pub mod os;
pub mod panel;
pub mod sensors;
pub(crate) mod sync;
pub(crate) mod tray_value;

pub use app::run;
