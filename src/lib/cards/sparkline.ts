export type Point = [number, number];

/** `[time, value]` points scaled into `w` x `h`: time left to right, high values up. */
export function scaled(points: Point[], w: number, h: number): Point[] {
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  const [y0, y1] = [Math.min(...ys), Math.max(...ys)];
  const pad = 2;
  return points.map(([x, y]) => [
    x1 === x0 ? 0 : ((x - x0) / (x1 - x0)) * w,
    y1 === y0 ? h / 2 : h - pad - ((y - y0) / (y1 - y0)) * (h - 2 * pad),
  ]);
}

/** SVG path of the points; "" for fewer than two. */
export function sparkline(points: Point[], w: number, h: number): string {
  if (points.length < 2) return "";
  return scaled(points, w, h)
    .map(([x, y], i) => `${i ? "L" : "M"}${x.toFixed(1)} ${y.toFixed(1)}`)
    .join("");
}

/** Index of the scaled point closest to `x`; -1 for no points. */
export function nearest(scaledPoints: Point[], x: number): number {
  let best = -1;
  scaledPoints.forEach((p, i) => {
    if (best < 0 || Math.abs(p[0] - x) < Math.abs(scaledPoints[best][0] - x)) best = i;
  });
  return best;
}

/** At most two decimals, like the light panel. */
export const withUnit = (value: number, unit: string) => `${Math.round(value * 100) / 100 || 0}${unit ? ` ${unit}` : ""}`;
