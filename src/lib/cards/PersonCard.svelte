<script lang="ts">
  // Person: the tile shows the zone. With the map on, a click opens the map popup; otherwise a layer shows the distance to home.
  import { domainIcon, isOn } from "../domainIcons";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, type PopupInfo } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, map = false, onpopup }: { card: Card; entity: Entity; map?: boolean; onpopup?: (p: PopupInfo) => void } = $props();

  const name = $derived(cardName(card, entity));
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const hasPosition = $derived(num(entity.attrs.latitude) !== null && num(entity.attrs.longitude) !== null);
  const meters = $derived(num(entity.attrs.distance_home_m));
  const distance = $derived(meters === null ? "" : meters < 1000 ? `${meters} m` : `${(meters / 1000).toFixed(1)} km`);
  const subtitle = $derived([stateLabel(entity.state), distance && t.distanceHome(distance)].filter(Boolean).join(" · "));
</script>

{#snippet tile()}
  <Icon path={domainIcon(entity.domain)} size={24} />
  <span class="name">{name}</span>
  <small>{stateLabel(entity.state)}</small>
{/snippet}

{#if map && hasPosition}
  <CardShell on={isOn(entity.state)} {name} {tile} onmain={() => onpopup?.({ cardId: card.id, title: name, subtitle })} />
{:else}
  <CardShell on={isOn(entity.state)} {name} {tile} {layer} />
{/if}

{#snippet layer()}
  <div class="bar">{stateLabel(entity.state)}</div>
  <div class="body info">
    <span>{distance ? t.distanceHome(distance) : t.noLocation}</span>
  </div>
{/snippet}

<style>
  .info {
    font-size: var(--font-sm);
    align-items: flex-start;
    user-select: text;
  }
</style>
