<script lang="ts">
  // Big controls of a cover: open, stop, close, quick positions and a slider.
  import { mdiArrowDown, mdiArrowUp, mdiStop } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import { COVER_PRESETS } from "./cover";
  import PanelPopup from "./PanelPopup.svelte";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onclose }: { card: Card; entity: Entity; act: Act; onclose: () => void } = $props();

  const name = $derived(cardName(card, entity));
  const position = $derived(typeof entity.attrs.current_position === "number" ? entity.attrs.current_position : null);
  const subtitle = $derived(`${stateLabel(entity.state)}${position === null ? "" : ` · ${position}%`}`);
</script>

<PanelPopup title={name} {subtitle} {onclose}>
  <div class="actions">
    <button type="button" class="secondary" aria-label={t.coverOpen(name)} onclick={() => act("open")}><Icon path={mdiArrowUp} /></button>
    <button type="button" class="secondary" aria-label={t.coverStop(name)} onclick={() => act("stop")}><Icon path={mdiStop} /></button>
    <button type="button" class="secondary" aria-label={t.coverClose(name)} onclick={() => act("close")}><Icon path={mdiArrowDown} /></button>
  </div>
  {#if position !== null}
    <div class="presets" role="group" aria-label={t.positionOf(name)}>
      {#each COVER_PRESETS as p}
        <button type="button" class="secondary" aria-pressed={position === p} onclick={() => act("position", p)}>{p}%</button>
      {/each}
    </div>
    <input type="range" min="0" max="100" value={position} aria-label={t.positionOf(name)} onchange={(e) => act("position", Number(e.currentTarget.value))} />
  {/if}
</PanelPopup>

<style>
  .actions,
  .presets {
    display: flex;
    gap: var(--space-2);
  }
  .actions button,
  .presets button {
    flex: 1;
    height: 44px;
    display: grid;
    place-items: center;
  }
  button[aria-pressed="true"] {
    background: var(--accent);
    color: var(--on-accent);
  }
  input[type="range"] {
    width: 100%;
    accent-color: var(--accent);
  }
</style>
