<script lang="ts">
  // Tile switches on/off and shows the target; the corner layer has a target stepper (steps of 5 %).
  import { mdiMinus, mdiPlus, mdiWaterPercent } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const name = $derived(cardName(card, entity));
  const on = $derived(entity.state === "on");
  const current = $derived(num(entity.attrs.current_humidity));
  let pending = $state<number | null>(null);
  $effect(() => {
    entity.attrs.humidity;
    pending = null;
  });
  const target = $derived(pending ?? num(entity.attrs.humidity));

  function nudge(by: number) {
    if (target === null) return;
    pending = Math.min(num(entity.attrs.max_humidity) ?? 100, Math.max(num(entity.attrs.min_humidity) ?? 0, target + by));
    act("humidity", pending);
  }
</script>

<CardShell {on} {name} onmain={() => act(on ? "off" : "on")} layer={target === null ? undefined : layer}>
  {#snippet tile()}
    <Icon path={iconOf(card, mdiWaterPercent)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{target === null ? "" : ` · ${target}%`}{current === null ? "" : ` (${t.humidityNow} ${current}%)`}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="body">
    <div class="row">
      <button type="button" class="secondary mini" aria-label="{t.humidityTarget}: −" onclick={() => nudge(-5)}><Icon path={mdiMinus} /></button>
      <strong>{target}%</strong>
      <button type="button" class="secondary mini" aria-label="{t.humidityTarget}: +" onclick={() => nudge(5)}><Icon path={mdiPlus} /></button>
    </div>
  </div>
{/snippet}
