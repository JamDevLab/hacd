<script lang="ts">
  // Tile toggles open/close; the corner menu opens a layer (or the popup in detail mode) with has open, stop, close, presets and a slider.
  import { mdiArrowDown, mdiArrowUp, mdiStop } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, type Act } from "./cards";
  import { presetsOf } from "./cover";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onpopup }: { card: Card; entity: Entity; act: Act; onpopup?: (cardId: string) => void } = $props();

  const position = $derived(typeof entity.attrs.current_position === "number" ? entity.attrs.current_position : null);
  const name = $derived(cardName(card, entity));
</script>

<CardShell on={isOn(entity.state)} {name} onmain={() => act("toggle")} layer={card.detail ? undefined : layer} oncorner={card.detail ? () => onpopup?.(card.id) : undefined}>
  {#snippet tile()}
    <Icon path={domainIcon(entity.domain)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{position === null ? "" : ` ${position}%`}</small>
    {#if position !== null}<span class="meter" aria-hidden="true"><i style:width="{position}%"></i></span>{/if}
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="body">
    <div class="row">
      <button type="button" class="secondary mini" aria-label={t.coverOpen(name)} onclick={() => act("open")}><Icon path={mdiArrowUp} /></button>
      <button type="button" class="secondary mini" aria-label={t.coverStop(name)} onclick={() => act("stop")}><Icon path={mdiStop} /></button>
      <button type="button" class="secondary mini" aria-label={t.coverClose(name)} onclick={() => act("close")}><Icon path={mdiArrowDown} /></button>
      {#if position !== null && card.w > 1}
        {#each presetsOf(card) as p}
          <button type="button" class="secondary mini" aria-pressed={position === p} onclick={() => act("position", p)}>{p}</button>
        {/each}
      {/if}
    </div>
    {#if position !== null}
      <div class="row slider">
        <input type="range" min="0" max="100" value={position} aria-label={t.positionOf(name)} onchange={(e) => act("position", Number(e.currentTarget.value))} />
        <small>{position}%</small>
      </div>
    {/if}
  </div>
{/snippet}

<style>
  .meter {
    display: block;
    width: 100%;
    height: 4px;
    margin-top: auto;
    border-radius: 2px;
    background: color-mix(in srgb, currentColor 20%, transparent);
    overflow: hidden;
  }
  .meter i {
    display: block;
    height: 100%;
    background: currentColor;
    opacity: 0.8;
  }
  .slider small {
    min-width: 4ch;
    text-align: right;
  }
  button[aria-pressed="true"] {
    background: var(--accent);
    color: var(--on-accent);
  }
</style>
