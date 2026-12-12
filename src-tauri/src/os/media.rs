//! The current media session (what is playing, from which app).

use super::OsError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MediaStatus {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MediaSession {
    pub status: MediaStatus,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Player name (Linux: MPRIS bus name) or app id (Windows).
    pub app: String,
    pub duration_secs: Option<u64>,
}

pub trait NowPlaying: Send {
    /// `None` means no session at all.
    fn read(&mut self) -> Result<Option<MediaSession>, OsError>;
}

pub struct SystemMedia;

/// MPRIS `PlaybackStatus` values.
#[cfg(any(target_os = "linux", test))]
fn status_from_mpris(s: &str) -> MediaStatus {
    match s {
        "Playing" => MediaStatus::Playing,
        "Paused" => MediaStatus::Paused,
        _ => MediaStatus::Stopped,
    }
}

#[cfg(target_os = "linux")]
impl NowPlaying for SystemMedia {
    fn read(&mut self) -> Result<Option<MediaSession>, OsError> {
        linux::read()
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use dbus::arg::{RefArg, Variant};
    use dbus::blocking::Connection;
    use dbus::blocking::stdintf::org_freedesktop_dbus::Properties;
    use std::collections::HashMap;
    use std::time::Duration;

    const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
    const PATH: &str = "/org/mpris/MediaPlayer2";
    type Metadata = HashMap<String, Variant<Box<dyn RefArg>>>;

    /// A plain string, or the first entry of a string array (xesam:artist).
    fn first_string(v: &dyn RefArg) -> String {
        match v.as_str() {
            Some(s) => s.to_string(),
            None => v
                .as_iter()
                .and_then(|mut it| it.next().and_then(|x| x.as_str().map(str::to_string)))
                .unwrap_or_default(),
        }
    }

    /// `mpris:length` is an `x` by spec, but some players send `t`.
    pub(super) fn length_us(v: &dyn RefArg) -> Option<i64> {
        v.as_i64()
            .or_else(|| v.as_u64().and_then(|u| i64::try_from(u).ok()))
    }

    pub fn read() -> Result<Option<MediaSession>, OsError> {
        let conn =
            Connection::new_session().map_err(|_| OsError::Unsupported("no D-Bus session bus"))?;
        let timeout = Duration::from_secs(2);
        let (names,): (Vec<String>,) = conn
            .with_proxy("org.freedesktop.DBus", "/org/freedesktop/DBus", timeout)
            .method_call("org.freedesktop.DBus", "ListNames", ())
            .map_err(|_| OsError::Unsupported("D-Bus not answering"))?;
        let mut best: Option<(MediaStatus, String)> = None;
        for name in names
            .into_iter()
            .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        {
            let proxy = conn.with_proxy(name.as_str(), PATH, timeout);
            let Ok(raw) = proxy.get::<String>(PLAYER, "PlaybackStatus") else {
                continue;
            };
            let status = status_from_mpris(&raw);
            let better = match &best {
                None => true,
                Some((cur, _)) => status == MediaStatus::Playing && *cur != MediaStatus::Playing,
            };
            if better {
                best = Some((status, name));
            }
        }
        let Some((status, name)) = best else {
            return Ok(None);
        };
        let proxy = conn.with_proxy(name.as_str(), PATH, timeout);
        let meta: Metadata = proxy.get(PLAYER, "Metadata").unwrap_or_default();
        let text = |k: &str| meta.get(k).map(|v| first_string(&v.0)).unwrap_or_default();
        Ok(Some(MediaSession {
            status,
            title: text("xesam:title"),
            artist: text("xesam:artist"),
            album: text("xesam:album"),
            app: name
                .trim_start_matches("org.mpris.MediaPlayer2.")
                .to_string(),
            duration_secs: meta
                .get("mpris:length")
                .and_then(|v| length_us(&v.0))
                .filter(|us| *us > 0)
                .map(|us| us as u64 / 1_000_000),
        }))
    }
}

#[cfg(windows)]
impl NowPlaying for SystemMedia {
    fn read(&mut self) -> Result<Option<MediaSession>, OsError> {
        use windows::Media::Control::{
            GlobalSystemMediaTransportControlsSessionManager as Manager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
        };
        use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

        let err = |e: windows::core::Error| OsError::Command(format!("media: {e}"));
        // Ignored on purpose, same reasoning as in os/volume.rs.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let manager = Manager::RequestAsync().map_err(err)?.join().map_err(err)?;
        let Ok(session) = manager.GetCurrentSession() else {
            return Ok(None);
        };
        let status = match session.GetPlaybackInfo().map_err(err)?.PlaybackStatus() {
            Ok(Status::Playing) => MediaStatus::Playing,
            Ok(Status::Paused) => MediaStatus::Paused,
            _ => MediaStatus::Stopped,
        };
        let props = session
            .TryGetMediaPropertiesAsync()
            .map_err(err)?
            .join()
            .map_err(err)?;
        let text = |r: windows::core::Result<windows::core::HSTRING>| {
            r.map(|s| s.to_string()).unwrap_or_default()
        };
        // TimeSpan counts 100 ns ticks.
        let duration_secs = session
            .GetTimelineProperties()
            .and_then(|t| t.EndTime())
            .map(|d| d.Duration / 10_000_000)
            .ok()
            .filter(|s| *s > 0)
            .map(|s| s as u64);
        Ok(Some(MediaSession {
            status,
            title: text(props.Title()),
            artist: text(props.Artist()),
            album: text(props.AlbumTitle()),
            app: text(session.SourceAppUserModelId()),
            duration_secs,
        }))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
impl NowPlaying for SystemMedia {
    fn read(&mut self) -> Result<Option<MediaSession>, OsError> {
        Err(OsError::Unsupported("now playing"))
    }
}

/// Outer `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockMedia(pub Option<Option<MediaSession>>);

#[cfg(test)]
impl NowPlaying for MockMedia {
    fn read(&mut self) -> Result<Option<MediaSession>, OsError> {
        self.0.clone().ok_or(OsError::Unsupported("now playing"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_mpris_status() {
        assert_eq!(status_from_mpris("Playing"), MediaStatus::Playing);
        assert_eq!(status_from_mpris("Paused"), MediaStatus::Paused);
        assert_eq!(status_from_mpris("Stopped"), MediaStatus::Stopped);
        assert_eq!(status_from_mpris("???"), MediaStatus::Stopped);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mpris_length_accepts_signed_and_unsigned() {
        assert_eq!(linux::length_us(&5_000_000_i64), Some(5_000_000));
        assert_eq!(linux::length_us(&5_000_000_u64), Some(5_000_000));
        assert_eq!(linux::length_us(&"x".to_string()), None);
    }
}
