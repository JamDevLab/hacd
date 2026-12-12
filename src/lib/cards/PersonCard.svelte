<script lang="ts">
  // Person: the tile shows the zone; the layer shows coordinates, accuracy and source (no map, nothing leaves the app).
  import { domainIcon, isOn } from "../domainIcons";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity }: { card: Card; entity: Entity } = $props();

  const name = $derived(cardName(card, entity));
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const lat = $derived(num(entity.attrs.latitude));
  const lon = $derived(num(entity.attrs.longitude));
  const accuracy = $derived(num(entity.attrs.gps_accuracy));
  const source = $derived(typeof entity.attrs.source === "string" ? entity.attrs.source : "");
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
    {#if lat !== null && lon !== null}
      <span>{lat.toFixed(4)}, {lon.toFixed(4)}</span>
      {#if accuracy !== null}<span>{t.accuracy(Math.round(accuracy))}</span>{/if}
      {#if source}<span>{t.locationSource(source)}</span>{/if}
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
