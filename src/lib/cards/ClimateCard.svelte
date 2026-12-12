<script lang="ts">
  // Current and target temperature with plus/minus in 0.5 steps, and the HVAC mode.
  import { mdiMinus, mdiPlus } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { domainIcon, isOn } from "../domainIcons";
  import { t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const STEP = 0.5;
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  // Shows the new target at once; the next entity update replaces it.
  let pending = $state<number | null>(null);
  $effect(() => {
    entity.attrs.temperature;
    pending = null;
  });

  const target = $derived(pending ?? num(entity.attrs.temperature));
  const current = $derived(num(entity.attrs.current_temperature));
  const modes = $derived(Array.isArray(entity.attrs.hvac_modes) ? (entity.attrs.hvac_modes as string[]) : []);
  const name = $derived(cardName(card, entity));

  function nudge(by: number) {
    if (target === null) return;
    const min = num(entity.attrs.min_temp) ?? -Infinity;
    const max = num(entity.attrs.max_temp) ?? Infinity;
    pending = Math.min(max, Math.max(min, target + by));
    act("temperature", pending);
  }
</script>

<div class="pcard" class:on={isOn(entity.state)}>
  <div class="row">
    <Icon path={domainIcon(entity.domain)} size={24} />
    <span class="name">{name}</span>
    {#if current !== null}<small>{current}°</small>{/if}
  </div>
  {#if target !== null}
    <div class="row target">
      <button type="button" class="secondary mini" aria-label={t.cooler(name)} onclick={() => nudge(-STEP)}><Icon path={mdiMinus} /></button>
      <strong>{target}°</strong>
      <button type="button" class="secondary mini" aria-label={t.warmer(name)} onclick={() => nudge(STEP)}><Icon path={mdiPlus} /></button>
    </div>
  {/if}
  {#if modes.length}
    <select aria-label={t.hvacMode(name)} value={entity.state} onchange={(e) => act("mode", e.currentTarget.value)}>
      {#each modes as m}<option value={m}>{t.hvacModes[m] ?? m}</option>{/each}
    </select>
  {/if}
</div>

<style>
  .target {
    justify-content: center;
  }
  strong {
    min-width: 4ch;
    text-align: center;
    font-size: var(--font-xl);
  }
  select {
    width: 100%;
    height: 30px;
  }
</style>
