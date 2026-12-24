type Example = { message: string; data?: Record<string, string | number> };

// Commands that take data or belong to the same switch; every other command is just its message.
const EXAMPLES: Record<string, Example[]> = {
  command_volume: [{ message: "command_volume", data: { level: 30 } }],
  command_media_play_pause: ["command_media_play_pause", "command_media_next", "command_media_previous", "command_media_stop"].map((message) => ({ message })),
  command_monitor_off: [{ message: "command_monitor_off" }, { message: "command_monitor_on" }],
  command_play_sound: [
    { message: "command_play_sound", data: { url: "/local/chime.wav" } },
    { message: "command_stop_sound" },
    { message: "command_tts", data: { text: "The washing machine is done" } },
  ],
  command_audio_output: [{ message: "command_audio_output", data: { name: "Headphones" } }],
  command_audio_input: [{ message: "command_audio_input", data: { name: "Headset" } }],
  command_app_volume: [{ message: "command_app_volume", data: { name: "spotify", level: 30 } }],
  command_brightness: [{ message: "command_brightness", data: { level: 60 } }],
  command_keep_awake: [{ message: "command_keep_awake" }, { message: "command_allow_sleep" }],
  command_open_url: [{ message: "command_open_url", data: { url: "https://www.home-assistant.io" } }],
};

/** The HA actions that send one PC command, one YAML text each. `id` is for `command_run`. */
export function commandYaml(service: string, message: string, id: string): string[] {
  const examples = message === "command_run" ? [{ message, data: { id } }] : (EXAMPLES[message] ?? [{ message }]);
  return examples.map((e: Example) =>
    [
      `action: ${service}`,
      "data:",
      `  message: ${e.message}`,
      ...(e.data ? ["  data:", ...Object.entries(e.data).map(([k, v]) => `    ${k}: ${v}`)] : []),
    ].join("\n"),
  );
}

/** Automation that reacts to an event hotkey (`hotkey_event_body` in ha/webhook.rs). */
export function hotkeyYaml(name: string): string {
  // The name is free text; a JSON string is also a valid YAML string.
  const quoted = JSON.stringify(name);
  return [
    `alias: ${JSON.stringify(`Hotkey ${name}`)}`,
    "triggers:",
    "  - trigger: event",
    "    event_type: hacd_hotkey",
    "    event_data:",
    `      name: ${quoted}`,
    "actions:",
    "  - action: light.toggle",
    "    target:",
    "      entity_id: light.living_room",
  ].join("\n");
}
