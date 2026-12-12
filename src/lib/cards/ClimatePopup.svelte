<script lang="ts">
  // All controls of a climate entity (air conditioners): target, HVAC mode, fan, swing, preset.
  import { mdiMinus, mdiPlus, mdiThermostat } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import { modeIcons, pretty } from "./climate";
  import PanelPopup from "./PanelPopup.svelte";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onclose }: { card: Card; entity: Entity; act: Act; onclose: () => void } = $props();

  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const list = (v: unknown) => (Array.isArray(v) ? (v as string[]) : []);
  const name = $derived(cardName(card, entity));
  const target = $derived(num(entity.attrs.temperature));
  const current = $derived(num(entity.attrs.current_temperature));
  const low = $derived(num(entity.attrs.target_temp_low));
  const high = $derived(num(entity.attrs.target_temp_high));
  const range = $derived(target === null && low !== null && high !== null);
  const humidity = $derived(num(entity.attrs.current_humidity));
  const modes = $derived(list(entity.attrs.hvac_modes));
  const step = $derived(Math.max(0.5, num(entity.attrs.target_temp_step) ?? 0.5));
  const fmt = (n: number | null) => (n === null ? "–" : `${Math.round(n * 10) / 10}°`);
  const selects = $derived(
    [
      { action: "fan_mode", label: t.fanMode, value: entity.attrs.fan_mode, options: list(entity.attrs.fan_modes) },
      { action: "swing_mode", label: t.swingMode, value: entity.attrs.swing_mode, options: list(entity.attrs.swing_modes) },
      { action: "preset_mode", label: t.presetMode, value: entity.attrs.preset_mode, options: list(entity.attrs.preset_modes) },
    ].filter((s) => s.options.length > 0),
  );
  const subtitle = $derived([stateLabel(entity.state), current !== null && `${t.currentTemp} ${fmt(current)}`, humidity !== null && `${humidity} %`].filter(Boolean).join(" · "));

  // Shows the new target at once; the next entity update replaces it.
  let pending = $state<number | null>(null);
  $effect(() => {
    entity.attrs.temperature;
    pending = null;
  });
  // Range mode (heat/cool): two targets, shown at once until the entity updates.
  let pendingRange = $state<[number, number] | null>(null);
  $effect(() => {
    entity.attrs.target_temp_low;
    entity.attrs.target_temp_high;
    pendingRange = null;
  });
  function nudgeRange(which: 0 | 1, by: number) {
    if (low === null || high === null) return;
    const min = num(entity.attrs.min_temp) ?? -Infinity;
    const max = num(entity.attrs.max_temp) ?? Infinity;
    const next: [number, number] = [...(pendingRange ?? [low, high])];
    next[which] = Math.min(max, Math.max(min, next[which] + by));
    if (next[0] > next[1]) next[1 - which] = next[which];
    pendingRange = next;
    act("range", next);
  }

  function nudge(by: number) {
    if (target === null) return;
    const min = num(entity.attrs.min_temp) ?? -Infinity;
    const max = num(entity.attrs.max_temp) ?? Infinity;
    pending = Math.min(max, Math.max(min, (pending ?? target) + by));
    act("temperature", pending);
  }
</script>

<PanelPopup title={name} {subtitle} {onclose}>
  {#if range}
    {#each [[t.rangeLow, 0], [t.rangeHigh, 1]] as [label, i]}
      <div class="stepper small">
        <span>{label}</span>
        <button type="button" class="secondary round" aria-label={t.cooler(name)} onclick={() => nudgeRange(i as 0 | 1, -step)}><Icon path={mdiMinus} /></button>
        <strong>{fmt((pendingRange ?? [low, high])[i as 0 | 1])}</strong>
        <button type="button" class="secondary round" aria-label={t.warmer(name)} onclick={() => nudgeRange(i as 0 | 1, step)}><Icon path={mdiPlus} /></button>
      </div>
    {/each}
  {:else if target !== null}
    <div class="stepper">
      <button type="button" class="secondary round" aria-label={t.cooler(name)} onclick={() => nudge(-step)}><Icon path={mdiMinus} /></button>
      <strong>{fmt(pending ?? target)}</strong>
      <button type="button" class="secondary round" aria-label={t.warmer(name)} onclick={() => nudge(step)}><Icon path={mdiPlus} /></button>
    </div>
  {/if}
  {#if modes.length > 0}
    <div class="modes" role="group" aria-label={t.modeLabel}>
      {#each modes as m}
        <button type="button" class="mode" aria-pressed={entity.state === m} onclick={() => act("mode", m)}>
          <Icon path={modeIcons[m] ?? mdiThermostat} size={18} />
          <span>{t.hvacModes[m] ?? pretty(m)}</span>
        </button>
      {/each}
    </div>
  {/if}
  {#each selects as s}
    <label class="field">
      <span>{s.label}</span>
      <select value={typeof s.value === "string" ? s.value : ""} onchange={(e) => act(s.action, e.currentTarget.value)}>
        {#each s.options as o}<option value={o}>{pretty(o)}</option>{/each}
      </select>
    </label>
  {/each}
</PanelPopup>

<style>
  .stepper {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
  }
  .stepper strong {
    min-width: 5ch;
    text-align: center;
    font-size: 36px;
  }
  .stepper.small strong {
    font-size: 28px;
  }
  .stepper.small span {
    width: 3em;
    color: var(--muted);
  }
  .round {
    width: 44px;
    height: 44px;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: 50%;
  }
  .modes {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .mode {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--fg);
    border: 1px solid var(--border);
    border-radius: 999px;
  }
  .mode[aria-pressed="true"] {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .field {
    display: grid;
    grid-template-columns: 7em 1fr;
    align-items: center;
    gap: var(--space-2);
  }
</style>
