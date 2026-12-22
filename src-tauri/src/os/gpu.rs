//! GPU temperature and load without drivers or services: AMD via sysfs (Linux), NVIDIA via
//! `nvidia-smi` (Linux and Windows, ships with the driver), other vendors on Windows via
//! `gpu_counters` (load only).

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GpuReading {
    pub temp_c: Option<f32>,
    pub load_percent: Option<f32>,
}

pub trait GpuInfo: Send {
    /// `None` if no supported GPU is found.
    fn read(&mut self) -> Option<GpuReading>;
}

/// First line of `nvidia-smi --query-gpu=temperature.gpu,utilization.gpu --format=csv,noheader,nounits`.
/// Fields that are `[N/A]` become `None`; a line with neither value gives `None`.
pub fn parse_nvidia_csv(out: &str) -> Option<GpuReading> {
    let mut f = out
        .lines()
        .next()?
        .split(',')
        .map(|v| v.trim().parse().ok());
    let r = GpuReading {
        temp_c: f.next()?,
        load_percent: f.next()?,
    };
    (r.temp_c.is_some() || r.load_percent.is_some()).then_some(r)
}

/// hwmon `temp1_input`: millidegrees Celsius.
pub fn parse_millidegrees(s: &str) -> Option<f32> {
    s.trim().parse::<f32>().ok().map(|m| m / 1000.0)
}

/// amdgpu `gpu_busy_percent`: integer 0..=100.
pub fn parse_percent(s: &str) -> Option<f32> {
    s.trim()
        .parse::<f32>()
        .ok()
        .filter(|p| (0.0..=100.0).contains(p))
}

const NVIDIA_SMI_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// Stdout of a successful run, or `None` on failure or timeout (a hung driver must not stall sensors).
pub(super) fn output_with_timeout(
    mut cmd: std::process::Command,
    limit: std::time::Duration,
) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    // Reading in a thread keeps a full pipe from blocking the child while we poll.
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        let _ = (&mut stdout).take(64 * 1024).read_to_string(&mut out);
        out
    });
    let start = std::time::Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if start.elapsed() < limit => {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let out = reader.join().unwrap_or_default();
    ok.then_some(out)
}

#[derive(Default)]
pub struct SystemGpu {
    nvidia_missing: bool,
    logged_missing: bool,
    /// Outer `None`: not tried yet. Inner `None`: this Windows has no GPU counters.
    #[cfg(windows)]
    engines: Option<Option<super::gpu_counters::EngineLoad>>,
}

impl SystemGpu {
    #[cfg(windows)]
    fn counters(&mut self) -> Option<GpuReading> {
        let load = self
            .engines
            .get_or_insert_with(super::gpu_counters::EngineLoad::open)
            .as_mut()?
            .read()?;
        Some(GpuReading {
            temp_c: None,
            load_percent: Some(load),
        })
    }

    #[cfg(not(windows))]
    fn counters(&mut self) -> Option<GpuReading> {
        None
    }

    fn nvidia(&mut self) -> Option<GpuReading> {
        if self.nvidia_missing {
            return None;
        }
        let mut cmd = std::process::Command::new("nvidia-smi");
        cmd.args([
            "--query-gpu=temperature.gpu,utilization.gpu",
            "--format=csv,noheader,nounits",
        ]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash
        }
        match output_with_timeout(cmd, NVIDIA_SMI_TIMEOUT) {
            Some(out) => parse_nvidia_csv(&out),
            None => {
                self.nvidia_missing = true; // not retried until restart
                None
            }
        }
    }
}

/// `/sys/class/drm/card*/device/gpu_busy_percent` and `hwmon/hwmon*/temp1_input` of that device.
#[cfg(target_os = "linux")]
fn amd_sysfs() -> Option<GpuReading> {
    use std::fs::read_to_string;
    for card in std::fs::read_dir("/sys/class/drm").ok()?.flatten() {
        let dev = card.path().join("device");
        let Some(load) = read_to_string(dev.join("gpu_busy_percent"))
            .ok()
            .and_then(|s| parse_percent(&s))
        else {
            continue;
        };
        let temp_c = std::fs::read_dir(dev.join("hwmon"))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .find_map(|h| parse_millidegrees(&read_to_string(h.path().join("temp1_input")).ok()?));
        return Some(GpuReading {
            temp_c,
            load_percent: Some(load),
        });
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn amd_sysfs() -> Option<GpuReading> {
    None
}

impl GpuInfo for SystemGpu {
    fn read(&mut self) -> Option<GpuReading> {
        let r = amd_sysfs()
            .or_else(|| self.nvidia())
            .or_else(|| self.counters());
        if r.is_none() && !self.logged_missing {
            self.logged_missing = true;
            log::info!("no supported GPU found (AMD sysfs, nvidia-smi or Windows counters)");
        }
        r
    }
}

#[cfg(test)]
pub struct MockGpu(pub Option<GpuReading>);

#[cfg(test)]
impl GpuInfo for MockGpu {
    fn read(&mut self) -> Option<GpuReading> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn hung_command_is_killed_after_the_limit() {
        use std::process::Command;
        use std::time::{Duration, Instant};
        let mut slow = Command::new("sleep");
        slow.arg("10");
        let t = Instant::now();
        assert_eq!(
            super::output_with_timeout(slow, Duration::from_millis(200)),
            None
        );
        assert!(t.elapsed() < Duration::from_secs(5));
        let mut quick = Command::new("echo");
        quick.arg("42, 7");
        let out = super::output_with_timeout(quick, Duration::from_secs(5));
        assert_eq!(out.as_deref(), Some("42, 7\n"));
    }

    use super::*;

    #[test]
    fn nvidia_line() {
        assert_eq!(
            parse_nvidia_csv("54, 17\n"),
            Some(GpuReading {
                temp_c: Some(54.0),
                load_percent: Some(17.0)
            })
        );
    }

    #[test]
    fn nvidia_na_and_garbage() {
        let r = parse_nvidia_csv("[N/A], 5").unwrap();
        assert_eq!((r.temp_c, r.load_percent), (None, Some(5.0)));
        assert_eq!(parse_nvidia_csv("[N/A], [N/A]"), None);
        assert_eq!(parse_nvidia_csv("NVIDIA-SMI has failed"), None);
        assert_eq!(parse_nvidia_csv(""), None);
    }

    #[test]
    fn sysfs_values() {
        assert_eq!(parse_millidegrees("47000\n"), Some(47.0));
        assert_eq!(parse_percent("33\n"), Some(33.0));
        assert_eq!(parse_percent("250"), None);
        assert_eq!(parse_percent("x"), None);
    }
}
