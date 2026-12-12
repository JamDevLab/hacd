<script lang="ts">
  // Tile toggles; the corner layer has a brightness slider and, for colour lights, hue and saturation sliders.
  import { mdiBrightness6, mdiPalette } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import LayerSwitch from "./LayerSwitch.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import { hsOf } from "./color";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const COLOR_MODES = ["hs", "xy", "rgb", "rgbw", "rgbww"];
  const modes = $derived(Array.isArray(entity.attrs.supported_color_modes) ? (entity.attrs.supported_color_modes as string[]) : []);
  const dimmable = $derived(modes.some((m) => m !== "onoff"));
  const colorable = $derived(modes.some((m) => COLOR_MODES.includes(m)));
  const percent = $derived(typeof entity.attrs.brightness === "number" ? Math.round((entity.attrs.brightness / 255) * 100) : 0);
  const name = $derived(cardName(card, entity));
  const on = $derived(isOn(entity.state));

  let view = $state("brightness");
  let hue = $state(0);
  let sat = $state(100);
  // Follows the entity; dragging a slider only changes the local value until it is released.
  $effect(() => {
    [hue, sat] = hsOf(entity.attrs);
  });
</script>

<CardShell {on} {name} onmain={() => act("toggle")} layer={dimmable ? layer : undefined}>
  {#snippet tile()}
    <Icon path={iconOf(card, domainIcon(entity.domain))} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{dimmable && on ? ` ${percent}%` : ""}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="bar">
    {#if colorable}
      <LayerSwitch bind:value={view} items={[{ id: "brightness", icon: mdiBrightness6, label: t.tabBrightness }, { id: "color", icon: mdiPalette, label: t.tabColor }]} />
    {:else}
      {percent}%
    {/if}
  </div>
  <div class="body">
    {#if view === "color" && colorable}
      <input type="range" class="hue" min="0" max="360" bind:value={hue} aria-label={t.hueOf(name)} onchange={() => act("color", [hue, sat])} />
      <input type="range" class="sat" min="0" max="100" bind:value={sat} style:--hue-color="hsl({hue} 100% 50%)" aria-label={t.saturationOf(name)} onchange={() => act("color", [hue, sat])} />
    {:else}
      <input type="range" min="1" max="100" value={percent || 1} disabled={!on} aria-label={t.brightnessOf(name)} onchange={(e) => act("brightness", Number(e.currentTarget.value))} />
    {/if}
  </div>
{/snippet}
