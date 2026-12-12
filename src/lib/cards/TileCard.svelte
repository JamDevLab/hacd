<script lang="ts">
  // entity, button, switch and person: icon, name, state; a click toggles when the domain supports it.
  import PersonCard from "./PersonCard.svelte";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act, map = null }: { card: Card; entity: Entity; act: Act; map?: { distance: boolean } | null } = $props();
</script>

{#snippet body()}
  <Icon path={domainIcon(entity.domain)} size={24} />
  <span class="name">{cardName(card, entity)}</span>
  <small>{stateLabel(entity.state)}</small>
{/snippet}

{#if card.type === "person"}
  <PersonCard {card} {entity} {map} />
{:else}
  <button type="button" class="pcard" class:on={isOn(entity.state)} onclick={() => act("toggle")}>{@render body()}</button>
{/if}
