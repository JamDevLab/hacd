//! Finds the key to register for a hotkey on keyboards other than the US one. The recorder stores the position
//! of a key (`Backslash` is `#` on a German keyboard), but the hotkey plugin turns that name into the virtual key
//! of the US layout, which sits elsewhere. Windows: `MapVirtualKeyExW` with the layout in use.
//!
//! shortcut: Windows only; the plugin's X11 key table has no `#`, `ü` or `ß`, so Linux needs its own key grab.

use tauri_plugin_global_shortcut::Code;

/// Writing keys: name, scan code (set 1) and the virtual key the plugin registers for the name.
#[cfg(any(windows, test))]
const KEYS: [(Code, u32, u32); 47] = [
    (Code::Backquote, 0x29, 0xC0),
    (Code::Digit1, 0x02, 0x31),
    (Code::Digit2, 0x03, 0x32),
    (Code::Digit3, 0x04, 0x33),
    (Code::Digit4, 0x05, 0x34),
    (Code::Digit5, 0x06, 0x35),
    (Code::Digit6, 0x07, 0x36),
    (Code::Digit7, 0x08, 0x37),
    (Code::Digit8, 0x09, 0x38),
    (Code::Digit9, 0x0A, 0x39),
    (Code::Digit0, 0x0B, 0x30),
    (Code::Minus, 0x0C, 0xBD),
    (Code::Equal, 0x0D, 0xBB),
    (Code::KeyQ, 0x10, 0x51),
    (Code::KeyW, 0x11, 0x57),
    (Code::KeyE, 0x12, 0x45),
    (Code::KeyR, 0x13, 0x52),
    (Code::KeyT, 0x14, 0x54),
    (Code::KeyY, 0x15, 0x59),
    (Code::KeyU, 0x16, 0x55),
    (Code::KeyI, 0x17, 0x49),
    (Code::KeyO, 0x18, 0x4F),
    (Code::KeyP, 0x19, 0x50),
    (Code::BracketLeft, 0x1A, 0xDB),
    (Code::BracketRight, 0x1B, 0xDD),
    (Code::KeyA, 0x1E, 0x41),
    (Code::KeyS, 0x1F, 0x53),
    (Code::KeyD, 0x20, 0x44),
    (Code::KeyF, 0x21, 0x46),
    (Code::KeyG, 0x22, 0x47),
    (Code::KeyH, 0x23, 0x48),
    (Code::KeyJ, 0x24, 0x4A),
    (Code::KeyK, 0x25, 0x4B),
    (Code::KeyL, 0x26, 0x4C),
    (Code::Semicolon, 0x27, 0xBA),
    (Code::Quote, 0x28, 0xDE),
    (Code::Backslash, 0x2B, 0xDC),
    (Code::KeyZ, 0x2C, 0x5A),
    (Code::KeyX, 0x2D, 0x58),
    (Code::KeyC, 0x2E, 0x43),
    (Code::KeyV, 0x2F, 0x56),
    (Code::KeyB, 0x30, 0x42),
    (Code::KeyN, 0x31, 0x4E),
    (Code::KeyM, 0x32, 0x4D),
    (Code::Comma, 0x33, 0xBC),
    (Code::Period, 0x34, 0xBE),
    (Code::Slash, 0x35, 0xBF),
];

/// `None`: the layout puts a key there that the plugin has no name for.
#[cfg(any(windows, test))]
fn translate(code: Code, virtual_key: impl Fn(u32) -> u32) -> Option<Code> {
    let Some((_, scan, _)) = KEYS.iter().find(|(c, ..)| *c == code) else {
        return Some(code);
    };
    let vk = virtual_key(*scan);
    KEYS.iter().find(|(.., v)| *v == vk).map(|(c, ..)| *c)
}

/// The name to register so that the key at the position of `code` triggers.
#[cfg(windows)]
pub fn registered_as(code: Code) -> Option<Code> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayout, MAPVK_VSC_TO_VK, MapVirtualKeyExW,
    };
    let layout = unsafe { GetKeyboardLayout(0) };
    translate(code, |scan| unsafe {
        MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK, Some(layout))
    })
}

#[cfg(not(windows))]
pub fn registered_as(code: Code) -> Option<Code> {
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn us(scan: u32) -> u32 {
        KEYS.iter().find(|(_, s, _)| *s == scan).unwrap().2
    }

    /// Virtual keys of the German layout (kbdgr) where they differ from the US one.
    fn german(scan: u32) -> u32 {
        match scan {
            0x0C => 0xDB, // ß
            0x0D => 0xDD, // ´
            0x15 => 0x5A, // z
            0x1A => 0xBA, // ü
            0x1B => 0xBB, // +
            0x27 => 0xC0, // ö
            0x29 => 0xDC, // ^
            0x2B => 0xBF, // #
            0x2C => 0x59, // y
            0x35 => 0xBD, // -
            other => us(other),
        }
    }

    #[test]
    fn german_keys_get_the_name_of_their_virtual_key() {
        for (pressed, registered) in [
            (Code::Backslash, Code::Slash),
            (Code::Backquote, Code::Backslash),
            (Code::KeyY, Code::KeyZ),
            (Code::KeyL, Code::KeyL),
            (Code::F13, Code::F13),
        ] {
            assert_eq!(translate(pressed, german), Some(registered), "{pressed}");
        }
    }

    #[test]
    fn two_keys_never_end_up_the_same() {
        let names: std::collections::HashSet<_> = KEYS
            .iter()
            .map(|(c, ..)| translate(*c, german).unwrap())
            .collect();
        assert_eq!(names.len(), KEYS.len());
        assert!(KEYS.iter().all(|(c, ..)| translate(*c, us) == Some(*c)));
        assert_eq!(translate(Code::Backquote, |_| 0xDF), None);
    }
}
