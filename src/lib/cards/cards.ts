import { domainOf } from "../domainIcons";
import { customIcons } from "./customIcons";
import { t } from "../i18n";
import { isMdi, mdiPath } from "./mdiLazy.svelte";
import type { Card, CardType, Entity } from "../types";

/** One number, one word or a number pair (hue, saturation). */
export type Value = number | string | number[];
export type Act = (action: string, value?: Value) => void;

/** Placeholder while HA is not connected, so the grid still shows what is configured. */
export const missing = (id: string): Entity => ({ entity_id: id, domain: domainOf(id), name: id, state: "", attrs: {} });

// Mirrors `Card::fits` in src-tauri/src/panel/card.rs (Rust is the authority and refuses wrong pairs on save).
const KINDS: Record<string, CardType[]> = {
  light: ["light", "switch", "entity"],
  switch: ["switch", "entity"],
  input_boolean: ["switch", "entity"],
  fan: ["switch", "entity"],
  automation: ["switch", "entity"],
  cover: ["cover", "entity"],
  media_player: ["media_player", "entity"],
  lock: ["lock", "entity"],
  vacuum: ["vacuum", "entity"],
  humidifier: ["humidifier", "entity"],
  alarm_control_panel: ["alarm", "entity"],
  weather: ["weather", "entity"],
  sensor: ["sensor", "printer", "entity"],
  input_number: ["sensor", "entity"],
  scene: ["button", "entity"],
  script: ["button", "entity"],
  button: ["button", "entity"],
  input_button: ["button", "entity"],
  person: ["person", "entity"],
  climate: ["climate", "entity"],
  camera: ["camera", "entity"],
};

export const kindsFor = (domain: string): CardType[] => [...(KINDS[domain] ?? ["entity"]), "custom"];

/** Sizes ("columns x rows") that fit the type and the column count. */
export const sizeOptions = (_type: CardType, columns: number) =>
  ["1x1", "2x1", "2x2", "3x1", "3x2"].filter((s) => Number(s[0]) <= columns);

export const cardName = (card: Card, entity: Entity) => card.label || (card.type === "assist" ? "Assist" : card.type === "command" ? card.command || t.cardTypes.command : card.type === "printer" ? t.cardTypes.printer : entity.name);

/** Card colours (key stored on the card, checked by Rust). `fg` is the text colour on top of `bg`. */
export const cardColors: Record<string, { bg: string; fg: string }> = {
  red: { bg: "#e5484d", fg: "#ffffff" },
  orange: { bg: "#f76b15", fg: "#ffffff" },
  yellow: { bg: "#ffc53d", fg: "#1a1a1a" },
  green: { bg: "#30a46c", fg: "#ffffff" },
  teal: { bg: "#12a594", fg: "#ffffff" },
  blue: { bg: "#3e63dd", fg: "#ffffff" },
  purple: { bg: "#8e4ec6", fg: "#ffffff" },
  pink: { bg: "#d6409f", fg: "#ffffff" },
};

/** The card's own icon, else the given default. */
export const iconOf = (card: Card, fallback: string) => {
  const key = card.icon ?? "";
  return customIcons[key] ?? (isMdi(key) ? mdiPath(key) : undefined) ?? fallback;
};
