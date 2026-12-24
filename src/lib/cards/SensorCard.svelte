<script lang="ts">
  // Current value with its unit and a sparkline of the last hours (history comes from Rust); a click opens it with a scale.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "../i18n";
  import { cardName } from "./cards";
  import { sparkline } from "./sparkline";
  import type { Card, Entity } from "../types";

  let { card, entity, onpopup }: { card: Card; entity: Entity; onpopup?: (cardId: string) => void } = $props();

  const REFRESH_MS = 5 * 60_000;
  let points = $state<[number, number][]>([]);
  const load = () =>
    invoke<[number, number][]>("get_sensor_history", { cardId: card.id })
      .then((p) => (points = p))
      .catch(() => {}); // keep the last graph; the next try is in a few minutes
  onMount(() => {
    load();
    const timer = setInterval(load, REFRESH_MS);
    return () => clearInterval(timer);
  });

  const unit = $derived(typeof entity.attrs.unit_of_measurement === "string" ? entity.attrs.unit_of_measurement : "");
  const line = $derived(sparkline(points, 120, 36));
</script>

<!-- Without a history there is nothing to open. -->
<svelte:element this={line ? "button" : "div"} type={line ? "button" : undefined} class="pcard graph" role={line ? "button" : undefined} onclick={line ? () => onpopup?.(card.id) : undefined}>
  <span class="name">{cardName(card, entity)}</span>
  <strong class="value">{entity.state}{unit ? ` ${unit}` : ""}</strong>
  {#if line}
    <svg viewBox="0 0 120 36" preserveAspectRatio="none" aria-hidden="true"><path d={line} /></svg>
  {:else}
    <small>{t.sensorNoHistory}</small>
  {/if}
</svelte:element>

<style>
  .graph {
    padding: var(--space-2) var(--space-3);
    gap: 2px;
  }
  .value {
    font-size: var(--font-lg);
    line-height: 1.2;
  }
  svg {
    width: 100%;
    /* A fixed base: with `flex: 1` the height follows the width and stretches the whole row. */
    flex: 1 0 28px;
    height: 28px;
  }
  path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
    stroke-linejoin: round;
  }
</style>
