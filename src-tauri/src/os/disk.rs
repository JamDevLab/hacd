//! Usage of the system drive (`C:\` on Windows, `/` elsewhere).

use super::OsError;
use sysinfo::Disks;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiskReading {
    pub total_bytes: u64,
    pub free_bytes: u64,
}

pub trait DiskUsage: Send {
    /// `None` if the system drive cannot be found.
    fn system_disk(&mut self) -> Option<DiskReading>;
}

#[cfg(windows)]
fn system_mount() -> String {
    format!(
        "{}\\",
        std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into())
    )
}

#[cfg(not(windows))]
fn system_mount() -> String {
    "/".into()
}

/// `sysinfo` works on Windows, Linux and macOS.
pub struct SysinfoDisks {
    disks: Disks,
    mount: String,
}

impl SysinfoDisks {
    pub fn new() -> Result<Self, OsError> {
        Ok(Self {
            disks: Disks::new_with_refreshed_list()
                .map_err(|e| OsError::SystemInfo(e.to_string()))?,
            mount: system_mount(),
        })
    }
}

impl DiskUsage for SysinfoDisks {
    fn system_disk(&mut self) -> Option<DiskReading> {
        self.disks.refresh(true);
        let d = self.disks.iter().find(|d| {
            d.mount_point()
                .to_str()
                .is_some_and(|m| m.eq_ignore_ascii_case(&self.mount))
        })?;
        Some(DiskReading {
            total_bytes: d.total_space(),
            free_bytes: d.available_space(),
        })
    }
}

#[cfg(test)]
pub struct MockDisk(pub Option<DiskReading>);

#[cfg(test)]
impl DiskUsage for MockDisk {
    fn system_disk(&mut self) -> Option<DiskReading> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Smoke test: the CI runners and dev machines all have a root drive.
    #[test]
    fn real_system_disk_is_plausible() {
        let d = SysinfoDisks::new()
            .unwrap()
            .system_disk()
            .expect("system disk");
        assert!(d.total_bytes > 0 && d.free_bytes <= d.total_bytes);
    }
}
