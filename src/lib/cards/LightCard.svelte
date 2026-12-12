<script lang="ts">
  // Toggle plus a brightness slider (light.turn_on brightness_pct) for dimmable lights.
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const modes = $derived(entity.attrs.supported_color_modes);
  const dimmable = $derived(Array.isArray(modes) && modes.some((m) => m !== "onoff"));
  const percent = $derived(typeof entity.attrs.brightness === "number" ? Math.round((entity.attrs.brightness / 255) * 100) : 0);
  const name = $derived(cardName(card, entity));
</script>

<div class="pcard" class:on={isOn(entity.state)}>
  <button type="button" class="row head" onclick={() => act("toggle")}>
    <Icon path={domainIcon(entity.domain)} size={24} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{dimmable && isOn(entity.state) ? ` ${percent}%` : ""}</small>
  </button>
  {#if dimmable}
    <input type="range" min="1" max="100" value={percent || 1} disabled={!isOn(entity.state)} aria-label={t.brightnessOf(name)} onchange={(e) => act("brightness", Number(e.currentTarget.value))} />
  {/if}
</div>

<style>
  .head {
    height: auto;
    padding: 0;
    background: none;
    color: inherit;
    border: none;
    font-weight: 400;
    text-align: left;
  }
</style>
