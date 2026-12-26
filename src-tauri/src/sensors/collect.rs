//! Reads only what the user switched on and builds the sensor payloads.

use super::SensorToggles;
use super::desktop::{
    active_window_sensors, audio_playing_sensor, fullscreen_sensor, locked_sensor, monitor_sensor,
    volume_sensors,
};
use super::extra::{
    ExtraSensors, bluetooth_sensor, disk_sensors, interface_sensors, process_sensor,
    service_sensor, title_sensor, window_sensor,
};
use super::hardware::{cpu_temperature_sensor, gpu_sensors};
use super::media::now_playing_sensor;
use super::network::{local_ip_sensor, rate_sensors, vpn_sensor};
use super::power::battery_sensors;
use super::presence::{camera_sensor, idle_sensors, microphone_sensor};
use super::system::{disk_sensor, system_sensors};
use super::upkeep::{print_jobs_sensor, restart_sensor, updates_sensor};
use super::wifi::{lost_wifi_sensors, wifi_sensors};
use crate::ha::webhook::Sensor;
use crate::os::audio::{Audio, SystemAudio};
use crate::os::battery::{BatteryInfo, SystemBattery};
use crate::os::bluetooth::{Bluetooth, SystemBluetooth};
use crate::os::cpu_temp::{CpuTemperature, SysinfoCpuTemp};
use crate::os::disk::{DiskUsage, SysinfoDisks};
use crate::os::fullscreen::{Fullscreen, SystemFullscreen};
use crate::os::gpu::{GpuInfo, SystemGpu};
use crate::os::idle::{IdleTime, SystemIdle};
use crate::os::media::{NowPlaying, SystemMedia};
use crate::os::monitor::{MonitorPower, SystemMonitor};
use crate::os::network::{NetworkInfo, SysinfoNetwork};
use crate::os::presence::{Presence, SystemPresence};
use crate::os::process::{Processes, SystemProcesses};
use crate::os::session::{Session, SystemSession};
use crate::os::upkeep::{SystemUpkeep, Upkeep};
use crate::os::wifi::{SystemWifi, WifiInfo};
use crate::os::window::{ActiveWindow, SystemWindow};
use crate::os::{OsError, SysinfoSystem, SystemInfo};

/// All OS readers. A sensor whose reader fails or finds no hardware is simply left out.
pub struct Sources {
    pub system: Box<dyn SystemInfo>,
    pub idle: Box<dyn IdleTime>,
    pub battery: Box<dyn BatteryInfo>,
    pub disk: Box<dyn DiskUsage>,
    pub cpu_temp: Box<dyn CpuTemperature>,
    pub gpu: Box<dyn GpuInfo>,
    pub network: Box<dyn NetworkInfo>,
    pub wifi: Box<dyn WifiInfo>,
    pub presence: Box<dyn Presence>,
    pub session: Box<dyn Session>,
    pub monitor: Box<dyn MonitorPower>,
    pub fullscreen: Box<dyn Fullscreen>,
    pub window: Box<dyn ActiveWindow>,
    pub audio: Box<dyn Audio>,
    pub media: Box<dyn NowPlaying>,
    pub processes: Box<dyn Processes>,
    pub upkeep: Box<dyn Upkeep>,
    pub bluetooth: Box<dyn Bluetooth>,
    pub extra: ExtraSensors,
    /// A Wi-Fi was connected in this run.
    pub wifi_seen: bool,
}

impl Sources {
    pub fn real() -> Result<Self, OsError> {
        Ok(Self {
            system: Box::new(SysinfoSystem::new()?),
            idle: Box::new(SystemIdle),
            battery: Box::new(SystemBattery),
            disk: Box::new(SysinfoDisks::new()?),
            cpu_temp: Box::new(SysinfoCpuTemp::default()),
            gpu: Box::new(SystemGpu::default()),
            network: Box::new(SysinfoNetwork::new()?),
            wifi: Box::new(SystemWifi),
            presence: Box::new(SystemPresence),
            session: Box::new(SystemSession),
            monitor: Box::new(SystemMonitor),
            fullscreen: Box::new(SystemFullscreen),
            window: Box::new(SystemWindow),
            audio: Box::new(SystemAudio),
            media: Box::new(SystemMedia),
            processes: Box::new(SystemProcesses),
            upkeep: Box::new(SystemUpkeep),
            bluetooth: Box::new(SystemBluetooth),
            extra: ExtraSensors::default(),
            wifi_seen: false,
        })
    }

    /// Which disk and interface to read; empty = defaults (system drive, all interfaces).
    pub fn select(&mut self, disk_mount: &str, interface: &str, extra: &ExtraSensors) {
        self.extra = extra.clone();
        self.disk.select(disk_mount);
        self.network.select(interface);
    }

    /// Enabled sensors that this system can report. `slow` adds everything except camera and
    /// microphone and now playing, which are cheap to poll and always included when enabled.
    pub fn collect(&mut self, on: &SensorToggles, slow: bool) -> Vec<Sensor> {
        let wants = |ids: &[&str]| ids.iter().any(|id| on.is_on(id));
        let mut out = Vec::new();
        // Switched on by being in the list, not by a toggle.
        let mut extras = Vec::new();
        if slow {
            if wants(&["cpu_usage", "memory_usage", "last_boot"]) {
                out.extend(system_sensors(&self.system.read()));
            }
            if wants(&["disk_usage"]) {
                out.extend(self.disk.system_disk().map(|d| disk_sensor(&d)));
            }
            if wants(&["cpu_temperature"]) {
                out.extend(self.cpu_temp.celsius().map(cpu_temperature_sensor));
            }
            if wants(&["gpu_temperature", "gpu_load"]) {
                out.extend(self.gpu.read().iter().flat_map(gpu_sensors));
            }
            if wants(&["battery_level", "battery_charging"])
                && let Ok(Some(b)) = self.battery.read()
            {
                out.extend(battery_sensors(&b));
            }
            if wants(&["local_ip"]) {
                out.extend(self.network.local_ipv4().map(local_ip_sensor));
            }
            if wants(&["network_received", "network_sent"]) || !self.extra.interfaces.is_empty() {
                let (selected, extra) = self.network.rates(&self.extra.interfaces);
                out.extend(rate_sensors(&selected));
                for (name, rates) in self.extra.interfaces.iter().zip(extra) {
                    extras.extend(interface_sensors(name, rates));
                }
            }
            if !self.extra.disks.is_empty() {
                let readings = self.disk.mounts(&self.extra.disks);
                let disks = self.extra.disks.iter().zip(readings);
                extras.extend(disks.map(|(mount, d)| disk_sensors(mount, d)));
            }
            if !self.extra.processes.is_empty() {
                let running = self.processes.names();
                let programs = self.extra.processes.iter();
                extras.extend(programs.map(|p| process_sensor(p, &running)));
            }
            for name in &self.extra.services {
                extras.push(service_sensor(name, self.upkeep.service_running(name)));
            }
            if !self.extra.windows.is_empty() {
                let open = self.window.programs();
                extras.extend(self.extra.windows.iter().map(|p| window_sensor(p, &open)));
            }
            if !self.extra.bluetooth.is_empty() {
                let devices = self.bluetooth.devices();
                let chosen = self.extra.bluetooth.iter();
                extras.extend(chosen.map(|n| bluetooth_sensor(n, devices.as_ref())));
            }
            if wants(&["pending_updates"]) {
                out.extend(self.upkeep.pending_updates().map(updates_sensor));
            }
            if wants(&["restart_required"])
                && let Ok(v) = self.upkeep.restart_required()
            {
                out.push(restart_sensor(v));
            }
            if wants(&["print_jobs"])
                && let Ok(n) = self.upkeep.print_jobs()
            {
                out.push(print_jobs_sensor(n));
            }
            if wants(&["vpn_active"]) {
                out.push(vpn_sensor(self.network.vpn_active()));
            }
            if wants(&["wifi_ssid", "wifi_signal"])
                && let Ok(w) = self.wifi.read()
            {
                self.wifi_seen |= w.is_some();
                match w {
                    Some(w) => out.extend(wifi_sensors(&w)),
                    // Without an update HA would show the old network for good.
                    None if self.wifi_seen => out.extend(lost_wifi_sensors()),
                    None => {}
                }
            }
            if wants(&["idle_time", "user_active"])
                && let Ok(secs) = self.idle.idle_seconds()
            {
                out.extend(idle_sensors(secs));
            }
            if wants(&["session_locked"])
                && let Ok(locked) = self.session.is_locked()
            {
                out.push(locked_sensor(locked));
            }
            if wants(&["monitor_on"])
                && let Ok(on) = self.monitor.is_on()
            {
                out.push(monitor_sensor(on));
            }
            if wants(&["fullscreen_app"])
                && let Ok(full) = self.fullscreen.is_fullscreen()
            {
                out.push(fullscreen_sensor(full));
            }
            if wants(&["active_window", "active_window_title"]) || !self.extra.titles.is_empty() {
                let w = self.window.read().ok();
                let title = w.as_ref().map(|w| w.title.as_str());
                extras.extend(self.extra.titles.iter().map(|t| title_sensor(t, title)));
                out.extend(w.iter().flat_map(active_window_sensors));
            }
            if wants(&["volume_level", "volume_muted"])
                && let Ok(v) = self.audio.read()
            {
                out.extend(volume_sensors(&v));
            }
        }
        if on.is_on("camera_in_use")
            && let Ok(v) = self.presence.camera_in_use()
        {
            out.push(camera_sensor(v));
        }
        if on.is_on("microphone_in_use")
            && let Ok(v) = self.presence.microphone_in_use()
        {
            out.push(microphone_sensor(v));
        }
        if on.is_on("audio_playing")
            && let Ok(v) = self.audio.playing()
        {
            out.push(audio_playing_sensor(v));
        }
        if on.is_on("now_playing")
            && let Ok(m) = self.media.read()
        {
            out.push(now_playing_sensor(m.as_ref()));
        }
        out.retain(|s| on.is_on(s.unique_id));
        out.extend(extras);
        out
    }

    /// Ids this system can report, independent of what is switched on (for the sensor list).
    pub fn available_ids(&mut self) -> Vec<&'static str> {
        let mut on = SensorToggles::all_on();
        // Opening the page must not start an update search.
        on.set("pending_updates", false);
        let mut ids: Vec<_> = self
            .collect(&on, true)
            .iter()
            .map(|s| s.unique_id)
            .collect();
        ids.extend(self.upkeep.counts_updates().then_some("pending_updates"));
        ids.extend(super::NETWORK_PROBES);
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::os::SystemReading;
    use crate::os::audio::{MockAudio, VolumeReading};
    use crate::os::battery::{BatteryReading, MockBattery};
    use crate::os::bluetooth::MockBluetooth;
    use crate::os::cpu_temp::MockCpuTemp;
    use crate::os::disk::{DiskReading, MockDisk};
    use crate::os::fullscreen::MockFullscreen;
    use crate::os::gpu::{GpuReading, MockGpu};
    use crate::os::idle::MockIdle;
    use crate::os::media::MockMedia;
    use crate::os::monitor::MockMonitor;
    use crate::os::network::{MockNetwork, NetRates};
    use crate::os::presence::MockPresence;
    use crate::os::process::MockProcesses;
    use crate::os::session::MockSession;
    use crate::os::upkeep::MockUpkeep;
    use crate::os::wifi::{MockWifi, WifiReading};
    use crate::os::window::{MockWindow, WindowInfo};

    struct FixedSystem;
    impl SystemInfo for FixedSystem {
        fn read(&mut self) -> SystemReading {
            SystemReading {
                cpu_percent: 1.0,
                memory_used_percent: 2.0,
                boot_time: Some(0),
            }
        }
    }

    fn sources() -> Sources {
        Sources {
            system: Box::new(FixedSystem),
            idle: Box::new(MockIdle(Some(10))),
            battery: Box::new(MockBattery(Some(BatteryReading {
                percent: 50,
                charging: false,
            }))),
            disk: Box::new(MockDisk(Some(DiskReading {
                total_bytes: 100,
                free_bytes: 40,
            }))),
            cpu_temp: Box::new(MockCpuTemp(Some(50.0))),
            gpu: Box::new(MockGpu(Some(GpuReading {
                temp_c: Some(60.0),
                load_percent: Some(10.0),
            }))),
            network: Box::new(MockNetwork {
                ip: Some([10, 0, 0, 2].into()),
                rates: NetRates {
                    received_kbps: 1.0,
                    sent_kbps: 2.0,
                },
                vpn: false,
            }),
            wifi: Box::new(MockWifi(Some(WifiReading {
                ssid: "Home".into(),
                signal_percent: 70,
            }))),
            presence: Box::new(MockPresence {
                camera: Some(true),
                microphone: Some(false),
            }),
            session: Box::new(MockSession(Some(false))),
            monitor: Box::new(MockMonitor(Some(true))),
            fullscreen: Box::new(MockFullscreen(Some(false))),
            window: Box::new(MockWindow(Some(WindowInfo {
                title: "Doc".into(),
                process: "app.exe".into(),
            }))),
            audio: Box::new(MockAudio(Some(VolumeReading {
                percent: 40,
                muted: false,
            }))),
            media: Box::new(MockMedia(Some(None))),
            processes: Box::new(MockProcesses(vec!["steam.exe"])),
            upkeep: Box::new(MockUpkeep {
                updates: Some(3),
                restart: Some(false),
                jobs: Some(0),
                running_service: "Spooler",
            }),
            bluetooth: Box::new(MockBluetooth(vec![("Buds", true)])),
            extra: ExtraSensors::default(),
            wifi_seen: false,
        }
    }

    fn ids(v: &[Sensor]) -> Vec<&str> {
        v.iter().map(|s| s.unique_id).collect()
    }

    #[test]
    fn defaults_read_only_the_old_three() {
        let v = sources().collect(&SensorToggles::default(), true);
        assert_eq!(ids(&v), ["cpu_usage", "memory_usage", "last_boot"]);
    }

    #[test]
    fn everything_on_gives_every_catalog_sensor() {
        let mut s = sources();
        let mut got = s.available_ids();
        got.sort();
        let mut want: Vec<_> = super::super::CATALOG.iter().map(|d| d.id).collect();
        want.sort();
        assert_eq!(got, want);
    }

    #[test]
    fn extra_targets_are_sent_without_a_toggle() {
        let mut s = sources();
        s.extra = ExtraSensors {
            windows: vec!["app".into()],
            bluetooth: vec!["Buds".into()],
            titles: vec!["doc".into()],
            disks: vec!["D:\\".into()],
            interfaces: vec!["eth0".into()],
            processes: vec!["Steam".into(), "obs64".into()],
            services: vec!["Spooler".into()],
        };
        let mut t = SensorToggles::default();
        for id in ["cpu_usage", "memory_usage", "last_boot"] {
            t.set(id, false);
        }
        let v = s.collect(&t, true);
        assert_eq!(
            ids(&v),
            [
                "network_received_eth0",
                "network_sent_eth0",
                "disk_usage_d",
                "process_steam",
                "process_obs64",
                "service_spooler",
                "window_app",
                "bluetooth_buds",
                "title_doc"
            ]
        );
        assert_eq!(v[6].state, serde_json::json!(true));
        assert_eq!(v[7].state, serde_json::json!(true));
        assert_eq!(v[8].state, serde_json::json!(true));
        assert_eq!(v[3].state, serde_json::json!(true));
        assert_eq!(v[4].state, serde_json::json!(false));
        assert!(s.collect(&t, false).is_empty());
    }

    #[test]
    fn single_toggle_returns_only_that_sensor() {
        let mut t = SensorToggles::default();
        t.set("cpu_usage", false);
        t.set("memory_usage", false);
        t.set("last_boot", false);
        t.set("battery_charging", true);
        assert_eq!(ids(&sources().collect(&t, true)), ["battery_charging"]);
    }

    #[test]
    fn title_leaves_the_pc_only_with_its_own_switch() {
        let mut t = SensorToggles::default();
        for d in super::super::CATALOG {
            t.set(d.id, d.id == "active_window");
        }
        let mut s = sources();
        s.extra.titles = vec!["doc".into()];
        let v = s.collect(&t, true);
        assert_eq!(ids(&v), ["active_window", "title_doc"]);
        assert!(!serde_json::to_string(&v).unwrap().contains("Doc"));
        t.set("active_window_title", true);
        assert_eq!(s.collect(&t, true)[1].state, serde_json::json!("Doc"));
    }

    #[test]
    fn fast_round_only_reads_the_fast_sensors() {
        let mut t = SensorToggles::all_on();
        t.set("microphone_in_use", false);
        let v = sources().collect(&t, false);
        assert_eq!(ids(&v), ["camera_in_use", "audio_playing", "now_playing"]);
        assert_eq!(v[0].state, serde_json::json!(true));
    }

    #[test]
    fn a_lost_wifi_becomes_unavailable_but_no_wifi_at_all_is_left_out() {
        let mut t = SensorToggles::default();
        for d in super::super::CATALOG {
            t.set(d.id, d.id.starts_with("wifi_"));
        }
        let mut s = sources();
        let connected = std::mem::replace(&mut s.wifi, Box::new(MockWifi(None)));
        assert!(s.collect(&t, true).is_empty());
        s.wifi = connected;
        assert_eq!(s.collect(&t, true)[0].state, serde_json::json!("Home"));
        s.wifi = Box::new(MockWifi(None));
        let v = s.collect(&t, true);
        assert_eq!(ids(&v), ["wifi_ssid", "wifi_signal"]);
        assert!(v.iter().all(|s| s.state == "unavailable"));
    }

    #[test]
    fn unsupported_and_missing_hardware_are_left_out() {
        let mut s = sources();
        s.idle = Box::new(MockIdle(None));
        s.battery = Box::new(MockBattery(None));
        s.disk = Box::new(MockDisk(None));
        s.cpu_temp = Box::new(MockCpuTemp(None));
        s.gpu = Box::new(MockGpu(None));
        s.presence = Box::new(MockPresence {
            camera: None,
            microphone: None,
        });
        s.session = Box::new(MockSession(None));
        s.fullscreen = Box::new(MockFullscreen(None));
        s.window = Box::new(MockWindow(None));
        s.audio = Box::new(MockAudio(None));
        s.media = Box::new(MockMedia(None));
        s.upkeep = Box::new(MockUpkeep {
            updates: None,
            restart: None,
            jobs: None,
            running_service: "",
        });
        let got = s.available_ids();
        for id in [
            "session_locked",
            "fullscreen_app",
            "active_window",
            "active_window_title",
            "volume_level",
            "volume_muted",
            "now_playing",
            "idle_time",
            "user_active",
            "battery_level",
            "battery_charging",
            "disk_usage",
            "cpu_temperature",
            "gpu_temperature",
            "gpu_load",
            "camera_in_use",
            "microphone_in_use",
            "pending_updates",
            "restart_required",
            "print_jobs",
        ] {
            assert!(!got.contains(&id), "{id}");
        }
        assert!(got.contains(&"local_ip"));
    }
}
