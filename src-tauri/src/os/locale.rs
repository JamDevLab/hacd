//! The UI language (only "German or not"): the tray menu is built before any webview exists.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// The user's choice from the settings: 0 = follow the system, 1 = German, 2 = English.
static CHOICE: AtomicU8 = AtomicU8::new(0);

/// `None` follows the system language.
pub fn set_german(choice: Option<bool>) {
    CHOICE.store(
        choice.map_or(0, |de| if de { 1 } else { 2 }),
        Ordering::Relaxed,
    );
}

pub fn is_german() -> bool {
    match CHOICE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => system_is_german(),
    }
}

fn system_is_german() -> bool {
    static GERMAN: OnceLock<bool> = OnceLock::new();
    *GERMAN.get_or_init(|| language().to_lowercase().starts_with("de"))
}

#[cfg(windows)]
fn language() -> String {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
    String::from_utf16_lossy(&buf[..usize::try_from(n).unwrap_or(0).saturating_sub(1)])
}

#[cfg(not(windows))]
fn language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choice_overrides_the_system() {
        set_german(Some(true));
        assert!(is_german());
        set_german(Some(false));
        assert!(!is_german());
        set_german(None);
    }
}
