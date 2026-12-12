<script lang="ts">
  // Tile shows the state; the layer (opened by the tile) arms home, away, night or disarms.
  import { mdiShieldHomeOutline, mdiShieldLockOutline, mdiShieldOffOutline } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const name = $derived(cardName(card, entity));
  const armed = $derived(entity.state.startsWith("armed"));
  const modes = $derived([
    { action: "arm_home", label: t.alarmHome },
    { action: "arm_away", label: t.alarmAway },
    { action: "arm_night", label: t.alarmNight },
  ]);
  let open = $state(false);
  const run = (action: string) => {
    open = false;
    act(action);
  };
</script>

<CardShell bind:open on={armed} tone={entity.state === "triggered" ? "heat" : ""} {name} {layer}>
  {#snippet tile()}
    <Icon path={iconOf(card, armed ? mdiShieldLockOutline : entity.state === "disarmed" ? mdiShieldOffOutline : mdiShieldHomeOutline)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="body">
    <div class="row">
      {#each modes as m}
        <button type="button" class="secondary mini wide" onclick={() => run(m.action)}>{m.label}</button>
      {/each}
    </div>
    <button type="button" class="mini" onclick={() => run("disarm")}>{t.alarmDisarm}</button>
  </div>
{/snippet}

<style>
  .wide {
    padding: 0 var(--space-2);
  }
</style>
