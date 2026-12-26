// Mirrors the Rust types in src-tauri/src/app/ (status, sensors, notifications) and actions/mod.rs.
export type Part =
  | { state: "off" }
  | { state: "ok" }
  | { state: "pending"; message: string }
  | { state: "error"; message: string };
export type Status = { sensors: Part; push: Part };
export type NotificationStyle = "system" | "window";
export type TrayClick = "panel" | "dashboard";
export type TrayIconStyle = "color" | "white";
export type Info = {
  ha_url: string;
  ha_url_second: string;
  active_url: string;
  device_name: string;
  notification_style: NotificationStyle;
  autostart: boolean;
  check_updates_on_start: boolean;
  notify_connection_errors: boolean;
  allow_external_images: boolean;
  notification_sound: string;
  dashboard_enabled: boolean;
  dashboard_keep_loaded: boolean;
  flyout_keep_loaded: boolean;
  flyout_enabled: boolean;
  flyout_light: boolean;
  flyout_light_keep_loaded: boolean;
  person_map: boolean;
  tray_click: TrayClick;
  tray_icon: TrayIconStyle;
  language: "auto" | "de" | "en";
  configured: boolean;
  setup_again: boolean;
  status: Status;
};
export type SensorValue = {
  unique_id: string;
  name: string;
  state: string | number | boolean | null;
  unit_of_measurement?: string;
  device_class?: string;
};
export type Sensors = { sent_at: number; sensors: SensorValue[] };
// Mirrors `SensorEntry` (app/sensor_config.rs).
export type SensorEntry = { id: string; group: string; enabled: boolean; available: boolean };
// Mirrors `SensorTargets` (app/sensor_config.rs); empty selection = default.
export type SensorTargets = { mounts: string[]; interfaces: string[]; disk_mount: string; network_interface: string };
// Mirrors `ExtraSensors` (sensors/extra.rs) and `ExtraConfig` (app/script_sensors.rs).
export type ExtraSensors = { disks: string[]; interfaces: string[]; processes: string[]; services: string[]; windows: string[]; bluetooth: string[]; titles: string[] };
export type ExtraConfig = { chosen: ExtraSensors; mounts: string[]; interfaces: string[]; programs: string[]; has_services: boolean; has_windows: boolean; bluetooth: string[] };
export type NotificationEntry = { title: string; message: string; tag: string | null; time: number };
export type PageId = "overview" | "notifications" | "sensors" | "commands" | "hotkeys" | "connection" | "quickpanel" | "tray" | "dashboard" | "search" | "general" | "info";
// Mirrors `Entity` (ha/entities.rs); Rust only lists supported domains.
export type Entity = { entity_id: string; domain: string; name: string; state: string; icon?: string | null; attrs: Record<string, unknown>; updated?: number | null };
// Mirrors `Card` and `PanelLayout` (src-tauri/src/panel/); Rust validates everything on save.
export type CardType = "entity" | "button" | "switch" | "person" | "light" | "cover" | "climate" | "custom" | "camera" | "lock" | "vacuum" | "humidifier" | "alarm" | "weather" | "media_player" | "sensor" | "spacer" | "assist" | "command" | "printer";
export type Card = {
  id: string;
  type: CardType;
  entity: string;
  w: number;
  h: number;
  label?: string;
  icon?: string;
  service?: string;
  /** Command card: id of an own PC command. */
  command?: string;
  data?: Record<string, string | number | boolean>;
  interval?: number;
  /** Camera: 0, 90, 180 or 270 degrees clockwise. */
  rotate?: number;
  /** Camera: part of a cropped picture, -50 (top or left) to 50. */
  crop?: number;
  /** Person: distance to home in the corner. */
  distance?: boolean;
  hours?: number;
  detail?: boolean;
  presets?: number[];
  /** Printer: its other entities by role. */
  parts?: Record<string, string>;
  color?: string;
};
export type PanelLayout = { columns: number; cards: Card[] };
export type UpdateStatus =
  | { kind: "up_to_date" }
  | { kind: "available"; version: string }
  | { kind: "no_info" }
  | { kind: "error"; message: string };
