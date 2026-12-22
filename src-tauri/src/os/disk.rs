//! Usage of the system drive (`C:\` on Windows, `/` elsewhere) or a chosen mount.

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
    /// One reading per mount, `None` for a mount that is not there.
    fn mounts(&mut self, mounts: &[String]) -> Vec<Option<DiskReading>>;
    /// Reads this mount from now on; empty = the system drive.
    fn select(&mut self, mount: &str);
}

/// Mount points `select` accepts.
pub fn list_mounts() -> Vec<String> {
    let mut mounts: Vec<String> = Disks::new_with_refreshed_list()
        .map(|d| {
            d.iter()
                .filter_map(|d| d.mount_point().to_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    mounts.sort();
    mounts.dedup();
    mounts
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
    pub fn select_mount(&mut self, mount: &str) {
        self.mount = if mount.is_empty() {
            system_mount()
        } else {
            mount.into()
        };
    }
}

impl SysinfoDisks {
    pub fn new() -> Result<Self, OsError> {
        Ok(Self {
            disks: Disks::new_with_refreshed_list()
                .map_err(|e| OsError::SystemInfo(e.to_string()))?,
            mount: system_mount(),
        })
    }

    fn reading(&self, mount: &str) -> Option<DiskReading> {
        let d = self.disks.iter().find(|d| {
            d.mount_point()
                .to_str()
                .is_some_and(|m| m.eq_ignore_ascii_case(mount))
        })?;
        Some(DiskReading {
            total_bytes: d.total_space(),
            free_bytes: d.available_space(),
        })
    }
}

impl DiskUsage for SysinfoDisks {
    fn select(&mut self, mount: &str) {
        self.select_mount(mount);
    }

    fn system_disk(&mut self) -> Option<DiskReading> {
        self.disks.refresh(true);
        self.reading(&self.mount)
    }

    fn mounts(&mut self, mounts: &[String]) -> Vec<Option<DiskReading>> {
        self.disks.refresh(true);
        mounts.iter().map(|m| self.reading(m)).collect()
    }
}

#[cfg(test)]
pub struct MockDisk(pub Option<DiskReading>);

#[cfg(test)]
impl DiskUsage for MockDisk {
    fn system_disk(&mut self) -> Option<DiskReading> {
        self.0
    }

    fn mounts(&mut self, mounts: &[String]) -> Vec<Option<DiskReading>> {
        vec![self.0; mounts.len()]
    }

    fn select(&mut self, _mount: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_selection_is_the_system_drive() {
        let mut d = SysinfoDisks::new().unwrap();
        d.select("/nonexistent-mount");
        assert!(d.system_disk().is_none());
        d.select("");
        assert!(d.system_disk().is_some());
    }

    #[test]
    fn listed_mounts_include_the_system_drive() {
        assert!(list_mounts().contains(&system_mount()));
    }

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
