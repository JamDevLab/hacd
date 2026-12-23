//! Runs a program (no shell, no console window) and returns its output, with a time limit.

use std::io::{ErrorKind, Read};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Why there is no output, for the user who set up the program.
#[derive(Debug, PartialEq)]
pub enum RunError {
    NotFound,
    /// Message of the OS, e.g. for a file that is not a program.
    NotStarted(String),
    /// Exit code, if there is one.
    Failed(Option<i32>),
    Timeout,
}

/// Stdout of a program that finished successfully in time.
pub fn run(program: &str, args: &[String], limit: Duration) -> Result<String, RunError> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    output(cmd, limit)
}

pub fn run_capture(program: &str, args: &[String], limit: Duration) -> Option<String> {
    run(program, args, limit).ok()
}

pub(super) fn output(mut cmd: Command, limit: Duration) -> Result<String, RunError> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => RunError::NotFound,
            _ => RunError::NotStarted(e.to_string()),
        })?;
    let stdout = child.stdout.take();
    // Reading in a thread keeps a full pipe from blocking the child while we poll.
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        if let Some(stdout) = stdout {
            let _ = stdout.take(64 * 1024).read_to_string(&mut out);
        }
        out
    });
    let start = Instant::now();
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break Ok(()),
            Ok(Some(status)) => break Err(RunError::Failed(status.code())),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(RunError::Timeout);
            }
        }
    };
    let out = reader.join().unwrap_or_default();
    result.map(|()| out)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn captures_output_without_a_shell() {
        let out = run_capture("echo", &["a;b $HOME".into()], Duration::from_secs(5));
        assert_eq!(out.as_deref(), Some("a;b $HOME\n"));
    }

    #[test]
    fn says_why_there_is_no_output() {
        let limit = Duration::from_secs(5);
        assert_eq!(
            run("definitely-not-a-program", &[], limit),
            Err(RunError::NotFound)
        );
        assert!(matches!(
            run("/etc/hostname", &[], limit),
            Err(RunError::NotStarted(_))
        ));
        assert_eq!(run("false", &[], limit), Err(RunError::Failed(Some(1))));
        assert_eq!(
            run("sleep", &["5".into()], Duration::from_millis(200)),
            Err(RunError::Timeout)
        );
    }
}
