//! The user's UI language (only "German or not": the tray menu is built before any webview exists).

use std::sync::OnceLock;

pub fn is_german() -> bool {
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
