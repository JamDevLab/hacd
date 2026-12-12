<script lang="ts">
  // The quick panel grid: one CSS grid, cards placed in order with their column/row spans.
  import { missing } from "./cards";
  import "./cards.css";
  import CameraCard from "./CameraCard.svelte";
  import ClimateCard from "./ClimateCard.svelte";
  import CoverCard from "./CoverCard.svelte";
  import CustomCard from "./CustomCard.svelte";
  import LightCard from "./LightCard.svelte";
  import TileCard from "./TileCard.svelte";
  import type { Entity, PanelLayout } from "../types";

  let { layout, entities, onaction }: {
    layout: PanelLayout;
    entities: Entity[];
    onaction: (cardId: string, action: string, value?: number | string) => void;
  } = $props();

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
</script>

<div class="grid" style:grid-template-columns="repeat({layout.columns}, minmax(0, 1fr))">
  {#each layout.cards as card (card.id)}
    {@const entity = byId.get(card.entity) ?? missing(card.entity)}
    {@const act = (action: string, value?: number | string) => onaction(card.id, action, value)}
    <div class="cell" style:grid-column="span {Math.min(card.w, layout.columns)}" style:grid-row="span {card.h}">
      {#if card.type === "light"}
        <LightCard {card} {entity} {act} />
      {:else if card.type === "cover"}
        <CoverCard {card} {entity} {act} />
      {:else if card.type === "climate"}
        <ClimateCard {card} {entity} {act} />
      {:else if card.type === "camera"}
        <CameraCard {card} {entity} />
      {:else if card.type === "custom"}
        <CustomCard {card} {entity} {act} />
      {:else}
        <TileCard {card} {entity} {act} />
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
  }
</style>
