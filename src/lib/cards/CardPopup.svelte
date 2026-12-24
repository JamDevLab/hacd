<script lang="ts">
  // Picks the popup for a card type; the quick panel renders at most one at a time.
  import CameraPopup from "./CameraPopup.svelte";
  import ClimatePopup from "./ClimatePopup.svelte";
  import CoverPopup from "./CoverPopup.svelte";
  import MediaPopup from "./MediaPopup.svelte";
  import PersonPopup from "./PersonPopup.svelte";
  import PrinterPopup from "./PrinterPopup.svelte";
  import SensorPopup from "./SensorPopup.svelte";
  import type { Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, entities, act, onclose }: { card: Card; entity: Entity; entities: Entity[]; act: Act; onclose: () => void } = $props();
</script>

{#if card.type === "person"}
  <PersonPopup {card} {entity} {onclose} />
{:else if card.type === "camera"}
  <CameraPopup {card} {entity} {onclose} />
{:else if card.type === "printer"}
  <PrinterPopup {card} {entity} {entities} {act} {onclose} />
{:else if card.type === "sensor"}
  <SensorPopup {card} {entity} {onclose} />
{:else if card.type === "media_player"}
  <MediaPopup {card} {entity} {act} {onclose} />
{:else if card.type === "cover"}
  <CoverPopup {card} {entity} {act} {onclose} />
{:else if card.type === "climate"}
  <ClimatePopup {card} {entity} {act} {onclose} />
{/if}
