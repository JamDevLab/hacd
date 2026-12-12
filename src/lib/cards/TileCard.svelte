<script lang="ts">
  // entity, button, switch and person: icon, name, state; a click toggles when the domain supports it.
  import PersonCard from "./PersonCard.svelte";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel } from "../i18n";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act, map = false, onpopup }: { card: Card; entity: Entity; act: Act; map?: boolean; onpopup?: (cardId: string) => void } = $props();
</script>

{#snippet body()}
  <Icon path={iconOf(card, domainIcon(entity.domain))} size={24} />
  <span class="name">{cardName(card, entity)}</span>
  <small>{stateLabel(entity.state)}</small>
{/snippet}

{#if card.type === "person"}
  <PersonCard {card} {entity} {map} {onpopup} />
{:else}
  <button type="button" class="pcard" class:on={isOn(entity.state)} onclick={() => act("toggle")}>{@render body()}</button>
{/if}
