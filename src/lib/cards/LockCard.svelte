<script lang="ts">
  // Tile locks at once; unlocking asks first (the tile opens a small confirmation layer).
  import { mdiLock, mdiLockOpenVariantOutline } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import CardShell from "./CardShell.svelte";
  import { cardName, iconOf, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act }: { card: Card; entity: Entity; act: Act } = $props();

  const name = $derived(cardName(card, entity));
  const locked = $derived(entity.state === "locked");
  let open = $state(false);
</script>

<CardShell bind:open on={!locked && entity.state !== "unavailable"} tone={entity.state === "jammed" ? "heat" : ""} {name} onmain={locked ? undefined : () => act("lock")} layer={locked ? layer : undefined}>
  {#snippet tile()}
    <Icon path={iconOf(card, locked ? mdiLock : mdiLockOpenVariantOutline)} size={22} />
    <span class="name">{name}</span>
    <small>{stateLabel(entity.state)}</small>
  {/snippet}
</CardShell>

{#snippet layer()}
  <div class="body">
    <span class="ask">{t.lockUnlockAsk(name)}</span>
    <div class="row">
      <button type="button" class="mini" onclick={() => { open = false; act("unlock"); }}>{t.lockUnlock}</button>
      <button type="button" class="secondary mini" onclick={() => (open = false)}>{t.lockCancel}</button>
    </div>
  </div>
{/snippet}

<style>
  .ask {
    text-align: center;
    font-size: var(--font-sm);
  }
</style>
