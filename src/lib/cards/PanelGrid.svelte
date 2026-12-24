<script lang="ts">
  // The quick panel grid: one CSS grid, cards placed in order with their column/row spans.
  import { cardColors, cardName, missing, type Value } from "./cards";
  import "./cards.css";
  import CameraCard from "./CameraCard.svelte";
  import ClimateCard from "./ClimateCard.svelte";
  import CoverCard from "./CoverCard.svelte";
  import CustomCard from "./CustomCard.svelte";
  import AlarmCard from "./AlarmCard.svelte";
  import HumidifierCard from "./HumidifierCard.svelte";
  import LightCard from "./LightCard.svelte";
  import LockCard from "./LockCard.svelte";
  import MediaCard from "./MediaCard.svelte";
  import PrinterCard from "./PrinterCard.svelte";
  import SensorCard from "./SensorCard.svelte";
  import VacuumCard from "./VacuumCard.svelte";
  import WeatherCard from "./WeatherCard.svelte";
  import TileCard from "./TileCard.svelte";
  import { t } from "../i18n";
  import type { Entity, PanelLayout } from "../types";

  let { layout, entities, pending = [], map = false, editor, onpopup, onaction }: {
    layout: PanelLayout;
    entities: Entity[];
    pending?: string[];
    map?: boolean;
    /** Settings window: cards become selectable (with `onmove` also draggable) instead of working. */
    editor?: { selected: string; onselect: (id: string) => void; onmove?: (from: number, to: number) => void };
    onpopup?: (cardId: string) => void;
    onaction: (cardId: string, action: string, value?: Value) => void;
  } = $props();

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
  let dragFrom = $state<number | null>(null);
  let dragOver = $state<number | null>(null);

  function drop(to: number) {
    if (dragFrom !== null && dragFrom !== to) editor?.onmove?.(dragFrom, to);
    dragFrom = dragOver = null;
  }
</script>

<div class="grid" style:grid-template-columns="repeat({layout.columns}, minmax(0, 1fr))">
  {#each layout.cards as card, i (`${card.id} ${card.entity} ${card.hours}`)}
    {@const entity = byId.get(card.entity) ?? missing(card.entity)}
    {@const act = (action: string, value?: Value) => onaction(card.id, action, value)}
    <div
      class="cell"
      class:pending={pending.includes(card.id)}
      class:over={dragOver === i && dragFrom !== i}
      class:colored={!!cardColors[card.color ?? ""]}
      style:--card-color={cardColors[card.color ?? ""]?.bg}
      style:--card-on={cardColors[card.color ?? ""]?.fg}
      style:grid-column="span {Math.min(card.w, layout.columns)}"
      style:grid-row="span {card.h}"
      role="presentation"
      ondragover={(ev) => { if (editor && dragFrom !== null) { ev.preventDefault(); dragOver = i; } }}
      ondrop={(ev) => { ev.preventDefault(); drop(i); }}
    >
      <!-- inert: while editing, a click selects the card and never switches a real device -->
      <div class="face" inert={!!editor}>
      {#if card.type === "spacer"}
        <div class="spacer" class:marked={!!editor}>{#if editor}{t.cardTypes.spacer}{/if}</div>
      {:else if card.type === "light"}
        <LightCard {card} {entity} {act} />
      {:else if card.type === "cover"}
        <CoverCard {card} {entity} {act} {onpopup} />
      {:else if card.type === "climate"}
        <ClimateCard {card} {entity} {act} {onpopup} />
      {:else if card.type === "camera"}
        <CameraCard {card} {entity} {onpopup} />
      {:else if card.type === "lock"}
        <LockCard {card} {entity} {act} />
      {:else if card.type === "vacuum"}
        <VacuumCard {card} {entity} {act} />
      {:else if card.type === "humidifier"}
        <HumidifierCard {card} {entity} {act} />
      {:else if card.type === "alarm"}
        <AlarmCard {card} {entity} {act} />
      {:else if card.type === "printer"}
        <PrinterCard {card} {entity} {entities} {onpopup} />
      {:else if card.type === "sensor"}
        <SensorCard {card} {entity} {onpopup} />
      {:else if card.type === "weather"}
        <WeatherCard {card} {entity} />
      {:else if card.type === "media_player"}
        <MediaCard {card} {entity} {act} {onpopup} />
      {:else if card.type === "custom" || card.type === "assist" || card.type === "command"}
        <CustomCard {card} {entity} {act} />
      {:else}
        <TileCard {card} {entity} {act} {map} {onpopup} />
      {/if}
      </div>
      {#if editor}
        <button
          type="button"
          class="pick"
          class:selected={editor.selected === card.id}
          aria-pressed={editor.selected === card.id}
          aria-label={card.type === "spacer" ? t.cardTypes.spacer : cardName(card, entity)}
          draggable={!!editor.onmove}
          onclick={() => editor.onselect(card.id)}
          ondragstart={(ev) => { dragFrom = i; ev.dataTransfer?.setData("text/plain", card.id); }}
          ondragend={() => (dragFrom = dragOver = null)}
        ></button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-auto-rows: minmax(76px, auto);
    gap: var(--space-2);
  }
  .cell {
    min-width: 0;
    position: relative;
  }
  .cell.colored :global(.pcard.on) {
    background: var(--card-color);
    border-color: var(--card-color);
    color: var(--card-on);
  }
  .spacer {
    height: 100%;
    min-height: 76px;
  }
  .spacer.marked {
    box-sizing: border-box;
    display: grid;
    place-items: center;
    border: 1px dashed var(--muted);
    border-radius: 12px;
    color: var(--muted);
    font-size: var(--font-sm);
  }
  .face {
    height: 100%;
  }
  .pick {
    position: absolute;
    inset: 0;
    z-index: 2;
    width: 100%;
    height: 100%; /* base.css gives buttons a fixed height */
    padding: 0;
    background: transparent;
    border: 2px solid transparent;
    border-radius: 12px;
    cursor: grab;
  }
  .pick:hover {
    border-color: var(--border);
  }
  .pick.selected {
    /* The gap keeps the ring visible on cards in the accent colour. */
    box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--accent);
  }
  .cell.over {
    outline: 2px dashed var(--accent);
    outline-offset: 2px;
    border-radius: 12px;
  }
  /* Waiting for HA: a small spinner in the bottom corner and a slightly dimmed card. */
  .cell.pending {
    pointer-events: none;
  }
  .cell.pending::after {
    content: "";
    position: absolute;
    bottom: 8px;
    right: 8px;
    width: 12px;
    height: 12px;
    border: 2px solid currentColor;
    border-top-color: transparent;
    border-radius: 50%;
    opacity: 0.7;
    animation: spin 0.8s linear infinite;
  }
  .cell.pending :global(.pcard) {
    opacity: 0.75;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .cell.pending::after {
      animation: none;
    }
  }
</style>
