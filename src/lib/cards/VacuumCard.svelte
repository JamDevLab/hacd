<script lang="ts">
  // Tile starts or pauses; the corner layer has start, pause, stop, back to base and locate.
  import { mdiHome, mdiMapMarker, mdiPause, mdiPlay, mdiRobotVacuum, mdiStop } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const name = $derived(cardName(card, entity));
  const cleaning = $derived(entity.state === "cleaning");
  const battery = $derived(typeof entity.attrs.battery_level === "number" ? entity.attrs.battery_level : null);
  const buttons = $derived([
    { action: "start", icon: mdiPlay, label: t.vacuumStart },
    { action: "pause", icon: mdiPause, label: t.vacuumPause },
    { action: "stop", icon: mdiStop, label: t.vacuumStop },
    { action: "home", icon: mdiHome, label: t.vacuumHome },
    { action: "locate", icon: mdiMapMarker, label: t.vacuumLocate },
  ]);
</script>

<CardShell on={cleaning} {name} onmain={() => act(cleaning ? "pause" : "start")} {layer}>
  {#snippet tile()}
    <Icon path={iconOf(card, mdiRobotVacuum)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}{battery === null ? "" : ` · ${battery}%`}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="body">
    <div class="row">
      {#each buttons as b}
        <button type="button" class="secondary mini" title={b.label} aria-label="{b.label}: {name}" onclick={() => act(b.action)}><Icon path={b.icon} /></button>
      {/each}
    </div>
  </div>
{/snippet}
