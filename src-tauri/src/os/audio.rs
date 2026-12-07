//! Volume and mute state of the default output device.

use super::OsError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeReading {
    pub percent: u8,
    pub muted: bool,
}

pub trait Audio: Send {
    fn read(&mut self) -> Result<VolumeReading, OsError>;
}

pub struct SystemAudio;

#[cfg(any(windows, target_os = "linux", test))]
fn reading_from_scalar(scalar: f32, muted: bool) -> VolumeReading {
    VolumeReading {
        percent: (scalar * 100.0).round().clamp(0.0, 100.0) as u8,
        muted,
    }
}

/// `wpctl get-volume` prints `Volume: 0.40` or `Volume: 0.40 [MUTED]`.
#[cfg(any(target_os = "linux", test))]
fn parse_wpctl(output: &str) -> Option<VolumeReading> {
    let rest = output.trim().strip_prefix("Volume:")?;
    let mut parts = rest.split_whitespace();
    let scalar: f32 = parts.next()?.parse().ok()?;
    Some(reading_from_scalar(scalar, parts.next() == Some("[MUTED]")))
}

#[cfg(windows)]
impl Audio for SystemAudio {
    fn read(&mut self) -> Result<VolumeReading, OsError> {
        let (scalar, muted) = super::volume::read()?;
        Ok(reading_from_scalar(scalar, muted))
    }
}

/// Linux: PipeWire's `wpctl` (same tool the volume command uses).
#[cfg(target_os = "linux")]
impl Audio for SystemAudio {
    fn read(&mut self) -> Result<VolumeReading, OsError> {
        let out = std::process::Command::new("wpctl")
            .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
            .output()
            .map_err(|_| OsError::Unsupported("wpctl not available"))?;
        parse_wpctl(&String::from_utf8_lossy(&out.stdout))
            .ok_or(OsError::Unsupported("wpctl output not understood"))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
impl Audio for SystemAudio {
    fn read(&mut self) -> Result<VolumeReading, OsError> {
        Err(OsError::Unsupported("volume"))
    }
}

/// `None` behaves like an unsupported OS.
#[cfg(test)]
pub struct MockAudio(pub Option<VolumeReading>);

#[cfg(test)]
impl Audio for MockAudio {
    fn read(&mut self) -> Result<VolumeReading, OsError> {
        self.0.ok_or(OsError::Unsupported("volume"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(percent: u8, muted: bool) -> Option<VolumeReading> {
        Some(VolumeReading { percent, muted })
    }

    #[test]
    fn parses_wpctl_output() {
        assert_eq!(parse_wpctl("Volume: 0.40\n"), r(40, false));
        assert_eq!(parse_wpctl("Volume: 0.40 [MUTED]\n"), r(40, true));
        assert_eq!(parse_wpctl("Volume: 1.30\n"), r(100, false));
        assert_eq!(parse_wpctl("Could not connect"), None);
        assert_eq!(parse_wpctl("Volume: loud"), None);
    }
}
