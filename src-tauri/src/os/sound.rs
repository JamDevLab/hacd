//! Plays a sound file (notification sounds, `command_play_sound`) and stops it again.
//! Windows: rodio (wav, mp3, ogg, flac). Linux: the first installed player that starts, so the
//! .deb needs no audio library (rodio would need libasound2).

use super::OsError;
use std::path::Path;

/// What the user chose as notification sound.
#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    /// Whatever the notification system does.
    System,
    Silent,
    /// A sound of the notification system, by name (see [`names`]).
    Named(String),
    File(String),
}

/// Sounds the notification system of this OS offers (Windows toast names, freedesktop theme).
pub fn names() -> &'static [&'static str] {
    if cfg!(windows) {
        &[
            "IM", "Mail", "Reminder", "SMS", "Alarm", "Alarm2", "Call", "Call2",
        ]
    } else {
        &[
            "message-new-instant",
            "dialog-warning",
            "alarm-clock-elapsed",
            "complete",
            "bell",
        ]
    }
}

impl Choice {
    /// Config entries: `default`, `silent`, `file:<path>`. Anything else is the system sound.
    pub fn parse(entry: &str) -> Self {
        let e = entry.trim();
        match e.get(..5).filter(|p| p.eq_ignore_ascii_case("file:")) {
            Some(_) if is_audio(e[5..].trim()) => Choice::File(e[5..].trim().to_string()),
            _ if e.eq_ignore_ascii_case("silent") => Choice::Silent,
            _ => names()
                .iter()
                .find(|n| n.eq_ignore_ascii_case(e))
                .map_or(Choice::System, |n| Choice::Named((*n).into())),
        }
    }
}

/// A full path on a drive of this PC. Opening a network path (`\\\\server\\share`) makes Windows sign in there.
/// Judged by text, because a backup can come from another OS.
pub fn is_local_path(path: &str) -> bool {
    let b = path.as_bytes();
    let slash = |c: Option<&u8>| matches!(c, Some(b'/' | b'\\'));
    let drive = b.first().is_some_and(u8::is_ascii_alphabetic) && b.get(1) == Some(&b':');
    (drive && slash(b.get(2))) || (b.first() == Some(&b'/') && !slash(b.get(1)))
}

/// Extensions we play, any case. Content is not checked: a broken file just plays nothing.
pub const EXTENSIONS: [&str; 4] = ["wav", "mp3", "ogg", "flac"];

pub fn is_audio(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::sync::lock;
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;

    /// Tells the playing thread to stop; replaced by every new sound.
    static STOP: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

    pub fn play(path: &Path) -> Result<(), OsError> {
        let file = std::fs::File::open(path).map_err(|e| OsError::Command(e.to_string()))?;
        stop();
        let (tx, rx) = mpsc::channel();
        *lock(&STOP) = Some(tx);
        // The output stream must stay alive while the sound plays, so the thread owns it.
        std::thread::spawn(move || {
            let Ok(mut device) = rodio::DeviceSinkBuilder::open_default_sink() else {
                return;
            };
            device.log_on_drop(false);
            let player = match rodio::play(device.mixer(), file) {
                Ok(player) => player,
                Err(e) => return log::warn!("cannot play the sound file: {e}"),
            };
            while !player.empty() {
                if rx.recv_timeout(Duration::from_millis(100))
                    != Err(mpsc::RecvTimeoutError::Timeout)
                {
                    player.stop();
                    break;
                }
            }
        });
        Ok(())
    }

    pub fn stop() {
        if let Some(tx) = lock(&STOP).take() {
            let _ = tx.send(());
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use crate::sync::lock;
    use std::process::{Child, Command, Stdio};
    use std::sync::Mutex;

    static PLAYING: Mutex<Option<Child>> = Mutex::new(None);
    const PLAYERS: &[(&str, &[&str])] = &[
        ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
        ("mpv", &["--no-video", "--really-quiet"]),
        ("paplay", &[]),
        ("pw-play", &[]),
        ("aplay", &["-q"]),
    ];

    pub fn play(path: &Path) -> Result<(), OsError> {
        stop();
        for (program, args) in PLAYERS {
            let child = Command::new(program)
                .args(*args)
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            if let Ok(child) = child {
                *lock(&PLAYING) = Some(child);
                return Ok(());
            }
        }
        Err(OsError::Command(
            "no sound player found (ffplay, mpv, paplay, pw-play or aplay)".into(),
        ))
    }

    pub fn stop() {
        if let Some(mut child) = lock(&PLAYING).take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub use imp::{play, stop};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_and_relative_paths_are_not_local() {
        for p in ["C:\\s\\ding.wav", "d:/ding.wav", "/home/u/ding.wav"] {
            assert!(is_local_path(p), "{p}");
        }
        for p in [
            "\\\\evil\\s\\a.wav",
            "//evil/s/a.wav",
            "/\\evil/s/a.wav",
            "\\\\?\\UNC\\evil\\s\\a.wav",
            "C:a.wav",
            "-a.wav",
            "a.wav",
            "",
        ] {
            assert!(!is_local_path(p), "{p}");
        }
    }

    #[test]
    fn parses_config_entries() {
        assert_eq!(Choice::parse("default"), Choice::System);
        assert_eq!(Choice::parse("nonsense"), Choice::System);
        let first = names()[0];
        assert_eq!(
            Choice::parse(&first.to_uppercase()),
            Choice::Named(first.into())
        );
        assert_eq!(Choice::parse(""), Choice::System);
        assert_eq!(Choice::parse(" Silent "), Choice::Silent);
        assert_eq!(
            Choice::parse("FILE: C:\\s\\ding.WAV "),
            Choice::File("C:\\s\\ding.WAV".into())
        );
        assert_eq!(
            Choice::parse("file:/a/b.mp3"),
            Choice::File("/a/b.mp3".into())
        );
        // Not audio: the system sound, never an attempt to play it.
        assert_eq!(Choice::parse("file:/a/b.exe"), Choice::System);
    }
}
