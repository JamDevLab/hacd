import { mdiFan, mdiFire, mdiPower, mdiSnowflake, mdiSunSnowflakeVariant, mdiThermostatAuto, mdiWaterPercent } from "@mdi/js";

/** One icon per HVAC mode (names from HA core `climate/const.py`). */
export const modeIcons: Record<string, string> = {
  off: mdiPower,
  heat: mdiFire,
  cool: mdiSnowflake,
  heat_cool: mdiSunSnowflakeVariant,
  auto: mdiThermostatAuto,
  dry: mdiWaterPercent,
  fan_only: mdiFan,
};

/** `Fan_only` style names from a device as a readable label. */
export const pretty = (s: string) => (s ? s[0].toUpperCase() + s.slice(1).replaceAll("_", " ") : s);
