<script lang="ts">
  // The history graph with its scale, times and the value under the mouse.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { lang, t } from "../i18n";
  import { cardName } from "./cards";
  import PanelPopup from "./PanelPopup.svelte";
  import { nearest, scaled, sparkline, withUnit, type Point } from "./sparkline";
  import type { Card, Entity } from "../types";

  let { card, entity, onclose }: { card: Card; entity: Entity; onclose: () => void } = $props();

  const HEIGHT = 180;
  let points = $state<Point[]>([]);
  let loaded = $state(false);
  // Width in pixels, set by Svelte (`bind:clientWidth`), so that text and line are not stretched.
  let width = $state(0);
  let marked = $state(-1);
  onMount(() => {
    invoke<Point[]>("get_sensor_history", { cardId: card.id })
      .then((p) => (points = p))
      .catch(() => {})
      .finally(() => (loaded = true));
  });

  const unit = $derived(typeof entity.attrs.unit_of_measurement === "string" ? entity.attrs.unit_of_measurement : "");
  const values = $derived(points.map((p) => p[1]));
  const [low, high] = $derived([Math.min(...values), Math.max(...values)]);
  // A constant value is drawn in the middle and needs one label.
  const scale = $derived(high > low ? [high, (low + high) / 2, low] : [low]);
  const at = $derived(scaled(points, width, HEIGHT));

  const day = (p?: Point) => p && new Date(p[0] * 1000).toDateString();
  const dated = $derived(day(points[0]) !== day(points.at(-1)));
  const time = (p: Point) =>
    new Date(p[0] * 1000).toLocaleString(lang, { hour: "2-digit", minute: "2-digit", ...(dated && { day: "2-digit", month: "2-digit" }) });

  function point(e: PointerEvent) {
    marked = nearest(at, e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left);
  }
</script>

<PanelPopup title={cardName(card, entity)} subtitle={`${entity.state}${unit ? ` ${unit}` : ""}`} {onclose}>
  {#if points.length > 1}
    <div class="chart" style:height="{HEIGHT}px">
      <div class="scale" class:flat={scale.length === 1}>
        {#each scale as value}<span>{withUnit(value, unit)}</span>{/each}
      </div>
      <div class="plot" role="img" aria-label="{withUnit(low, unit)} / {withUnit(high, unit)}" bind:clientWidth={width} onpointermove={point} onpointerdown={point} onpointerleave={() => (marked = -1)}>
        <svg {width} height={HEIGHT}>
          {#each scale.length === 1 ? [0.5] : [0, 0.5, 1] as part}
            <line class="grid" x1="0" x2={width} y1={2 + part * (HEIGHT - 4)} y2={2 + part * (HEIGHT - 4)} />
          {/each}
          <path d={sparkline(points, width, HEIGHT)} />
          {#if at[marked]}
            <line class="cursor" x1={at[marked][0]} x2={at[marked][0]} y1="0" y2={HEIGHT} />
            <circle cx={at[marked][0]} cy={at[marked][1]} r="4" />
          {/if}
        </svg>
        {#if at[marked]}
          <!-- On the side with more room. -->
          <div class="bubble" style={at[marked][0] > width / 2 ? `right: ${width - at[marked][0] + 10}px` : `left: ${at[marked][0] + 10}px`}>
            <strong>{withUnit(points[marked][1], unit)}</strong>
            <small>{time(points[marked])}</small>
          </div>
        {/if}
        <div class="times"><span>{time(points[0])}</span><span>{time(points[points.length - 1])}</span></div>
      </div>
    </div>
  {:else if loaded}
    <small>{t.sensorNoHistory}</small>
  {/if}
</PanelPopup>

<style>
  .chart {
    display: flex;
    gap: var(--space-2);
    /* Room for half of the first label and for the times. */
    margin: 6px 0 22px;
  }
  .scale {
    flex: none;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    margin: -6px 0;
    text-align: right;
  }
  .scale.flat {
    justify-content: center;
  }
  .scale,
  .times {
    font-size: 11px;
    line-height: 16px;
    color: var(--muted);
  }
  .plot {
    position: relative;
    flex: 1;
    min-width: 0;
    touch-action: none;
  }
  /* Out of the layout, or its width would keep the plot from shrinking. */
  svg {
    position: absolute;
    inset: 0;
    overflow: visible;
  }
  path {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    stroke-linejoin: round;
  }
  .grid {
    stroke: var(--border);
  }
  .cursor {
    stroke: var(--muted);
  }
  circle {
    fill: var(--accent);
    stroke: var(--surface);
    stroke-width: 1.5;
  }
  .bubble {
    position: absolute;
    top: 4px;
    display: flex;
    flex-direction: column;
    padding: 4px 8px;
    white-space: nowrap;
    pointer-events: none;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 6px;
  }
  .bubble small {
    color: var(--muted);
  }
  .times {
    position: absolute;
    top: calc(100% + 4px);
    inset-inline: 0;
    display: flex;
    justify-content: space-between;
  }
</style>
