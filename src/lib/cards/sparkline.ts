/** SVG path of `[time, value]` points scaled into `w` x `h` (time left to right, high values up); "" for fewer than two points. */
export function sparkline(points: [number, number][], w: number, h: number): string {
  if (points.length < 2) return "";
  const xs = points.map((p) => p[0]);
  const ys = points.map((p) => p[1]);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  const [y0, y1] = [Math.min(...ys), Math.max(...ys)];
  const pad = 2;
  return points
    .map(([x, y], i) => {
      const px = x1 === x0 ? 0 : ((x - x0) / (x1 - x0)) * w;
      const py = y1 === y0 ? h / 2 : h - pad - ((y - y0) / (y1 - y0)) * (h - 2 * pad);
      return `${i ? "L" : "M"}${px.toFixed(1)} ${py.toFixed(1)}`;
    })
    .join("");
}
