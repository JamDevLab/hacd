<script lang="ts">
  // Tile with the latest still; a click opens the bigger view in a popup.
  import CameraView from "./CameraView.svelte";
  import { cardName } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, onpopup }: { card: Card; entity: Entity; onpopup?: (cardId: string) => void } = $props();
</script>

<button type="button" class="pcard cam" class:sideways={(card.rotate ?? 0) % 180 !== 0} aria-label={cardName(card, entity)} onclick={() => onpopup?.(card.id)}>
  <CameraView {card} {entity} />
</button>

<style>
  .cam {
    padding: 0;
    overflow: hidden;
    align-items: center;
  }
  /* Out of the layout, or the tall picture would stretch the grid rows. */
  .sideways {
    position: relative;
  }
  .sideways :global(img) {
    position: absolute;
    inset: 0;
  }
</style>
