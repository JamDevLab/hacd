//! Names of the running programs.

use std::collections::BTreeSet;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

pub trait Processes: Send {
    fn names(&mut self) -> BTreeSet<String>;
}

pub struct SystemProcesses;

impl Processes for SystemProcesses {
    /// A fresh list each time: keeping it would hold every process in memory between rounds.
    fn names(&mut self) -> BTreeSet<String> {
        let Ok(mut system) = System::new() else {
            return BTreeSet::new();
        };
        let kind = ProcessRefreshKind::nothing().without_tasks();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        system
            .processes()
            .values()
            .map(|p| p.name().to_string_lossy().into_owned())
            .collect()
    }
}

/// Upper and lower case and `.exe` do not matter when a program is named.
pub fn base_name(name: &str) -> String {
    let name = name.trim().to_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

/// Linux cuts process names at 15 bytes.
pub fn is_running(wanted: &str, names: &BTreeSet<String>) -> bool {
    let wanted = base_name(wanted);
    names.iter().any(|n| {
        let n = base_name(n);
        n == wanted || (n.len() == 15 && wanted.starts_with(&n) && cfg!(target_os = "linux"))
    })
}

#[cfg(test)]
pub struct MockProcesses(pub Vec<&'static str>);

#[cfg(test)]
impl Processes for MockProcesses {
    fn names(&mut self) -> BTreeSet<String> {
        self.0.iter().map(|s| s.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_and_exe_do_not_matter() {
        let names = MockProcesses(vec!["Steam.exe", "firefox", "gnome-session-b"]).names();
        assert!(is_running("steam", &names));
        assert!(is_running("Firefox.exe", &names));
        assert!(!is_running("fire", &names));
        #[cfg(target_os = "linux")]
        assert!(is_running("gnome-session-binary", &names));
    }

    #[test]
    fn lists_this_test_process() {
        assert!(!SystemProcesses.names().is_empty());
    }
}
