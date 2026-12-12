import {
  mdiAccount,
  mdiCctv,
  mdiFan,
  mdiGestureTapButton,
  mdiLightbulbOutline,
  mdiPalette,
  mdiPlayPause,
  mdiRobotOutline,
  mdiScriptTextOutline,
  mdiThermostat,
  mdiToggleSwitchOutline,
  mdiWindowShutter,
  mdiLock,
  mdiRobotVacuum,
  mdiShieldHomeOutline,
  mdiWaterPercent,
  mdiWeatherPartlyCloudy,
} from "@mdi/js";

// Fixed domain icons. HA's per-entity `mdi:` names would need `import * from "@mdi/js"` (all 7000 icons in the bundle).
const domainIcons: Record<string, string> = {
  light: mdiLightbulbOutline,
  switch: mdiToggleSwitchOutline,
  input_boolean: mdiToggleSwitchOutline,
  fan: mdiFan,
  automation: mdiRobotOutline,
  cover: mdiWindowShutter,
  media_player: mdiPlayPause,
  scene: mdiPalette,
  script: mdiScriptTextOutline,
  button: mdiGestureTapButton,
  input_button: mdiGestureTapButton,
  person: mdiAccount,
  climate: mdiThermostat,
  camera: mdiCctv,
  lock: mdiLock,
  vacuum: mdiRobotVacuum,
  humidifier: mdiWaterPercent,
  alarm_control_panel: mdiShieldHomeOutline,
  weather: mdiWeatherPartlyCloudy,
};

export const domainOf = (entityId: string) => entityId.split(".")[0];

export const domainIcon = (domain: string) => domainIcons[domain] ?? mdiToggleSwitchOutline;

/** Scenes, scripts and buttons are triggered, not switched. */
export const isAction = (domain: string) => ["scene", "script", "button", "input_button"].includes(domain);

export const isOn = (state: string) => ["on", "open", "playing", "home", "heat", "cool", "auto", "heat_cool", "unlocked", "cleaning"].includes(state);
