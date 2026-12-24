//! OS capabilities behind small traits, so `sensors` and `app` can be tested with mocks.
//! `cfg(target_os)` is only allowed inside `os/`.

pub mod app_volume;
pub mod audio;
pub mod audio_devices;
pub mod awake;
pub mod battery;
pub mod bluetooth;
pub mod break_key;
pub mod brightness;
#[cfg(windows)]
mod camera;
pub mod capture;
pub mod command;
pub mod cpu_temp;
pub mod disk;
pub mod fullscreen;
pub mod gpu;
pub mod gpu_counters;
pub mod hardware;
pub mod idle;
pub mod key_layout;
pub mod locale;
pub mod media;
#[cfg(windows)]
pub mod media_keys;
pub mod mic;
pub mod monitor;
pub mod network;
pub mod notify;
pub mod presence;
pub mod process;
pub mod session;
pub mod shutdown;
pub mod sound;
#[cfg(windows)]
pub mod suspend;
pub mod upkeep;
#[cfg(windows)]
pub mod volume;
pub mod webview;
pub mod wifi;
pub mod window;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OsError {
    #[error("notification failed: {0}")]
    Notification(String),
    #[error("not supported on this OS: {0}")]
    Unsupported(&'static str),
    #[error("could not start command: {0}")]
    Command(String),
    #[error("system information not available: {0}")]
    SystemInfo(String),
    #[error(
        "no secret store available ({0}). On Linux a Secret Service such as gnome-keyring must be running."
    )]
    SecretStoreUnavailable(String),
}

/// One snapshot of system values.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemReading {
    pub cpu_percent: f32,
    pub memory_used_percent: f32,
    /// Unix seconds; `None` if the OS does not report it.
    pub boot_time: Option<u64>,
}

pub trait SystemInfo: Send {
    fn read(&mut self) -> SystemReading;
}

/// Edge of a tray icon in pixels. Windows shows 16 px times the display scale and blurs other sizes; Linux panels
/// scale down themselves.
pub fn tray_icon_px(scale: f64) -> u32 {
    if cfg!(windows) {
        (16.0 * scale).round().clamp(16.0, 64.0) as u32
    } else {
        64
    }
}

pub fn os_name() -> String {
    sysinfo::System::name().unwrap_or_else(|_| std::env::consts::OS.to_string())
}

/// Shown as "Firmware" on HA's device page, e.g. "Windows 11 Pro (26300)" or "Linux 24.04 Ubuntu".
pub fn os_version() -> String {
    use sysinfo::System;
    let Ok(long) = System::long_os_version() else {
        return System::os_version().unwrap_or_else(|_| "unknown".to_string());
    };
    match System::kernel_version() {
        Ok(build) if cfg!(windows) => format!("{long} ({build})"),
        _ => long,
    }
}

pub fn host_name() -> String {
    sysinfo::System::host_name().unwrap_or_else(|_| "Desktop".to_string())
}

/// `sysinfo` works on Windows, Linux and macOS.
pub struct SysinfoSystem {
    sys: sysinfo::System,
}

impl SysinfoSystem {
    pub fn new() -> Result<Self, OsError> {
        let mut sys = sysinfo::System::new().map_err(|e| OsError::SystemInfo(e.to_string()))?;
        // CPU usage is a delta between two refreshes; prime the first one.
        sys.refresh_cpu_usage();
        Ok(Self { sys })
    }
}

impl SystemInfo for SysinfoSystem {
    fn read(&mut self) -> SystemReading {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        let total = self.sys.total_memory().max(1) as f32;
        SystemReading {
            cpu_percent: self.sys.global_cpu_usage(),
            memory_used_percent: self.sys.used_memory() as f32 / total * 100.0,
            boot_time: sysinfo::System::boot_time().ok(),
        }
    }
}

/// Secrets (token, webhook id) in the OS credential store. Never in files or logs.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, OsError>;
    fn set(&self, key: &str, value: &str) -> Result<(), OsError>;
    /// Removing a missing entry is fine.
    fn delete(&self, key: &str) -> Result<(), OsError>;
}

#[cfg(test)]
#[derive(Default)]
pub struct MemorySecrets(std::sync::Mutex<std::collections::HashMap<String, String>>);

#[cfg(test)]
impl SecretStore for MemorySecrets {
    fn get(&self, key: &str) -> Result<Option<String>, OsError> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<(), OsError> {
        self.0.lock().unwrap().insert(key.into(), value.into());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<(), OsError> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

/// Windows Credential Manager, macOS Keychain, Linux Secret Service, under one service name.
pub struct KeyringStore {
    service: &'static str,
}

impl KeyringStore {
    pub const fn new(service: &'static str) -> Self {
        Self { service }
    }

    pub const fn app() -> Self {
        Self::new("hacd")
    }

    pub const fn legacy() -> Self {
        Self::new(crate::LEGACY_IDENTIFIER)
    }
}

impl SecretStore for KeyringStore {
    fn get(&self, key: &str) -> Result<Option<String>, OsError> {
        let entry = keyring::Entry::new(self.service, key)
            .map_err(|e| OsError::SecretStoreUnavailable(e.to_string()))?;
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(OsError::SecretStoreUnavailable(e.to_string())),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<(), OsError> {
        keyring::Entry::new(self.service, key)
            .and_then(|e| e.set_password(value))
            .map_err(|e| OsError::SecretStoreUnavailable(e.to_string()))
    }

    fn delete(&self, key: &str) -> Result<(), OsError> {
        match keyring::Entry::new(self.service, key).and_then(|e| e.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(OsError::SecretStoreUnavailable(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_system_reading_is_plausible() {
        let r = SysinfoSystem::new().unwrap().read();
        assert!((0.0..=100.0).contains(&r.memory_used_percent));
        assert!(r.boot_time.unwrap() > 1_000_000_000);
    }

    /// Needs a running OS keyring (on Linux a Secret Service), so it is opt-in.
    #[test]
    #[ignore]
    fn keyring_roundtrip() {
        let key = "smoke_test";
        let store = KeyringStore::app();
        store.set(key, "value-1").unwrap();
        assert_eq!(store.get(key).unwrap().as_deref(), Some("value-1"));
        keyring::Entry::new(store.service, key)
            .unwrap()
            .delete_credential()
            .unwrap();
        assert_eq!(store.get(key).unwrap(), None);
    }
}
