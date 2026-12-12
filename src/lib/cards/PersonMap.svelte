<script lang="ts">
  // OSM mini map: Rust sends the 3x3 tiles as data URLs; this only lays them out around the marker.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiMinus, mdiPlus } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { cardId }: { cardId: string } = $props();

  type MapView = { tiles: (string | null)[]; x: number; y: number };
  const ZOOM = { min: 8, max: 17 };
  let zoom = $state(14);
  let view = $state<MapView | null>(null);
  let error = $state("");

  // A stale answer must not overwrite a newer zoom level.
  let latest = 0;
  $effect(() => {
    const mine = ++latest;
    invoke<MapView>("get_person_map", { cardId, zoom })
      .then((v) => mine === latest && ((view = v), (error = "")))
      .catch(() => mine === latest && (error = t.mapFailed));
  });
</script>

<div class="map">
  {#if view}
    <div class="grid" style:left="calc(50% - {view.x}px)" style:top="calc(50% - {view.y}px)">
      {#each view.tiles as tile}
        {#if tile}<img src={tile} alt="" width="256" height="256" draggable="false" />{:else}<span></span>{/if}
      {/each}
    </div>
    <span class="pin"></span>
  {:else}
    <small class="status">{error || t.mapLoading}</small>
  {/if}
  <div class="zoom">
    <button type="button" aria-label={t.mapZoomIn} disabled={zoom >= ZOOM.max} onclick={() => zoom++}><Icon path={mdiPlus} size={14} /></button>
    <button type="button" aria-label={t.mapZoomOut} disabled={zoom <= ZOOM.min} onclick={() => zoom--}><Icon path={mdiMinus} size={14} /></button>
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
  .grid {
    position: absolute;
    display: grid;
    grid-template-columns: repeat(3, 256px);
  }
  img {
    display: block;
  }
  /* OSM only has a light style: invert it in the dark theme. */
  @media (prefers-color-scheme: dark) {
    img {
      filter: invert(1) hue-rotate(180deg) brightness(0.9) contrast(0.9);
    }
  }
  .pin {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 12px;
    height: 12px;
    margin: -6px 0 0 -6px;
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
