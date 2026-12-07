//! Manufacturer and model of the PC for the HA device page (BIOS/DMI strings).

/// (manufacturer, model); generic values where the firmware has none.
pub fn manufacturer_and_model() -> (String, String) {
    let (vendor, product) = read();
    (
        clean(vendor).unwrap_or_else(|| "PC".into()),
        clean(product).unwrap_or_else(|| "Desktop".into()),
    )
}

/// Drops empty and placeholder strings that many boards ship with.
fn clean(value: Option<String>) -> Option<String> {
    const PLACEHOLDERS: [&str; 6] = [
        "to be filled by o.e.m.",
        "system manufacturer",
        "system product name",
        "default string",
        "not applicable",
        "o.e.m.",
    ];
    let v = value?.trim().to_string();
    (!v.is_empty() && !PLACEHOLDERS.contains(&v.to_lowercase().as_str())).then_some(v)
}

#[cfg(windows)]
fn read() -> (Option<String>, Option<String>) {
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
    let Ok(bios) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"HARDWARE\DESCRIPTION\System\BIOS", KEY_READ)
    else {
        return (None, None);
    };
    (
        bios.get_value("SystemManufacturer").ok(),
        bios.get_value("SystemProductName").ok(),
    )
}

#[cfg(target_os = "linux")]
fn read() -> (Option<String>, Option<String>) {
    let dmi = |f: &str| std::fs::read_to_string(format!("/sys/class/dmi/id/{f}")).ok();
    (dmi("sys_vendor"), dmi("product_name"))
}

#[cfg(not(any(windows, target_os = "linux")))]
fn read() -> (Option<String>, Option<String>) {
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_and_blanks_are_dropped() {
        assert_eq!(clean(Some(" LENOVO \n".into())).as_deref(), Some("LENOVO"));
        assert_eq!(clean(Some("To Be Filled By O.E.M.".into())), None);
        assert_eq!(clean(Some("  ".into())), None);
        assert_eq!(clean(None), None);
    }
}
