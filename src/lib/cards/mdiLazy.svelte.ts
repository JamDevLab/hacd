// All Material Design Icons (what Home Assistant uses), loaded on first need so the normal windows stay small.
let all = $state<Record<string, string> | null>(null);
let loading = false;

/** Stored card icons for HA names look like `mdi-air-conditioner` (Rust only allows a-z, 0-9, - and _). */
export const isMdi = (key: string) => key.startsWith("mdi-") && key.length > 4;

/** `mdi:Sofa-Outline`, `mdi-sofa-outline` or `sofa-outline` → `mdi-sofa-outline`; "" when it is not a valid name. */
export function mdiKey(input: string): string {
  const name = input.trim().toLowerCase().replace(/^mdi[:-]/, "");
  return /^[a-z0-9]+(-[a-z0-9]+)*$/.test(name) ? `mdi-${name}` : "";
}

const exportName = (key: string) => "mdi" + key.slice(4).split("-").map((p) => p[0].toUpperCase() + p.slice(1)).join("");

/** The SVG path of an `mdi-…` key; undefined while loading or when the icon does not exist. */
export function mdiPath(key: string): string | undefined {
  if (!all && !loading) {
    loading = true;
    import("@mdi/js").then((m) => (all = m as unknown as Record<string, string>));
  }
  return all?.[exportName(key)];
}
