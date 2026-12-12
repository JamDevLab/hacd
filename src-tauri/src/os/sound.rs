//! Plays a WAV file (notification sounds, `command_play_sound`) and stops it again.
//! Windows: `PlaySoundW`; Linux: the first of paplay, pw-play, aplay that starts.

use super::OsError;
use std::path::Path;

/// What the user chose as notification sound.
#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    /// Whatever the notification system does.
    System,
    Silent,
    File(String),
}

impl Choice {
    /// Config entries: `default`, `silent`, `file:<path>`. Anything else is the system sound.
    pub fn parse(entry: &str) -> Self {
        let e = entry.trim();
        match e.get(..5).filter(|p| p.eq_ignore_ascii_case("file:")) {
            Some(_) if is_wav(e[5..].trim()) => Choice::File(e[5..].trim().to_string()),
            _ if e.eq_ignore_ascii_case("silent") => Choice::Silent,
            _ => Choice::System,
        }
    }
}

/// `.wav` extension, any case. Content is not checked: a broken file just plays nothing.
pub fn is_wav(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::Win32::Media::Audio::{
        PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT, SND_PURGE,
    };
    use windows::core::HSTRING;

    pub fn play(path: &Path) -> Result<(), OsError> {
        let name = HSTRING::from(path.as_os_str());
        // Async: returns at once; a new sound replaces a running one.
        let ok = unsafe { PlaySoundW(&name, None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
        if ok.as_bool() {
            Ok(())
        } else {
            Err(OsError::Command("could not play the sound file".into()))
        }
    }

    pub fn stop() {
        unsafe {
            let _ = PlaySoundW(None, None, SND_PURGE);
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
    const PLAYERS: &[(&str, &[&str])] = &[("paplay", &[]), ("pw-play", &[]), ("aplay", &["-q"])];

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
            "no sound player found (paplay, pw-play or aplay)".into(),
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
    fn parses_config_entries() {
        assert_eq!(Choice::parse("default"), Choice::System);
        assert_eq!(Choice::parse(""), Choice::System);
        assert_eq!(Choice::parse(" Silent "), Choice::Silent);
        assert_eq!(
            Choice::parse("FILE: C:\\s\\ding.WAV "),
            Choice::File("C:\\s\\ding.WAV".into())
        );
        // Not a wav: the system sound, never an attempt to play it.
        assert_eq!(Choice::parse("file:/a/b.mp3"), Choice::System);
    }
}
