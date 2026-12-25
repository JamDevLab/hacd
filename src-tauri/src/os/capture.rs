//! Runs a program (no shell, no console window) and returns its output, with a time limit.

use std::io::{ErrorKind, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc;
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
    let (send, chunks) = mpsc::channel::<Vec<u8>>();
    // Reading in a thread keeps a full pipe from blocking the child while we poll.
    std::thread::spawn(move || {
        let Some(stdout) = stdout else { return };
        let mut stdout = stdout.take(64 * 1024);
        let mut buf = [0; 4096];
        while let Ok(n @ 1..) = stdout.read(&mut buf) {
            if send.send(buf[..n].to_vec()).is_err() {
                return;
            }
        }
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
    result?;
    // A program that it left running in the background can hold the pipe open, so do not wait for
    // the end of the output, only for what is still on its way.
    let mut out = Vec::new();
    let end = Instant::now() + Duration::from_secs(1);
    while let Ok(chunk) = chunks.recv_timeout(end.saturating_duration_since(Instant::now())) {
        out.extend(chunk);
    }
    // Windows programs often answer in the old console code page: keep what is readable.
    Ok(String::from_utf8_lossy(&out).into_owned())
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
    fn a_background_program_does_not_block_and_odd_bytes_do_not_lose_the_output() {
        let start = Instant::now();
        let script = r"printf 'a\377b'; sleep 20 &";
        let out = run("sh", &["-c".into(), script.into()], Duration::from_secs(5));
        assert_eq!(out.as_deref(), Ok("a\u{fffd}b"));
        assert!(start.elapsed() < Duration::from_secs(5));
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

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn a_background_program_does_not_block_and_the_output_arrives() {
        let start = Instant::now();
        let script = "echo 21.5& start /b ping -n 20 127.0.0.1";
        let out = run("cmd", &["/c".into(), script.into()], Duration::from_secs(8));
        assert!(out.is_ok_and(|o| o.starts_with("21.5")));
        assert!(start.elapsed() < Duration::from_secs(12));
    }

    #[test]
    fn output_in_the_old_code_page_is_kept() {
        // Writes the byte 0x81, a u umlaut in code page 850.
        let script = "$o = [Console]::OpenStandardOutput(); $o.Write([byte[]](97, 0x81, 98), 0, 3)";
        let args = ["-NoProfile".into(), "-Command".into(), script.into()];
        let out = run("powershell", &args, Duration::from_secs(60));
        assert_eq!(out.as_deref(), Ok("a\u{fffd}b"));
    }

    #[test]
    fn says_why_there_is_no_output() {
        let limit = Duration::from_secs(8);
        let missing = run("definitely-not-a-program", &[], limit);
        assert_eq!(missing, Err(RunError::NotFound));
        let failed = run("cmd", &["/c".into(), "exit 3".into()], limit);
        assert_eq!(failed, Err(RunError::Failed(Some(3))));
    }
}
