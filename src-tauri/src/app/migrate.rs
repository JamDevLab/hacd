//! One-time move from the pre-0.1 identifier (settings file and keyring entries) to `hacd`.

use crate::LEGACY_IDENTIFIER;
use crate::os::{KeyringStore, OsError, SecretStore};
use std::path::Path;
use tauri::{App, Manager};

/// Copies what the new install lacks; the old data stays untouched so a downgrade still works.
pub fn from_legacy(app: &App, settings_path: &Path, secret_keys: &[&str]) {
    let Ok(config_root) = app.path().config_dir() else {
        return;
    };
    let old_settings = config_root.join(LEGACY_IDENTIFIER).join("settings.json");
    match copy_if_missing(&old_settings, settings_path) {
        Ok(true) => log::info!("migrated settings from {LEGACY_IDENTIFIER}"),
        Ok(false) => {}
        Err(e) => log::warn!("could not migrate settings: {e}"),
    }
    if let Err(e) = copy_secrets(&KeyringStore::legacy(), &KeyringStore::app(), secret_keys) {
        log::warn!("could not migrate keyring entries: {e}");
    }
}

/// True if `old` was copied to `new`. Never overwrites an existing `new`.
fn copy_if_missing(old: &Path, new: &Path) -> std::io::Result<bool> {
    if new.exists() || !old.exists() {
        return Ok(false);
    }
    if let Some(dir) = new.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::copy(old, new)?;
    Ok(true)
}

fn copy_secrets(
    old: &dyn SecretStore,
    new: &dyn SecretStore,
    keys: &[&str],
) -> Result<(), OsError> {
    for key in keys {
        if new.get(key)?.is_none()
            && let Some(value) = old.get(key)?
        {
            new.set(key, &value)?;
            log::info!("migrated keyring entry {key}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MapStore(Mutex<HashMap<String, String>>);

    impl SecretStore for MapStore {
        fn get(&self, key: &str) -> Result<Option<String>, OsError> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> Result<(), OsError> {
            self.0.lock().unwrap().insert(key.into(), value.into());
            Ok(())
        }
    }

    #[test]
    fn secrets_are_copied_only_where_missing() {
        let (old, new) = (MapStore::default(), MapStore::default());
        old.set("token", "old-token").unwrap();
        old.set("webhook_id", "old-hook").unwrap();
        new.set("webhook_id", "new-hook").unwrap();
        copy_secrets(&old, &new, &["token", "webhook_id", "absent"]).unwrap();
        assert_eq!(new.get("token").unwrap().as_deref(), Some("old-token"));
        assert_eq!(new.get("webhook_id").unwrap().as_deref(), Some("new-hook"));
        assert_eq!(new.get("absent").unwrap(), None);
    }

    #[test]
    fn settings_file_is_copied_once_and_never_overwritten() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.tools/test-tmp")
            .join(uuid::Uuid::new_v4().to_string());
        let (old, new) = (dir.join("old/settings.json"), dir.join("new/settings.json"));
        assert!(!copy_if_missing(&old, &new).unwrap());
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, "{\"device_id\":\"abc\"}").unwrap();
        assert!(copy_if_missing(&old, &new).unwrap());
        std::fs::write(&old, "changed").unwrap();
        assert!(!copy_if_missing(&old, &new).unwrap());
        assert_eq!(
            std::fs::read_to_string(&new).unwrap(),
            "{\"device_id\":\"abc\"}"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn identifier_matches_tauri_config() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"], crate::IDENTIFIER);
    }
}
