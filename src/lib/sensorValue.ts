import { stateLabel, t } from "./i18n";
import type { SensorValue } from "./types";

/** The value as last sent to Home Assistant; `–` until the first one arrives. */
export function sensorText(s: SensorValue | undefined): string {
  if (!s || s.state === null) return "–";
  if (s.state === "unavailable") return stateLabel(s.state);
  if (typeof s.state === "boolean") {
    if (s.device_class === "running") return s.state ? t.running : t.notRunning;
    if (s.device_class === "opening") return s.state ? t.windowOpen : t.windowClosed;
    if (s.device_class === "connectivity") return s.state ? t.connected : t.notConnected;
    return s.state ? t.yes : t.no;
  }
  if (s.device_class === "timestamp") return new Date(s.state).toLocaleString();
  return `${s.state}${s.unit_of_measurement ? " " + s.unit_of_measurement : ""}`;
}
