<script lang="ts">
  // Person: the tile shows the zone; the layer shows distance to home (no map, nothing leaves the app).
  import { domainIcon, isOn } from "../domainIcons";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity }: { card: Card; entity: Entity } = $props();

  const name = $derived(cardName(card, entity));
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const meters = $derived(num(entity.attrs.distance_home_m));
  const distance = $derived(meters === null ? "" : meters < 1000 ? `${meters} m` : `${(meters / 1000).toFixed(1)} km`);
</script>

<CardShell on={isOn(entity.state)} {name} {layer}>
  {#snippet tile()}
    <Icon path={domainIcon(entity.domain)} size={24} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="bar">{stateLabel(entity.state)}</div>
  <div class="body info">
    {#if distance}
      <span>{t.distanceHome(distance)}</span>
    {:else}
      <span>{t.noLocation}</span>
    {/if}
  </div>
{/snippet}

<style>
  .info {
    font-size: var(--font-sm);
    align-items: flex-start;
    user-select: text;
  }
</style>
