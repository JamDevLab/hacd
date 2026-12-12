<script lang="ts">
  // entity, button, switch and person: icon, name, state; a click toggles when the domain supports it.
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act, canMap = false }: { card: Card; entity: Entity; act: Act; canMap?: boolean } = $props();
</script>

{#snippet body()}
  <Icon path={domainIcon(entity.domain)} size={24} />
  <span class="name">{cardName(card, entity)}</span>
  <small>{stateLabel(entity.state)}</small>
{/snippet}

{#if card.type === "person" && canMap}
  <button type="button" class="pcard" class:on={isOn(entity.state)} title={t.showOnMap} onclick={() => act("map")}>{@render body()}</button>
{:else if card.type === "person"}
  <div class="pcard" class:on={isOn(entity.state)}>{@render body()}</div>
{:else}
  <button type="button" class="pcard" class:on={isOn(entity.state)} onclick={() => act("toggle")}>{@render body()}</button>
{/if}
