<script lang="ts">
  // Tile toggles open/close; the corner layer has open, stop, close and a position slider when the cover reports one.
  import { mdiArrowDown, mdiArrowUp, mdiStop } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const position = $derived(typeof entity.attrs.current_position === "number" ? entity.attrs.current_position : null);
  const name = $derived(cardName(card, entity));
</script>

<CardShell on={isOn(entity.state)} {name} onmain={() => act("toggle")} {layer}>
  {#snippet tile()}
    <Icon path={domainIcon(entity.domain)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{position === null ? "" : ` ${position}%`}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="bar">{position === null ? "" : `${position}%`}</div>
  <div class="body">
    <div class="row">
      <button type="button" class="secondary mini" aria-label={t.coverOpen(name)} onclick={() => act("open")}><Icon path={mdiArrowUp} /></button>
      <button type="button" class="secondary mini" aria-label={t.coverStop(name)} onclick={() => act("stop")}><Icon path={mdiStop} /></button>
      <button type="button" class="secondary mini" aria-label={t.coverClose(name)} onclick={() => act("close")}><Icon path={mdiArrowDown} /></button>
    </div>
    {#if position !== null}
      <input type="range" min="0" max="100" value={position} aria-label={t.positionOf(name)} onchange={(e) => act("position", Number(e.currentTarget.value))} />
    {/if}
  </div>
{/snippet}
