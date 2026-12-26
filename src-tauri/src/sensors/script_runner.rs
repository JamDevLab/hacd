//! Runs due script sensors and remembers their last value between rounds.

use super::script::{ScriptSensor, parse_output, to_sensor};
use crate::ha::webhook::Sensor;
use crate::os::capture::{RunError, run};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(10);

/// Result of a single run for the "Test" button.
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum TestRun {
    Ok {
        state: Value,
    },
    /// The program ran, but printed nothing that can become a state.
    NoValue,
    NotFound,
    NotStarted {
        reason: String,
    },
    Failed {
        code: Option<i32>,
    },
    Timeout,
}

/// Runs the program once, like a round would. Blocks.
pub fn test_run(program: &str, args: &[String]) -> TestRun {
    match run(program, args, RUN_LIMIT) {
        Ok(out) => parse_output(&out).map_or(TestRun::NoValue, |(state, _)| TestRun::Ok { state }),
        Err(RunError::NotFound) => TestRun::NotFound,
        Err(RunError::NotStarted(reason)) => TestRun::NotStarted { reason },
        Err(RunError::Failed(code)) => TestRun::Failed { code },
        Err(RunError::Timeout) => TestRun::Timeout,
    }
}

#[derive(Default)]
pub struct ScriptRunner {
    /// By script id: what ran, when, and its latest sensor.
    last: HashMap<String, (ScriptSensor, Instant, Option<Sensor>)>,
}

impl ScriptRunner {
    /// Runs every enabled script whose interval has passed (one after another, each with a time
    /// limit) and returns the latest sensors of all enabled scripts. A failing script keeps its
    /// previous value; an edited one starts over.
    pub async fn round(&mut self, defs: &[ScriptSensor]) -> Vec<Sensor> {
        self.last.retain(|_, (ran, ..)| defs.contains(ran));
        let mut out = Vec::new();
        for def in defs.iter().filter(|d| d.enabled && d.check().is_ok()) {
            let due = self.last.get(&def.id).is_none_or(|(_, at, _)| {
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
                let kept = self.last.remove(&def.id).and_then(|(.., s)| s);
                self.last.insert(
                    def.id.clone(),
                    (def.clone(), Instant::now(), fresh.or(kept)),
                );
            }
            out.extend(self.last.get(&def.id).and_then(|(.., s)| s.clone()));
        }
        out
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_run_reports_value_or_reason() {
        assert_eq!(
            test_run("echo", &["42".into()]),
            TestRun::Ok { state: json!(42.0) }
        );
        assert_eq!(test_run("true", &[]), TestRun::NoValue);
        assert_eq!(
            serde_json::to_value(test_run("false", &[])).unwrap(),
            json!({"result": "failed", "code": 1})
        );
        assert_eq!(test_run("definitely-not-a-program", &[]), TestRun::NotFound);
    }

    #[tokio::test]
    async fn an_edited_script_runs_at_once() {
        let mut def = ScriptSensor {
            id: "a".into(),
            name: "A".into(),
            program: "echo".into(),
            args: vec!["one".into()],
            interval_secs: 3600,
            unit: String::new(),
            enabled: true,
        };
        let mut runner = ScriptRunner::default();
        assert_eq!(runner.round(&[def.clone()]).await[0].state, json!("one"));
        def.args = vec!["two".into()];
        assert_eq!(runner.round(&[def.clone()]).await[0].state, json!("two"));
        // A changed script that fails must not show the value of the old one.
        def.program = "false".into();
        assert!(runner.round(&[def]).await.is_empty());
    }
}
