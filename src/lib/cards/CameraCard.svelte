<script lang="ts">
  // Tile with the latest still; a click opens the bigger view in a popup.
  import CameraView from "./CameraView.svelte";
  import { cardName } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, onpopup }: { card: Card; entity: Entity; onpopup?: (cardId: string) => void } = $props();
</script>

<button type="button" class="pcard cam" aria-label={cardName(card, entity)} onclick={() => onpopup?.(card.id)}>
  <CameraView {card} {entity} />
</button>

<style>
  .cam {
    padding: 0;
    overflow: hidden;
    align-items: center;
    position: relative;
  }
  /* Out of the layout, or the picture would stretch the grid rows. */
  .cam :global(img) {
    position: absolute;
    inset: 0;
  }
</style>
