<script lang="ts">
  // Tile: target and current temperature, state colour; a click switches on/off. Corner layer: target stepper and HVAC modes.
  import { mdiFire, mdiMinus, mdiPlus, mdiThermostat } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { isOn } from "../domainIcons";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import LayerSwitch from "./LayerSwitch.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import { modeIcons } from "./climate";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onpopup }: { card: Card; entity: Entity; act: Act; onpopup?: (cardId: string) => void } = $props();

  const num = (v: unknown) => (typeof v === "number" ? v : null);
  // Shows the new target at once; the next entity update replaces it.
  let pending = $state<number | null>(null);
  $effect(() => {
    entity.attrs.temperature;
    pending = null;
  });
  let view = $state("temperature");

  const target = $derived(pending ?? num(entity.attrs.temperature));
  const low = $derived(num(entity.attrs.target_temp_low));
  const high = $derived(num(entity.attrs.target_temp_high));
  const current = $derived(num(entity.attrs.current_temperature));
  const modes = $derived(Array.isArray(entity.attrs.hvac_modes) ? (entity.attrs.hvac_modes as string[]) : []);
  const name = $derived(cardName(card, entity));
  const on = $derived(isOn(entity.state));
  // The action wins over the mode (an "auto" thermostat that is idle is neither warm nor cold).
  const tone = $derived.by(() => {
    const action = entity.attrs.hvac_action;
    if (action === "heating" || entity.state === "heat") return "heat";
    if (action === "cooling" || entity.state === "cool") return "cool";
    return "";
  });
  // The service snaps to half degrees, so a finer entity step is not usable.
  const step = $derived(Math.max(0.5, num(entity.attrs.target_temp_step) ?? 0.5));
  const fmt = (n: number | null) => (n === null ? "–" : `${Math.round(n * 10) / 10}°`);

  function nudge(by: number) {
    if (target === null) return;
    const min = num(entity.attrs.min_temp) ?? -Infinity;
    const max = num(entity.attrs.max_temp) ?? Infinity;
    pending = Math.min(max, Math.max(min, target + by));
    act("temperature", pending);
  }
</script>

<!-- a click switches on/off; detail cards (air conditioners) open the popup from the corner menu, the others get a small layer -->
<CardShell {on} {tone} {name} onmain={() => act(entity.state === "off" ? "on" : "off")} layer={card.detail ? undefined : layer} oncorner={card.detail ? () => onpopup?.(card.id) : undefined}>
  {#snippet tile()}
    <span class="top">
      <Icon path={iconOf(card, modeIcons[entity.state] ?? mdiThermostat)} size={20} />
      {#if card.w > 1}<small>{stateLabel(entity.state)}</small>{/if}
    </span>
    <span class="name">{name}</span>
    <span class="temps" class:big={card.h > 1}>
      <strong>{target === null && low !== null && high !== null ? `${fmt(low)}–${fmt(high)}` : fmt(target)}</strong>
      {#if current !== null}<small title={t.currentTemp}>{fmt(current)}</small>{/if}
    </span>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="bar">
    {#if modes.length > 1}
      <LayerSwitch bind:value={view} items={[{ id: "temperature", icon: mdiThermostat, label: t.tabTemperature }, { id: "mode", icon: mdiFire, label: t.tabMode }]} />
    {/if}
  </div>
  <div class="body">
    {#if view === "mode" && modes.length > 1}
      <div class="row">
        {#each modes as m}
          <button type="button" class="chip" aria-pressed={entity.state === m} title={t.hvacModes[m] ?? m} aria-label={t.hvacModes[m] ?? m} onclick={() => act("mode", m)}>
            <Icon path={modeIcons[m] ?? mdiThermostat} size={16} />
          </button>
        {/each}
      </div>
    {:else if target !== null}
      <div class="row stepper">
        <button type="button" class="secondary mini" aria-label={t.cooler(name)} onclick={() => nudge(-step)}><Icon path={mdiMinus} /></button>
        <strong>{fmt(target)}</strong>
        <button type="button" class="secondary mini" aria-label={t.warmer(name)} onclick={() => nudge(step)}><Icon path={mdiPlus} /></button>
      </div>
    {/if}
  </div>
{/snippet}

<style>
  .top {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    opacity: 0.9;
  }
  .temps {
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
    line-height: 1.1;
  }
  .temps strong {
    font-size: var(--font-xl);
  }
  .temps.big strong {
    font-size: 32px;
  }
  .stepper strong {
    min-width: 4ch;
    text-align: center;
    font-size: var(--font-lg);
  }
  .chip {
    width: 24px;
    height: 24px;
    padding: 0;
    display: grid;
    place-items: center;
    background: transparent;
    color: var(--fg);
    border: 1px solid var(--border);
    border-radius: 50%;
  }
  .chip[aria-pressed="true"] {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .row {
    flex-wrap: wrap;
  }
</style>
