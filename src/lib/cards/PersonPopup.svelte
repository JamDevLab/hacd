<script lang="ts">
  // Map popup of a person card: zone, distance, when HA last updated the position, and the map.
  import { onMount } from "svelte";
  import { stateLabel, t } from "../i18n";
  import { ago } from "./ago";
  import { cardName } from "./cards";
  import PanelPopup from "./PanelPopup.svelte";
  import PersonMap from "./PersonMap.svelte";
  import type { Card, Entity } from "../types";

  let { card, entity, onclose }: { card: Card; entity: Entity; onclose: () => void } = $props();

  let now = $state(Date.now() / 1000);
  onMount(() => {
    const timer = setInterval(() => (now = Date.now() / 1000), 30_000);
    return () => clearInterval(timer);
  });

  const meters = $derived(typeof entity.attrs.distance_home_m === "number" ? entity.attrs.distance_home_m : null);
  const distance = $derived(meters === null ? "" : t.distanceHome(meters < 1000 ? `${meters} m` : `${(meters / 1000).toFixed(1)} km`));
  const subtitle = $derived([stateLabel(entity.state), distance].filter(Boolean).join(" · "));
  const note = $derived(entity.updated ? t.updatedAgo(ago(entity.updated, now)) : "");
</script>

<PanelPopup title={cardName(card, entity)} {subtitle} {note} height="min(62vh, 420px)" {onclose}>
  <PersonMap cardId={card.id} {entity} />
</PanelPopup>
