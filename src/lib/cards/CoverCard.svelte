<script lang="ts">
  // Open, stop and close; a position slider when the cover reports `current_position`.
  import { mdiArrowDown, mdiArrowUp, mdiStop } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const position = $derived(typeof entity.attrs.current_position === "number" ? entity.attrs.current_position : null);
  const name = $derived(cardName(card, entity));
</script>

<div class="pcard" class:on={isOn(entity.state)}>
  <div class="row">
    <Icon path={domainIcon(entity.domain)} size={24} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{position === null ? "" : ` ${position}%`}</small>
  </div>
  <div class="row">
    <button type="button" class="secondary mini" aria-label={t.coverOpen(name)} onclick={() => act("open")}><Icon path={mdiArrowUp} /></button>
    <button type="button" class="secondary mini" aria-label={t.coverStop(name)} onclick={() => act("stop")}><Icon path={mdiStop} /></button>
    <button type="button" class="secondary mini" aria-label={t.coverClose(name)} onclick={() => act("close")}><Icon path={mdiArrowDown} /></button>
  </div>
  {#if position !== null}
    <input type="range" min="0" max="100" value={position} aria-label={t.positionOf(name)} onchange={(e) => act("position", Number(e.currentTarget.value))} />
  {/if}
</div>
