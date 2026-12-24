// What the 3D printer card shows, read from the printer's entities stored on the card. Same rules as src-tauri/src/panel/printer.rs.
import type { Card, Entity } from "../types";

export type Print = {
  /** Klipper has a problem: its state replaces that of the print. */
  trouble: string;
  active: boolean;
  /** Percent, only while a print runs. */
  progress?: number;
  left: string;
  file: string;
  layer: string;
  nozzle: string;
  bed: string;
  /** Webcam, else the preview of the file. */
  camera?: { entity: Entity; live: boolean };
};

export function duration(value: number, unit: unknown): string {
  const factor = { s: 1 / 60, min: 1, d: 1440 }[String(unit)] ?? 60;
  const total = Math.max(0, Math.round(value * factor));
  const hours = Math.floor(total / 60);
  return hours ? `${hours} h ${total % 60} min` : `${total} min`;
}

export function readPrint(card: Card, entity: Entity, entities: Entity[]): Print {
  const part = (role: string) => {
    const id = card.parts?.[role];
    const e = id && entities.find((x) => x.entity_id === id);
    return e && !["", "unknown", "unavailable"].includes(e.state) ? e : undefined;
  };
  const num = (role: string) => {
    const n = parseFloat(part(role)?.state ?? "");
    return Number.isFinite(n) ? n : undefined;
  };
  const heat = (role: string) => {
    const now = num(role);
    if (now === undefined) return "";
    const target = num(`${role}_target`);
    const unit = part(role)?.attrs.unit_of_measurement ?? "°C";
    return `${now.toFixed(0)}${target ? ` / ${target.toFixed(0)}` : ""} ${unit}`;
  };
  const active = ["printing", "paused"].includes(entity.state);
  const klipper = part("printer")?.state ?? "";
  const [done, left, layer, layers] = ["progress", "time_left", "layer", "layers"].map(num);
  const webcam = part("webcam");
  const thumbnail = part("thumbnail");
  return {
    trouble: ["error", "shutdown", "startup"].includes(klipper) ? klipper : "",
    active,
    progress: active && done !== undefined ? Math.min(100, Math.max(0, done)) : undefined,
    left: active && left !== undefined ? duration(left, part("time_left")?.attrs.unit_of_measurement) : "",
    file: part("file")?.state ?? "",
    layer: active && layer !== undefined ? `${layer}${layers === undefined ? "" : ` / ${layers}`}` : "",
    nozzle: heat("nozzle"),
    bed: heat("bed"),
    camera: webcam ? { entity: webcam, live: true } : thumbnail && { entity: thumbnail, live: false },
  };
}
