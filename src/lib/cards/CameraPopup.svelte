<script lang="ts">
  import { cardName } from "./cards";
  import CameraView from "./CameraView.svelte";
  import PanelPopup from "./PanelPopup.svelte";
  import type { Card, Entity } from "../types";

  let { card, entity, onclose }: { card: Card; entity: Entity; onclose: () => void } = $props();
</script>

<PanelPopup title={cardName(card, entity)} height="auto" {onclose}>
  <div class="view"><CameraView {card} {entity} fit="contain" seconds={1} /></div>
</PanelPopup>

<style>
  .view {
    display: grid;
    place-items: center;
    max-height: 60vh;
  }
</style>
