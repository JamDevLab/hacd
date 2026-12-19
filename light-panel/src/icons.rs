//! Icon names to glyphs of the bundled Material Design Icons font (v7.4.47, Apache-2.0).

pub const FONT: &[u8] = include_bytes!("../assets/mdi.ttf");
const NAMES: &str = include_str!("../assets/mdi-names.txt");

/// Looks the name up in the "name hex-codepoint" list; a scan is fine for a few cards per update.
pub fn glyph(name: &str) -> Option<char> {
    let line = NAMES
        .lines()
        .find(|l| l.split_once(' ').is_some_and(|(n, _)| n == name))?;
    let code = u32::from_str_radix(line.split_once(' ')?.1, 16).ok()?;
    char::from_u32(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_known_icons_only() {
        assert!(glyph("lightbulb-outline").is_some());
        assert_eq!(glyph("no-such-icon"), None);
        assert_eq!(glyph(""), None);
    }
}
