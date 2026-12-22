//! PC commands that HA may trigger (`notify.mobile_app_<pc>` with `message: command_*`).
//! Pure: maps untrusted input to a validated [`Action`] or a rejection. Running it is
//! `os::command`. Rules: every built-in is off until the user enables it, custom programs
//! come only from the local allowlist, and nothing from HA ever reaches a shell.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use thiserror::Error;

const MAX_URL_LEN: usize = 500; // push.rs cuts fields at 512, so longer input was truncated
const MAX_ALLOWLIST: usize = 32;
const MAX_DEVICE_NAME: usize = 128;
const MAX_FIELD: usize = 512;
/// Same command at most once per this long.
pub const RATE_LIMIT: Duration = Duration::from_secs(5);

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
}

impl EnabledCommands {
    /// The `command_*` messages HA may send now, for the integration to build its entities.
    pub fn messages(&self) -> Vec<&'static str> {
        let groups: [(bool, &[&'static str]); 15] = [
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
        ];
        groups
            .iter()
            .filter(|(on, _)| *on)
            .flat_map(|(_, names)| names.iter().copied())
            .collect()
    }
}

/// A user-defined program HA can start by id. Program and args are never taken from HA.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CustomAction {
    pub id: String,
    pub program: String,
    pub args: Vec<String>,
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
            let name = data["name"]
                .as_str()
                .map(str::trim)
                .filter(|n| !n.is_empty() && n.len() <= MAX_DEVICE_NAME)
                .filter(|n| !n.chars().any(char::is_control))
                .ok_or(Rejection::InvalidData("name is missing or too long"))?;
            Ok(Action::AudioOutput(name.into()))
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
            // Only a JSON integer: no strings, no fractions.
            let level =
                data["level"]
                    .as_u64()
                    .filter(|l| *l <= 100)
                    .ok_or(Rejection::InvalidData(
                        "level must be an integer from 0 to 100",
                    ))?;
            Ok(Action::SetVolume(level as u8))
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
            allowlist
                .iter()
                .find(|c| c.id == id)
                .map(|c| Action::Run {
                    program: c.program.clone(),
                    args: c.args.clone(),
                })
                .ok_or(Rejection::NotInAllowlist)
        }
        _ => Err(Rejection::Unknown),
    }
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

/// Strips surrounding whitespace from ids and programs, so a stray space cannot make an id unmatchable.
pub fn trimmed(list: Vec<CustomAction>) -> Vec<CustomAction> {
    list.into_iter()
        .map(|c| CustomAction {
            id: c.id.trim().into(),
            program: c.program.trim().into(),
            args: c.args,
        })
        .collect()
}

/// Checks the allowlist before it is saved: no empty or duplicate ids, sane sizes.
pub fn validate_allowlist(list: &[CustomAction]) -> Result<(), String> {
    if list.len() > MAX_ALLOWLIST {
        return Err(format!("At most {MAX_ALLOWLIST} custom commands."));
    }
    for (i, c) in list.iter().enumerate() {
        if c.id.trim().is_empty() || c.program.trim().is_empty() {
            return Err("Every custom command needs an id and a program.".into());
        }
        let too_long = c.id.len() > MAX_FIELD
            || c.program.len() > MAX_FIELD
            || c.args.iter().any(|a| a.len() > MAX_FIELD);
        if too_long {
            return Err(format!(
                "Custom command \"{}\" has a field that is too long.",
                c.id
            ));
        }
        if list[..i].iter().any(|o| o.id == c.id) {
            return Err(format!("Duplicate custom command id \"{}\".", c.id));
        }
    }
    Ok(())
}

/// Allows the same command only once per [`RATE_LIMIT`]. Time is passed in for tests.
#[derive(Default)]
pub struct RateLimiter {
    last: HashMap<String, Instant>,
}

impl RateLimiter {
    /// True (and remembers `now`) if `key` has not run within the limit.
    pub fn allow(&mut self, key: &str, now: Instant) -> bool {
        if let Some(prev) = self.last.get(key)
            && now.saturating_duration_since(*prev) < RATE_LIMIT
        {
            return false;
        }
        self.last.insert(key.to_string(), now);
        true
    }
}

#[cfg(test)]
mod tests;
