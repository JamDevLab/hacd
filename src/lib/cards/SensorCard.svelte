<script lang="ts">
  // Display only: current value with its unit and a sparkline of the last hours (history comes from Rust).
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "../i18n";
  import { cardName } from "./cards";
  import { sparkline } from "./sparkline";
  import type { Card, Entity } from "../types";

  let { card, entity }: { card: Card; entity: Entity } = $props();

  const REFRESH_MS = 5 * 60_000;
  let points = $state<[number, number][]>([]);
  const load = () =>
    invoke<[number, number][]>("get_sensor_history", { cardId: card.id })
      .then((p) => (points = p))
      .catch(() => (points = []));
  onMount(() => {
    load();
    const timer = setInterval(load, REFRESH_MS);
    return () => clearInterval(timer);
  });

  const unit = $derived(typeof entity.attrs.unit_of_measurement === "string" ? entity.attrs.unit_of_measurement : "");
  const line = $derived(sparkline(points, 120, 36));
</script>

<div class="pcard">
  <span class="name">{cardName(card, entity)}</span>
  <strong class="value">{entity.state}{unit ? ` ${unit}` : ""}</strong>
  {#if line}
    <svg viewBox="0 0 120 36" preserveAspectRatio="none" aria-hidden="true"><path d={line} /></svg>
  {:else}
    <small>{t.sensorNoHistory}</small>
  {/if}
</div>

<style>
  .value {
    font-size: var(--font-xl);
  }
  svg {
    width: 100%;
    height: 36px;
    margin-top: auto;
  }
  path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
    stroke-linejoin: round;
  }
</style>
