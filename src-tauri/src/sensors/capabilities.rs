//! The sensor that tells the Home Assistant integration what this PC accepts.

use crate::actions::EnabledCommands;
use crate::ha::webhook::{Sensor, SensorType};
use serde_json::json;

pub const CAPABILITIES_ID: &str = "hacd_capabilities";

pub fn capabilities_sensor(
    enabled: &EnabledCommands,
    audio_outputs: &[String],
    audio_inputs: &[String],
    mac: Option<&str>,
) -> Sensor {
    let commands = enabled.messages();
    Sensor::new(
        SensorType::Sensor,
        CAPABILITIES_ID,
        "hacd commands",
        "mdi:console",
        json!(commands.len()),
    )
    .category("diagnostic")
    .attributes(json!({
        "commands": commands,
        "audio_outputs": audio_outputs,
        "audio_inputs": audio_inputs,
        "mac": mac,
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_counts_and_attributes_list_the_commands() {
        let on = EnabledCommands {
            lock: true,
            audio_output: true,
            ..Default::default()
        };
        let s = capabilities_sensor(
            &on,
            &["Speakers".into()],
            &["Headset".into()],
            Some("ab:cd:ef:01:02:03"),
        );
        assert_eq!(s.state, json!(2));
        assert_eq!(
            s.attributes["commands"],
            json!(["command_lock", "command_audio_output"])
        );
        assert_eq!(s.attributes["audio_outputs"], json!(["Speakers"]));
        assert_eq!(s.attributes["audio_inputs"], json!(["Headset"]));
        assert_eq!(s.attributes["mac"], json!("ab:cd:ef:01:02:03"));
        assert_eq!(s.unique_id, "hacd_capabilities");
    }
}
