//! Runs due script sensors and remembers their last value between rounds.

use super::script::{ScriptSensor, parse_output, to_sensor};
use crate::ha::webhook::Sensor;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct ScriptRunner {
    last: HashMap<String, (Instant, Option<Sensor>)>,
}

impl ScriptRunner {
    /// Runs every enabled script whose interval has passed (one after another, each with a time
    /// limit) and returns the latest sensors of all enabled scripts. A failing script keeps its
    /// previous value.
    pub async fn round(&mut self, defs: &[ScriptSensor]) -> Vec<Sensor> {
        self.last
            .retain(|id, _| defs.iter().any(|d| &d.id == id && d.enabled));
        let mut out = Vec::new();
        for def in defs.iter().filter(|d| d.enabled && d.check().is_ok()) {
            let due = self.last.get(&def.id).is_none_or(|(at, _)| {
                at.elapsed() >= Duration::from_secs(u64::from(def.interval_secs))
            });
            if due {
                let (program, args) = (def.program.clone(), def.args.clone());
                let output = tauri::async_runtime::spawn_blocking(move || {
                    crate::os::capture::run_capture(&program, &args, RUN_LIMIT)
                })
                .await
                .ok()
                .flatten();
                let fresh = output
                    .as_deref()
                    .and_then(parse_output)
                    .map(|(state, attrs)| to_sensor(def, state, attrs));
                let kept = self.last.remove(&def.id).and_then(|(_, s)| s);
                self.last
                    .insert(def.id.clone(), (Instant::now(), fresh.or(kept)));
            }
            out.extend(self.last.get(&def.id).and_then(|(_, s)| s.clone()));
        }
        out
    }
}
