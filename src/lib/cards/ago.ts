import { t } from "../i18n";

/** "5 min ago" for an epoch-seconds timestamp. */
export function ago(ts: number, now = Date.now() / 1000): string {
  const s = Math.max(0, now - ts);
  if (s < 60) return t.agoNow;
  const m = Math.floor(s / 60);
  if (m < 60) return t.agoMinutes(m);
  const h = Math.floor(m / 60);
  return h < 48 ? t.agoHours(h) : t.agoDays(Math.floor(h / 24));
}
