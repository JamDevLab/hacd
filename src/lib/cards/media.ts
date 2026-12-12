import type { Entity } from "../types";

// MediaPlayerEntityFeature bits from HA core `media_player/const.py`.
const FEATURE = { pause: 1, seek: 2, volume: 4, previous: 16, next: 32 };

/** Whether the player reports a feature; without a bitmask everything is offered. */
export const supports = (e: Entity, f: keyof typeof FEATURE) =>
  typeof e.attrs.supported_features !== "number" || (e.attrs.supported_features & FEATURE[f]) !== 0;

const num = (v: unknown) => (typeof v === "number" ? v : null);

/** Playback position in seconds; while playing it moves on from the time HA last reported it. */
export function positionOf(e: Entity, nowMs: number): number | null {
  const pos = num(e.attrs.media_position);
  if (pos === null) return null;
  const at = typeof e.attrs.media_position_updated_at === "string" ? Date.parse(e.attrs.media_position_updated_at) : NaN;
  const moved = e.state === "playing" && !Number.isNaN(at) ? Math.max(0, (nowMs - at) / 1000) : 0;
  const duration = num(e.attrs.media_duration);
  return duration === null ? pos + moved : Math.min(duration, pos + moved);
}

/** Off, standby or unreachable: play/pause would do nothing, so the tile switches it on. */
export const isOff = (e: Entity) => ["off", "standby", "unavailable", "unknown"].includes(e.state);

export const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
