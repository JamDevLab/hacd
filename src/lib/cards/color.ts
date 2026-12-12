const num = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);

/** Hue (0-360) and saturation (0-100) of a light from `hs_color`, else converted from `rgb_color`; red when unknown. */
export function hsOf(attrs: Record<string, unknown>): [number, number] {
  const { hs_color: hs, rgb_color: rgb } = attrs;
  if (Array.isArray(hs) && hs.length >= 2 && num(hs[0]) && num(hs[1])) return [hs[0], hs[1]];
  if (Array.isArray(rgb) && rgb.length >= 3 && rgb.slice(0, 3).every(num)) {
    const [r, g, b] = (rgb as number[]).map((v) => v / 255);
    const max = Math.max(r, g, b);
    const d = max - Math.min(r, g, b);
    if (d === 0) return [0, 0];
    const h = max === r ? ((g - b) / d + 6) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [Math.round(h * 60), Math.round((d / max) * 100)];
  }
  return [0, 100];
}
