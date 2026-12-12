<script lang="ts">
  // OSM map: Rust sends the tiles as data URLs; this lays them out, handles drag and zoom and fetches only what is on screen.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiCrosshairsGps, mdiMinus, mdiPlus } from "@mdi/js";
  import { untrack } from "svelte";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";
  import type { Entity } from "../types";

  let { cardId, entity }: { cardId: string; entity: Entity } = $props();

  const TILE = 256;
  const ZOOM = { min: 5, max: 17 };
  let zoom = $state(14);
  let w = $state(0);
  let h = $state(0);
  let pos = $state<{ x: number; y: number; accuracy_m: number | null } | null>(null); // the person, as fractions of the world
  let center = $state<{ x: number; y: number } | null>(null); // map centre in world pixels at this zoom
  let cache = $state<Record<string, string | null>>({}); // "z/x/y" -> data URL, null = failed
  let error = $state("");
  let avatar = $state("");
  let dragging = $state(false);
  const pending = new Set<string>();

  const scale = $derived(TILE * 2 ** zoom);
  // Ground metres per screen pixel at the person's latitude (Web Mercator), for the accuracy circle.
  const accuracyPx = $derived.by(() => {
    if (!pos?.accuracy_m) return 0;
    const lat = Math.atan(Math.sinh(Math.PI * (1 - 2 * pos.y)));
    return pos.accuracy_m / ((40_075_016.686 * Math.cos(lat)) / scale);
  });
  const wrap = (x: number) => ((x % 2 ** zoom) + 2 ** zoom) % 2 ** zoom;
  const marker = $derived(pos && center ? { x: w / 2 + pos.x * scale - center.x, y: h / 2 + pos.y * scale - center.y } : null);

  // The tiles under the viewport; the world repeats sideways, so x is wrapped for the key only.
  const visible = $derived.by(() => {
    if (!center || !w || !h) return [];
    const list: { key: string; x: number; y: number; left: number; top: number }[] = [];
    const n = 2 ** zoom;
    for (let y = Math.floor((center.y - h / 2) / TILE); y <= Math.floor((center.y + h / 2) / TILE); y++) {
      if (y < 0 || y >= n) continue;
      for (let x = Math.floor((center.x - w / 2) / TILE); x <= Math.floor((center.x + w / 2) / TILE); x++) {
        list.push({ key: `${zoom}/${wrap(x)}/${y}`, x: wrap(x), y, left: Math.round(w / 2 + x * TILE - center.x), top: Math.round(h / 2 + y * TILE - center.y) });
      }
    }
    return list;
  });

  async function ensure() {
    const need = visible.filter((v) => !(v.key in cache) && !pending.has(v.key));
    if (need.length === 0) return;
    const z = zoom;
    need.forEach((v) => pending.add(v.key));
    try {
      const urls = await invoke<(string | null)[]>("get_map_tiles", { zoom: z, tiles: need.map((v) => [v.x, v.y]) });
      need.forEach((v, i) => (cache[v.key] = urls[i]));
    } catch {
      error = t.mapFailed;
    } finally {
      need.forEach((v) => pending.delete(v.key));
    }
  }

  // The HA picture, fetched once; without one (or on error) the plain dot stays.
  $effect(() => {
    invoke<string | null>("get_person_avatar", { cardId })
      .then((a) => (avatar = a ?? ""))
      .catch(() => (avatar = ""));
  });

  // Follows the person: a new position moves the marker, the view stays where the user put it.
  $effect(() => {
    entity.attrs.latitude;
    entity.attrs.longitude;
    invoke<{ x: number; y: number; accuracy_m: number | null }>("get_person_position", { cardId })
      .then((p) => {
        pos = p;
        center ??= { x: p.x * untrack(() => scale), y: p.y * untrack(() => scale) };
      })
      .catch(() => (error = t.mapFailed));
  });

  // Fetch when the view settles (not while dragging; that is throttled below).
  $effect(() => {
    visible;
    if (!dragging) untrack(ensure);
  });

  function setZoom(z: number) {
    if (!center || z < ZOOM.min || z > ZOOM.max) return;
    const k = 2 ** (z - zoom);
    center = { x: center.x * k, y: center.y * k };
    zoom = z;
  }

  const recenter = () => pos && (center = { x: pos.x * scale, y: pos.y * scale });

  let last = { x: 0, y: 0, fetched: 0, wheel: 0 };
  const isButton = (e: Event) => (e.target as HTMLElement).closest("button");

  function down(e: PointerEvent) {
    if (isButton(e)) return;
    dragging = true;
    last = { ...last, x: e.clientX, y: e.clientY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function move(e: PointerEvent) {
    if (!dragging || !center) return;
    const y = Math.min(scale, Math.max(0, center.y - (e.clientY - last.y)));
    center = { x: center.x - (e.clientX - last.x), y };
    last.x = e.clientX;
    last.y = e.clientY;
    if (Date.now() - last.fetched > 250) {
      last.fetched = Date.now();
      untrack(ensure);
    }
  }

  function wheel(e: WheelEvent) {
    if (Date.now() - last.wheel < 150) return;
    last.wheel = Date.now();
    setZoom(zoom + (e.deltaY < 0 ? 1 : -1));
  }
</script>

<div class="map" class:dragging bind:clientWidth={w} bind:clientHeight={h} role="application" aria-label={t.personMap} onpointerdown={down} onpointermove={move} onpointerup={() => (dragging = false)} onpointercancel={() => (dragging = false)} onwheel={wheel}>
  {#if center}
    {#each visible as v (v.key + v.left)}
      {#if cache[v.key]}<img src={cache[v.key]} alt="" width="256" height="256" draggable="false" style:left="{v.left}px" style:top="{v.top}px" />{/if}
    {/each}
    {#if marker}
      {#if accuracyPx > 8}<span class="acc" style:left="{marker.x}px" style:top="{marker.y}px" style:width="{accuracyPx * 2}px" style:height="{accuracyPx * 2}px"></span>{/if}
      <span class="pin" class:photo={!!avatar} style:left="{marker.x}px" style:top="{marker.y}px">{#if avatar}<img src={avatar} alt="" draggable="false" />{/if}</span>
    {/if}
  {:else}
    <small class="status">{error || t.mapLoading}</small>
  {/if}
  <div class="zoom">
    <button type="button" aria-label={t.mapZoomIn} disabled={zoom >= ZOOM.max} onclick={() => setZoom(zoom + 1)}><Icon path={mdiPlus} size={14} /></button>
    <button type="button" aria-label={t.mapZoomOut} disabled={zoom <= ZOOM.min} onclick={() => setZoom(zoom - 1)}><Icon path={mdiMinus} size={14} /></button>
    <button type="button" aria-label={t.mapRecenter} onclick={recenter}><Icon path={mdiCrosshairsGps} size={14} /></button>
  </div>
  <button type="button" class="attr" onclick={() => invoke("open_osm_copyright")}>© OpenStreetMap</button>
</div>

<style>
  .map {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    border-radius: var(--radius-sm, 6px);
    background: var(--bg);
  }
  .map {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .map.dragging {
    cursor: grabbing;
  }
  img {
    position: absolute;
  }
  /* OSM only has a light style: invert it in the dark theme. */
  @media (prefers-color-scheme: dark) {
    img {
      filter: invert(1) hue-rotate(180deg) brightness(0.9) contrast(0.9);
    }
  }
  .acc {
    position: absolute;
    transform: translate(-50%, -50%);
    pointer-events: none;
    border-radius: 50%;
    background: color-mix(in srgb, var(--accent) 20%, transparent);
    border: 1px solid color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .pin.photo {
    width: 32px;
    height: 32px;
    margin: -16px 0 0 -16px;
    overflow: hidden;
  }
  .pin img {
    position: static;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: none;
  }
  .pin {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 12px;
    height: 12px;
    margin: -6px 0 0 -6px;
    pointer-events: none;
    border-radius: 50%;
    background: var(--accent);
    border: 2px solid #fff;
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.4);
  }
  .status {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  .zoom {
    position: absolute;
    top: 4px;
    left: 4px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .zoom button {
    width: 22px;
    height: 22px;
    padding: 0;
    display: grid;
    place-items: center;
    background: var(--surface);
    color: var(--fg);
    border: 1px solid var(--border);
  }
  .attr {
    position: absolute;
    right: 0;
    bottom: 0;
    height: auto;
    padding: 0 4px;
    font-size: 10px;
    background: rgb(255 255 255 / 0.75);
    color: #333;
    border: none;
    border-radius: 4px 0 0 0;
  }
</style>
