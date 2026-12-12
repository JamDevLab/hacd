import { domainOf } from "../domainIcons";
import type { Card, CardType, Entity } from "../types";

export type Act = (action: string, value?: number | string) => void;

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
  media_player: ["entity"],
  scene: ["button", "entity"],
  script: ["button", "entity"],
  button: ["button", "entity"],
  input_button: ["button", "entity"],
  person: ["person", "entity"],
  climate: ["climate", "entity"],
  camera: ["camera", "entity"],
};

export const kindsFor = (domain: string): CardType[] => [...(KINDS[domain] ?? ["entity"]), "custom"];

const MIN_WIDTH: Partial<Record<CardType, number>> = { light: 2, cover: 2, climate: 2 };

/** Sizes ("columns x rows") that fit the type and the column count. */
export const sizeOptions = (type: CardType, columns: number) =>
  ["1x1", "2x1", "2x2", "3x1", "3x2"].filter((s) => Number(s[0]) <= columns && Number(s[0]) >= (MIN_WIDTH[type] ?? 1));

export const cardName = (card: Card, entity: Entity) => (card.type === "custom" && card.label) || entity.name;
