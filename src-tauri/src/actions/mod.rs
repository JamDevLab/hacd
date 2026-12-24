//! PC commands that HA may trigger (`notify.mobile_app_<pc>` with `message: command_*`).
//! Pure: maps untrusted input to a validated [`Action`] or a rejection. Running it is
//! `os::command`. Rules: every built-in is off until the user enables it, custom programs
//! come only from the local allowlist, and nothing from HA ever reaches a shell.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

mod allowlist;
pub use allowlist::*;

const MAX_URL_LEN: usize = 500; // push.rs cuts fields at 512, so longer input was truncated
const MAX_DEVICE_NAME: usize = 128;

/// Which built-in commands the user switched on. All off by default.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EnabledCommands {
    pub lock: bool,
    pub sleep: bool,
    pub shutdown: bool,
    pub restart: bool,
    pub volume: bool,
    pub mute: bool,
    pub open_url: bool,
    pub unmute: bool,
    pub hibernate: bool,
    pub logoff: bool,
    pub monitor_off: bool,
    pub media: bool,
    pub resend_sensors: bool,
    pub sound: bool,
    pub keep_awake: bool,
    pub audio_output: bool,
    pub audio_input: bool,
    pub app_volume: bool,
    pub brightness: bool,
}

impl EnabledCommands {
    /// The `command_*` messages HA may send now, for the integration to build its entities.
    pub fn messages(&self) -> Vec<&'static str> {
        let groups: [(bool, &[&'static str]); 18] = [
            (self.lock, &["command_lock"]),
            (self.sleep, &["command_sleep"]),
            (self.shutdown, &["command_shutdown"]),
            (self.restart, &["command_restart"]),
            (self.volume, &["command_volume"]),
            (self.mute, &["command_mute"]),
            (self.unmute, &["command_unmute"]),
            (self.open_url, &["command_open_url"]),
            (self.hibernate, &["command_hibernate"]),
            (self.logoff, &["command_logoff"]),
            (
                self.monitor_off,
                &["command_monitor_off", "command_monitor_on"],
            ),
            (
                self.media,
                &[
                    "command_media_play_pause",
                    "command_media_next",
                    "command_media_previous",
                    "command_media_stop",
                ],
            ),
            (
                self.sound,
                &["command_play_sound", "command_stop_sound", "command_tts"],
            ),
            (
                self.keep_awake,
                &["command_keep_awake", "command_allow_sleep"],
            ),
            (self.audio_output, &["command_audio_output"]),
            (self.audio_input, &["command_audio_input"]),
            (self.app_volume, &["command_app_volume"]),
            (self.brightness, &["command_brightness"]),
        ];
        groups
            .iter()
            .filter(|(on, _)| *on)
            .flat_map(|(_, names)| names.iter().copied())
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MediaKey {
    PlayPause,
    Next,
    Previous,
    Stop,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Lock,
    Sleep,
    Shutdown,
    Restart,
    SetVolume(u8),
    Mute,
    Unmute,
    Hibernate,
    Logoff,
    MonitorOff,
    MonitorOn,
    Media(MediaKey),
    /// No OS call: the sensor loop sends every value again.
    ResendSensors,
    /// An HA-hosted audio file (path or URL), fetched and played by the app.
    PlaySound(String),
    StopSound,
    /// HA turns the text into speech, the app plays the file. The text never reaches the OS.
    Speak {
        text: String,
        engine: Option<String>,
        language: Option<String>,
    },
    /// Hold the PC awake until `AllowSleep` or until the app quits.
    KeepAwake,
    AllowSleep,
    /// Make the output device whose name matches the default.
    AudioOutput(String),
    /// The same for the microphone.
    AudioInput(String),
    /// Volume of one running program. The name is only compared with the running ones.
    AppVolume {
        name: String,
        level: u8,
    },
    /// Every screen that can be dimmed, in percent.
    Brightness(u8),
    OpenUrl(String),
    Run {
        program: String,
        args: Vec<String>,
    },
}

impl Action {
    /// Shutdown, restart and log off wait for a cancelable countdown first.
    pub fn is_destructive(&self) -> bool {
        matches!(self, Action::Shutdown | Action::Restart | Action::Logoff)
    }

    /// Media and volume keys are pressed in quick succession (pause, then play), so they skip
    /// the rate limit; each press is harmless.
    pub fn is_rate_limited(&self) -> bool {
        !matches!(
            self,
            Action::Media(_)
                | Action::SetVolume(_)
                | Action::AppVolume { .. }
                | Action::Brightness(_)
                | Action::Mute
                | Action::Unmute
                | Action::PlaySound(_)
                | Action::StopSound
                | Action::Speak { .. }
                | Action::KeepAwake
                | Action::AllowSleep
        )
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum Rejection {
    #[error("unknown command")]
    Unknown,
    #[error("command is disabled in the app settings")]
    Disabled,
    #[error("invalid data: {0}")]
    InvalidData(&'static str),
    #[error("id is not in the local allowlist")]
    NotInAllowlist,
    #[error("rate limited")]
    RateLimited,
}

/// Validates one command from HA. `data` is the sanitized object from `ha::push`.
pub fn resolve(
    name: &str,
    data: &Value,
    enabled: &EnabledCommands,
    allowlist: &[CustomAction],
) -> Result<Action, Rejection> {
    let on = |flag: bool, action: Action| {
        if flag {
            Ok(action)
        } else {
            Err(Rejection::Disabled)
        }
    };
    match name {
        "command_lock" => on(enabled.lock, Action::Lock),
        "command_sleep" => on(enabled.sleep, Action::Sleep),
        "command_shutdown" => on(enabled.shutdown, Action::Shutdown),
        "command_restart" => on(enabled.restart, Action::Restart),
        "command_mute" => on(enabled.mute, Action::Mute),
        "command_unmute" => on(enabled.unmute, Action::Unmute),
        "command_hibernate" => on(enabled.hibernate, Action::Hibernate),
        "command_logoff" => on(enabled.logoff, Action::Logoff),
        "command_monitor_off" => on(enabled.monitor_off, Action::MonitorOff),
        "command_monitor_on" => on(enabled.monitor_off, Action::MonitorOn),
        "command_media_play_pause" => on(enabled.media, Action::Media(MediaKey::PlayPause)),
        "command_media_next" => on(enabled.media, Action::Media(MediaKey::Next)),
        "command_media_previous" => on(enabled.media, Action::Media(MediaKey::Previous)),
        "command_media_stop" => on(enabled.media, Action::Media(MediaKey::Stop)),
        "command_resend_sensors" => on(enabled.resend_sensors, Action::ResendSensors),
        "command_keep_awake" => on(enabled.keep_awake, Action::KeepAwake),
        "command_allow_sleep" => on(enabled.keep_awake, Action::AllowSleep),
        "command_audio_output" => {
            if !enabled.audio_output {
                return Err(Rejection::Disabled);
            }
            Ok(Action::AudioOutput(plain_name(data)?))
        }
        "command_audio_input" => {
            if !enabled.audio_input {
                return Err(Rejection::Disabled);
            }
            Ok(Action::AudioInput(plain_name(data)?))
        }
        "command_app_volume" => {
            if !enabled.app_volume {
                return Err(Rejection::Disabled);
            }
            Ok(Action::AppVolume {
                name: plain_name(data)?,
                level: level(data)?,
            })
        }
        "command_brightness" => {
            if !enabled.brightness {
                return Err(Rejection::Disabled);
            }
            Ok(Action::Brightness(level(data)?))
        }
        "command_stop_sound" => on(enabled.sound, Action::StopSound),
        "command_play_sound" => {
            if !enabled.sound {
                return Err(Rejection::Disabled);
            }
            let raw = data["url"]
                .as_str()
                .ok_or(Rejection::InvalidData("url is missing"))?;
            if raw.len() > MAX_URL_LEN || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
                return Err(Rejection::InvalidData("url is too long or has whitespace"));
            }
            Ok(Action::PlaySound(raw.into()))
        }
        "command_tts" => {
            if !enabled.sound {
                return Err(Rejection::Disabled);
            }
            let text = data["text"]
                .as_str()
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .ok_or(Rejection::InvalidData("text is missing"))?;
            Ok(Action::Speak {
                text: text.into(),
                engine: name_field(data, "engine", "engine is not a valid name")?,
                language: name_field(data, "language", "language is not a valid code")?,
            })
        }
        "command_volume" => {
            if !enabled.volume {
                return Err(Rejection::Disabled);
            }
            Ok(Action::SetVolume(level(data)?))
        }
        "command_open_url" => {
            if !enabled.open_url {
                return Err(Rejection::Disabled);
            }
            let raw = data["url"]
                .as_str()
                .ok_or(Rejection::InvalidData("url is missing"))?;
            // The url parser silently drops tabs and newlines, so refuse them up front.
            if raw.len() > MAX_URL_LEN || raw.chars().any(|c| c.is_control() || c.is_whitespace()) {
                return Err(Rejection::InvalidData("url is too long or has whitespace"));
            }
            let url = url::Url::parse(raw)
                .ok()
                .filter(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
                .ok_or(Rejection::InvalidData("url must be http or https"))?;
            Ok(Action::OpenUrl(url.into()))
        }
        "command_run" => {
            let id = data["id"]
                .as_str()
                .ok_or(Rejection::InvalidData("id is missing"))?;
            own_command(allowlist, id)
        }
        _ => Err(Rejection::Unknown),
    }
}

/// Only a JSON integer: no strings, no fractions.
fn level(data: &Value) -> Result<u8, Rejection> {
    data["level"]
        .as_u64()
        .filter(|l| *l <= 100)
        .map(|l| l as u8)
        .ok_or(Rejection::InvalidData(
            "level must be an integer from 0 to 100",
        ))
}

/// A device or program name, only ever compared with the names the OS lists.
fn plain_name(data: &Value) -> Result<String, Rejection> {
    data["name"]
        .as_str()
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.len() <= MAX_DEVICE_NAME)
        .filter(|n| !n.chars().any(char::is_control))
        .map(Into::into)
        .ok_or(Rejection::InvalidData("name is missing or too long"))
}

/// An optional short identifier such as `tts.piper` or `de-DE`.
fn name_field(data: &Value, key: &str, error: &'static str) -> Result<Option<String>, Rejection> {
    let valid = |s: &&str| {
        (1..=100).contains(&s.len())
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    match &data[key] {
        Value::Null => Ok(None),
        v => v
            .as_str()
            .filter(valid)
            .map(|s| Some(s.into()))
            .ok_or(Rejection::InvalidData(error)),
    }
}

#[cfg(test)]
mod tests;
