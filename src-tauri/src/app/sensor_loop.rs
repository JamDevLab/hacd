//! Periodic sensor sending: register once, then send only changed values.

use super::status::{Part, set_sensor_status};
use super::util::lock;
use super::{AppState, EVENT_SENSORS, SensorsView, unix_now, windows};
use crate::ha::HaError;
use crate::ha::client::HaClient;
use crate::ha::webhook::{
    not_registered_ids, register_sensor_body, update_location_body, update_sensor_states_body,
};
use crate::ha::ws::resumed_from_sleep;
use crate::os;
use crate::os::audio_devices::Direction;
use crate::os::wifi::{SystemWifi, WifiInfo};
use crate::sensors::capabilities::capabilities_sensor;
use crate::sensors::home;
use crate::sensors::probes;
use crate::sensors::script_runner::ScriptRunner;
use crate::sensors::{ChangeTracker, Registrations, SensorToggles, Sources};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Manager};

pub async fn run(app: AppHandle, client: HaClient, webhook_id: String) {
    let sources = match Sources::real() {
        Ok(s) => s,
        Err(e) => return set_sensor_status(&app, Part::Error(e.to_string())),
    };
    // Readers do blocking OS calls (/proc, registry), so they live in a blocking task per round.
    let mut sources = Some(sources);
    let mut tracker = ChangeTracker::default();
    let mut regs = Registrations::default();
    let mut last_slow: Option<Instant> = None;
    let mut last_toggles = SensorToggles::default();
    let mut last_pick = Default::default();
    let mut last_ok = true;
    let mut scripts = ScriptRunner::default();
    let mut external_ip: Option<(std::net::IpAddr, Instant)> = None;
    let mut outputs: Vec<String> = Vec::new();
    let mut inputs: Vec<String> = Vec::new();
    let mut mac: Option<String> = None;
    let mut sent_home: Option<bool> = None;
    let mut last_location = None;
    loop {
        let (on, pick, slow_every, fast_every, script_defs, commands, location) = {
            let state = app.state::<AppState>();
            let s = lock(&state.settings);
            (
                s.sensors.clone(),
                (
                    s.disk_mount.clone(),
                    s.network_interface.clone(),
                    s.extra_sensors.clone(),
                ),
                Duration::from_secs(u64::from(s.sensor_interval_secs)),
                Duration::from_secs(u64::from(s.sensor_fast_interval_secs)),
                s.script_sensors.clone(),
                s.commands,
                s.report_location.then(|| s.home_wifi.clone()),
            )
        };
        let slow = last_slow.is_none_or(|t| t.elapsed() >= slow_every)
            || on != last_toggles
            || pick != last_pick
            || location != last_location;
        let mut src = match sources.take() {
            Some(s) => s,
            // The previous round panicked and took its readers with it.
            None => match Sources::real() {
                Ok(s) => s,
                Err(e) => return set_sensor_status(&app, Part::Error(e.to_string())),
            },
        };
        let on_read = on.clone();
        let pick_read = pick.clone();
        let read = tauri::async_runtime::spawn_blocking(move || {
            src.select(&pick_read.0, &pick_read.1, &pick_read.2);
            let built = src.collect(&on_read, slow);
            (src, built)
        })
        .await;
        let Ok((src_back, mut built)) = read else {
            log::error!("sensors: reading panicked, skipping this round");
            set_sensor_status(&app, Part::Error("sensor reading failed".into()));
            tokio::time::sleep(slow_every).await;
            continue;
        };
        sources = Some(src_back);
        built.extend(scripts.round(&script_defs).await);
        if slow && on.is_on("connection_latency") {
            built.extend(
                probes::connect_latency(client.base_url())
                    .await
                    .map(probes::latency_sensor),
            );
        }
        if slow && on.is_on("external_ip") {
            if external_ip.is_none_or(|(_, at)| at.elapsed() >= probes::IP_REFRESH) {
                external_ip = probes::external_ip()
                    .await
                    .map(|ip| (ip, Instant::now()))
                    .or(external_ip);
            }
            built.extend(external_ip.map(|(ip, _)| probes::external_ip_sensor(ip)));
        }
        if slow {
            outputs = audio_devices(commands.audio_output, Direction::Output).await;
            inputs = audio_devices(commands.audio_input, Direction::Input).await;
            mac = tauri::async_runtime::spawn_blocking(os::network::local_mac)
                .await
                .ok()
                .flatten();
        }
        built.push(capabilities_sensor(
            &commands,
            &outputs,
            &inputs,
            mac.as_deref(),
        ));
        let at_home = match &location {
            Some(home_wifi) if slow => read_home(&client, home_wifi).await,
            _ => None,
        };
        if slow {
            last_slow = Some(Instant::now());
        }
        last_toggles = on.clone();
        last_pick = pick.clone();
        last_location = location;

        let result = async {
            for s in regs.plan(&built, &on, &pick.2) {
                client
                    .webhook(&webhook_id, &register_sensor_body(&s))
                    .await?;
                regs.confirm(&s);
            }
            if let Some(home) = at_home
                && sent_home != Some(home)
            {
                client
                    .webhook(&webhook_id, &update_location_body(home))
                    .await?;
                sent_home = Some(home);
            }
            let changed = tracker.changed(built);
            if changed.is_empty() {
                return Ok(());
            }
            let resp = client
                .webhook(&webhook_id, &update_sensor_states_body(&changed))
                .await?;
            if !not_registered_ids(&resp).is_empty() {
                // HA lost some sensors (e.g. deleted by the user): register again next round.
                regs.forget_registered();
                tracker.reset();
            }
            Ok::<(), HaError>(())
        }
        .await;

        if result.is_err() {
            sent_home = None;
        }
        match result {
            Ok(()) => {
                if !last_ok {
                    log::info!("sensors: sending again");
                }
                last_ok = true;
                let view = SensorsView {
                    sent_at: unix_now(),
                    sensors: regs.current(&on),
                };
                *lock(&app.state::<AppState>().sensors) = Some(view.clone());
                *lock(&app.state::<AppState>().sign_off) = regs.unavailable();
                windows::emit_ui(&app, EVENT_SENSORS, view);
                set_sensor_status(&app, Part::Ok);
            }
            // HA answers the same way while it is still starting (webhook not yet loaded), so
            // keep retrying instead of giving up: a real removal just stays in this state.
            Err(HaError::RegistrationGone) => {
                if last_ok {
                    log::warn!(
                        "sensors: webhook unknown to Home Assistant (restarting or device removed)"
                    );
                }
                last_ok = false;
                tracker.reset();
                regs.forget_registered();
                set_sensor_status(
                    &app,
                    Part::Error(
                        "Home Assistant does not know this device right now (restarting, or removed: then connect again)".into(),
                    ),
                );
            }
            Err(e) => {
                // Network hiccup: resend everything once HA is reachable again.
                tracker.reset();
                if last_ok {
                    log::warn!("sensors: {e}");
                }
                last_ok = false;
                set_sensor_status(&app, Part::Error(e.to_string()));
            }
        }
        let tick = if on.any_fast() {
            fast_every
        } else {
            slow_every
        };
        // Measured around the wait only: a slow round is not a standby.
        let before = SystemTime::now();
        let wake = &app.state::<AppState>().sensor_wake;
        tokio::select! {
            () = tokio::time::sleep(tick) => {}
            () = wake.notified() => {}
        }
        if app
            .state::<AppState>()
            .resend_sensors
            .swap(false, Ordering::Relaxed)
        {
            tracker.reset();
            last_slow = None;
            sent_home = None;
        }
        if resumed_from_sleep(before, SystemTime::now(), tick) {
            log::info!("sensors: resumed from sleep, resending all values");
            tracker.reset();
            last_slow = None;
            sent_home = None;
        }
    }
}

async fn read_home(client: &HaClient, home_wifi: &[String]) -> Option<bool> {
    let wifi = tauri::async_runtime::spawn_blocking(|| SystemWifi.read())
        .await
        .ok()?
        .ok()
        .flatten();
    let addresses = home::ha_addresses(client.base_url()).await;
    home::is_home(
        wifi.as_ref().map(|w| w.ssid.as_str()),
        home_wifi,
        &addresses,
    )
}

/// Names for the integration's selection. Not asked for while the command is off.
async fn audio_devices(on: bool, direction: Direction) -> Vec<String> {
    if !on {
        return Vec::new();
    }
    tauri::async_runtime::spawn_blocking(move || os::audio_devices::list(direction))
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default()
}
