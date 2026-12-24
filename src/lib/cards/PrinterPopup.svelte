<script lang="ts">
  // Details of the 3D printer. Cancelling the print asks first.
  import { stateLabel, t } from "../i18n";
  import CameraView from "./CameraView.svelte";
  import { cardName, type Act } from "./cards";
  import PanelPopup from "./PanelPopup.svelte";
  import { readPrint } from "./printer";
  import type { Card, Entity } from "../types";

  let { card, entity, entities, act, onclose }: { card: Card; entity: Entity; entities: Entity[]; act: Act; onclose: () => void } = $props();

  const p = $derived(readPrint(card, entity, entities));
  const title = $derived(cardName(card, entity));
  const status = $derived([stateLabel(p.trouble || entity.state), p.progress === undefined ? "" : `${p.progress.toFixed(0)} %`].filter(Boolean).join(" · "));
  const rows = $derived(
    ([[t.printerFile, p.file], [t.printerLeft, p.left], [t.printerLayer, p.layer], [t.printerNozzle, p.nozzle], [t.printerBed, p.bed]] as const).filter(([, value]) => value),
  );
  let asking = $state(false);
</script>

<PanelPopup {title} subtitle={status} {onclose}>
  {#if p.camera}
    {#key p.camera.entity.entity_id}
      <div class="view"><CameraView card={p.camera.live ? card : { ...card, rotate: 0 }} entity={p.camera.entity} fit="contain" seconds={p.camera.live ? 1 : 60} /></div>
    {/key}
  {/if}
  {#if p.progress !== undefined}<progress max="100" value={p.progress} aria-label={t.printerProgress}></progress>{/if}
  <dl>
    {#each rows as [label, value]}<dt>{label}</dt><dd>{value}</dd>{/each}
  </dl>
  {#if p.active}
    <div class="buttons">
      {#if asking}
        <span>{t.printerCancelAsk}</span>
        <button type="button" onclick={() => { asking = false; act("cancel"); }}>{t.printerCancel}</button>
        <button type="button" class="secondary" onclick={() => (asking = false)}>{t.printerKeep}</button>
      {:else}
        {#if entity.state === "printing" && card.parts?.pause}<button type="button" onclick={() => act("pause")}>{t.printerPause}</button>{/if}
        {#if entity.state === "paused" && card.parts?.resume}<button type="button" onclick={() => act("resume")}>{t.printerResume}</button>{/if}
        {#if card.parts?.cancel}<button type="button" class="secondary" onclick={() => (asking = true)}>{t.printerCancel}</button>{/if}
      {/if}
    </div>
  {/if}
</PanelPopup>

<style>
  .view {
    display: grid;
    place-items: center;
    flex: none;
    max-height: 45vh;
  }
  progress {
    width: 100%;
    flex: none;
    accent-color: var(--accent);
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 2px var(--space-3);
    font-size: var(--font-sm);
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
    overflow-wrap: anywhere;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .buttons span {
    flex: 1 1 100%;
  }
</style>
