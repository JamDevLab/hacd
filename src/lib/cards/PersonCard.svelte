<script lang="ts">
  // Person: the tile shows the zone. With the map on, a click opens the map popup; otherwise a layer shows the distance to home.
  import { invoke } from "@tauri-apps/api/core";
  import { domainIcon, isOn } from "../domainIcons";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, iconOf } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, map = false, onpopup }: { card: Card; entity: Entity; map?: boolean; onpopup?: (cardId: string) => void } = $props();

  const name = $derived(cardName(card, entity));
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const hasPosition = $derived(num(entity.attrs.latitude) !== null && num(entity.attrs.longitude) !== null);
  const opensMap = $derived(map && hasPosition);
  const meters = $derived(num(entity.attrs.distance_home_m));
  // The person's HA picture replaces the icon, unless the card has an icon of its own.
  const picture = $derived(typeof entity.attrs.entity_picture === "string" ? entity.attrs.entity_picture : "");
  let avatar = $state("");
  $effect(() => {
    picture;
    if (!picture || card.icon) return void (avatar = "");
    invoke<string | null>("get_person_avatar", { cardId: card.id })
      .then((a) => (avatar = a ?? ""))
      .catch(() => (avatar = ""));
  });
  const distance = $derived(meters === null ? "" : meters < 1000 ? `${meters} m` : `${(meters / 1000).toFixed(1)} km`);
</script>

{#snippet tile()}
  {#if avatar}<img class="avatar" src={avatar} alt="" draggable="false" />{:else}<Icon path={iconOf(card, domainIcon(entity.domain))} size={24} />{/if}
  <span class="name">{name}</span>
  <small>{stateLabel(entity.state)}</small>
  {#if card.distance && distance}<small class="far" class:beside={!opensMap}>{distance}</small>{/if}
{/snippet}

{#if opensMap}
  <CardShell on={isOn(entity.state)} {name} {tile} onmain={() => onpopup?.(card.id)} />
{:else}
  <CardShell on={isOn(entity.state)} {name} {tile} {layer} />
{/if}

{#snippet layer()}
  <div class="bar">{stateLabel(entity.state)}</div>
  <div class="body info">
    <span>{distance ? t.distanceHome(distance) : hasPosition ? "" : t.noLocation}</span>
    {#if hasPosition}<small>{t.mapOff}</small>{/if}
  </div>
{/snippet}

<style>
  .avatar {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    object-fit: cover;
  }
  .far {
    position: absolute;
    top: 6px;
    right: 8px;
  }
  /* Leaves room for the corner button. */
  .far.beside {
    right: 30px;
  }
  .info {
    font-size: var(--font-sm);
    align-items: flex-start;
    user-select: text;
  }
</style>
