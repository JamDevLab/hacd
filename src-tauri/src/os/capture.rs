//! Runs a program (no shell, no console window) and returns its output, with a time limit.

use std::time::Duration;

/// Stdout of a program that finished successfully in time; `None` otherwise.
pub fn run_capture(program: &str, args: &[String], limit: Duration) -> Option<String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    super::gpu::output_with_timeout(cmd, limit)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn captures_output_without_a_shell() {
        let out = run_capture("echo", &["a;b $HOME".into()], Duration::from_secs(5));
        assert_eq!(out.as_deref(), Some("a;b $HOME\n"));
        assert!(run_capture("definitely-not-a-program", &[], Duration::from_secs(1)).is_none());
        assert!(run_capture("sleep", &["5".into()], Duration::from_millis(200)).is_none());
    }
}
