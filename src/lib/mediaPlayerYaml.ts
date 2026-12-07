import { slug } from "./slug";

// HA's `universal` media_player built from the now_playing / volume_muted sensors and notify commands.
export function mediaPlayerYaml(deviceName: string): string {
  const s = slug(deviceName);
  const np = `sensor.${s}_now_playing`;
  const command = (name: string, message: string, data: string[] = []) => [
    `      ${name}:`,
    `        action: notify.mobile_app_${s}`,
    "        data:",
    `          message: ${message}`,
    ...data.map((l) => "          " + l),
  ];
  const playPause = "command_media_play_pause";
  return [
    "media_player:",
    "  - platform: universal",
    `    name: ${JSON.stringify(deviceName + " Media")}`,
    `    state_template: "{{ states('${np}') }}"`,
    "    attributes:",
    `      media_title: ${np}|media_title`,
    `      media_artist: ${np}|media_artist`,
    `      is_volume_muted: binary_sensor.${s}_volume_muted`,
    "    commands:",
    ...command("media_play_pause", playPause),
    ...command("media_play", playPause),
    ...command("media_pause", playPause),
    ...command("media_next_track", "command_media_next"),
    ...command("media_previous_track", "command_media_previous"),
    ...command("media_stop", "command_media_stop"),
    ...command("volume_set", "command_volume", ["data:", '  level: "{{ (volume_level * 100) | round(0) | int }}"']),
    ...command("volume_mute", `"{{ 'command_mute' if is_volume_muted else 'command_unmute' }}"`),
  ].join("\n");
}
