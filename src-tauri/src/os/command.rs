//! Runs a validated [`Action`] on this PC. Every action maps to a fixed program with fixed
//! arguments (plus the already validated level or URL); nothing goes through a shell.
//! Tests only check the command lines, they never start anything.

use super::OsError;
use crate::actions::Action;
#[cfg(target_os = "linux")]
use crate::actions::MediaKey;

#[derive(Debug, PartialEq)]
pub struct CommandLine {
    pub program: String,
    pub args: Vec<String>,
}

fn cmd(program: &str, args: &[&str]) -> Result<CommandLine, OsError> {
    Ok(CommandLine {
        program: program.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
    })
}

/// The program to start for `action`, or `Unsupported` on this OS.
pub fn command_line(action: &Action) -> Result<CommandLine, OsError> {
    match action {
        // Program and args come from the user's local allowlist.
        Action::Run { program, args } => Ok(CommandLine {
            program: program.clone(),
            args: args.clone(),
        }),
        other => builtin(other),
    }
}

/// Starts the program and returns at once; a thread reaps the child so it does not linger.
pub fn execute(action: &Action) -> Result<(), OsError> {
    #[cfg(windows)]
    match action {
        Action::SetVolume(level) => return super::volume::set_volume(*level),
        Action::Mute => return super::volume::set_mute(true),
        Action::Unmute => return super::volume::set_mute(false),
        Action::MonitorOff => return super::monitor::off(),
        Action::Media(key) => return super::media_keys::press(*key),
        _ => {}
    }
    let line = command_line(action)?;
    let mut command = std::process::Command::new(&line.program);
    command.args(&line.args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash
    }
    let mut child = command
        .spawn()
        .map_err(|e| OsError::Command(format!("{}: {e}", line.program)))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Windows: `rundll32 user32.dll,LockWorkStation`, `shutdown.exe /s|/r /t 0|/h|/l`,
/// `rundll32 powrprof.dll,SetSuspendState 0,1,0` (hibernates if the PC has hibernation on),
/// `rundll32 url.dll,FileProtocolHandler <url>`.
#[cfg(windows)]
fn builtin(action: &Action) -> Result<CommandLine, OsError> {
    match action {
        Action::Lock => cmd("rundll32.exe", &["user32.dll,LockWorkStation"]),
        Action::Sleep => cmd("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"]),
        Action::Shutdown => cmd("shutdown.exe", &["/s", "/t", "0"]),
        Action::Restart => cmd("shutdown.exe", &["/r", "/t", "0"]),
        Action::OpenUrl(url) => cmd("rundll32.exe", &["url.dll,FileProtocolHandler", url]),
        Action::Hibernate => cmd("shutdown.exe", &["/h"]),
        Action::Logoff => cmd("shutdown.exe", &["/l"]),
        // These run in-process (Core Audio, SendInput, PostMessage), not as a program.
        Action::SetVolume(_)
        | Action::Mute
        | Action::Unmute
        | Action::MonitorOff
        | Action::Media(_) => Err(OsError::Unsupported("in-process command")),
        Action::Run { .. } | Action::ResendSensors => unreachable_run(),
    }
}

/// Linux: systemd (`loginctl`, `systemctl`), PipeWire (`wpctl`), `xdg-open`.
#[cfg(target_os = "linux")]
fn builtin(action: &Action) -> Result<CommandLine, OsError> {
    match action {
        Action::Lock => cmd("loginctl", &["lock-session"]),
        Action::Sleep => cmd("systemctl", &["suspend"]),
        Action::Shutdown => cmd("systemctl", &["poweroff"]),
        Action::Restart => cmd("systemctl", &["reboot"]),
        Action::SetVolume(n) => cmd(
            "wpctl",
            &["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{n}%")],
        ),
        Action::Mute => cmd("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "1"]),
        Action::Unmute => cmd("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "0"]),
        Action::Hibernate => cmd("systemctl", &["hibernate"]),
        Action::Logoff => match std::env::var("XDG_SESSION_ID") {
            Ok(id) if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric()) => {
                cmd("loginctl", &["terminate-session", &id])
            }
            _ => Err(OsError::Unsupported("log off (no XDG_SESSION_ID)")),
        },
        // shortcut: no reliable way on Wayland, xset only works on X11; add if requested.
        Action::MonitorOff => Err(OsError::Unsupported("monitor off")),
        Action::Media(key) => cmd(
            "playerctl",
            &[match key {
                MediaKey::PlayPause => "play-pause",
                MediaKey::Next => "next",
                MediaKey::Previous => "previous",
                MediaKey::Stop => "stop",
            }],
        ),
        Action::OpenUrl(url) => cmd("xdg-open", &[url]),
        Action::Run { .. } | Action::ResendSensors => unreachable_run(),
    }
}

// shortcut: macOS not implemented, upgrade when macOS CI exists.
#[cfg(not(any(windows, target_os = "linux")))]
fn builtin(_: &Action) -> Result<CommandLine, OsError> {
    Err(OsError::Unsupported("PC commands"))
}

/// `command_line` handles `Run` itself; this keeps `builtin` total without a panic.
#[cfg(any(windows, target_os = "linux"))]
fn unreachable_run() -> Result<CommandLine, OsError> {
    Err(OsError::Command("not a built-in action".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_actions_keep_program_and_args_unchanged() {
        let line = command_line(&Action::Run {
            program: "notepad.exe".into(),
            args: vec!["a b".into(), "; rm -rf /".into()],
        })
        .unwrap();
        assert_eq!(line.program, "notepad.exe");
        assert_eq!(line.args, ["a b", "; rm -rf /"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_command_lines_are_fixed() {
        let l = |a| command_line(&a).unwrap();
        assert_eq!(
            l(Action::Lock),
            CommandLine {
                program: "loginctl".into(),
                args: vec!["lock-session".into()]
            }
        );
        assert_eq!(l(Action::Shutdown).args, ["poweroff"]);
        assert_eq!(l(Action::Restart).args, ["reboot"]);
        assert_eq!(l(Action::Sleep).args, ["suspend"]);
        assert_eq!(
            l(Action::SetVolume(40)).args,
            ["set-volume", "@DEFAULT_AUDIO_SINK@", "40%"]
        );
        assert_eq!(
            l(Action::Mute).args,
            ["set-mute", "@DEFAULT_AUDIO_SINK@", "1"]
        );
        assert_eq!(
            l(Action::Unmute).args,
            ["set-mute", "@DEFAULT_AUDIO_SINK@", "0"]
        );
        assert_eq!(l(Action::Hibernate).args, ["hibernate"]);
        let media = |k| command_line(&Action::Media(k)).unwrap();
        assert_eq!(media(MediaKey::PlayPause).program, "playerctl");
        assert_eq!(media(MediaKey::PlayPause).args, ["play-pause"]);
        assert_eq!(media(MediaKey::Next).args, ["next"]);
        assert_eq!(media(MediaKey::Previous).args, ["previous"]);
        assert_eq!(media(MediaKey::Stop).args, ["stop"]);
        assert!(command_line(&Action::MonitorOff).is_err());
        let open = l(Action::OpenUrl("https://example.org/".into()));
        assert_eq!(
            (open.program.as_str(), open.args),
            ("xdg-open", vec!["https://example.org/".to_string()])
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_logoff_needs_a_plain_session_id() {
        // SAFETY: only this test touches the variable.
        unsafe { std::env::set_var("XDG_SESSION_ID", "c2") };
        assert_eq!(
            command_line(&Action::Logoff).unwrap().args,
            ["terminate-session", "c2"]
        );
        unsafe { std::env::set_var("XDG_SESSION_ID", "--x y") };
        assert!(command_line(&Action::Logoff).is_err());
        unsafe { std::env::remove_var("XDG_SESSION_ID") };
        assert!(command_line(&Action::Logoff).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_command_lines_are_fixed_and_volume_has_no_program() {
        assert_eq!(
            command_line(&Action::Shutdown).unwrap().args,
            ["/s", "/t", "0"]
        );
        assert_eq!(
            command_line(&Action::Restart).unwrap().args,
            ["/r", "/t", "0"]
        );
        assert_eq!(command_line(&Action::Hibernate).unwrap().args, ["/h"]);
        assert_eq!(command_line(&Action::Logoff).unwrap().args, ["/l"]);
        assert!(matches!(
            command_line(&Action::Mute),
            Err(OsError::Unsupported(_))
        ));
    }
}
