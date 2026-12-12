<script lang="ts">
  // The quick panel grid: one CSS grid, cards placed in order with their column/row spans.
  import { missing, type Value } from "./cards";
  import "./cards.css";
  import CameraCard from "./CameraCard.svelte";
  import ClimateCard from "./ClimateCard.svelte";
  import CoverCard from "./CoverCard.svelte";
  import CustomCard from "./CustomCard.svelte";
  import LightCard from "./LightCard.svelte";
  import TileCard from "./TileCard.svelte";
  import type { Entity, PanelLayout } from "../types";

  let { layout, entities, pending = [], map = false, onpopup, onaction }: {
    layout: PanelLayout;
    entities: Entity[];
    pending?: string[];
    map?: boolean;
    onpopup?: (cardId: string) => void;
    onaction: (cardId: string, action: string, value?: Value) => void;
  } = $props();

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
</script>

<div class="grid" style:grid-template-columns="repeat({layout.columns}, minmax(0, 1fr))">
  {#each layout.cards as card (card.id)}
    {@const entity = byId.get(card.entity) ?? missing(card.entity)}
    {@const act = (action: string, value?: Value) => onaction(card.id, action, value)}
    <div class="cell" class:pending={pending.includes(card.id)} style:grid-column="span {Math.min(card.w, layout.columns)}" style:grid-row="span {card.h}">
      {#if card.type === "light"}
        <LightCard {card} {entity} {act} />
      {:else if card.type === "cover"}
        <CoverCard {card} {entity} {act} />
      {:else if card.type === "climate"}
        <ClimateCard {card} {entity} {act} {onpopup} />
      {:else if card.type === "camera"}
        <CameraCard {card} {entity} {onpopup} />
      {:else if card.type === "custom"}
        <CustomCard {card} {entity} {act} />
      {:else}
        <TileCard {card} {entity} {act} {map} {onpopup} />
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
