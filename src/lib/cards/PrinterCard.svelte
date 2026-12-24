<script lang="ts">
  // 3D printer: ring with the progress, time left and, on two rows, the webcam. A click opens the details.
  import { mdiPrinter3dNozzle } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel } from "../i18n";
  import CameraView from "./CameraView.svelte";
  import { cardName, iconOf } from "./cards";
  import { readPrint } from "./printer";
  import type { Card, Entity } from "../types";

  let { card, entity, entities, onpopup }: { card: Card; entity: Entity; entities: Entity[]; onpopup?: (cardId: string) => void } = $props();

  const p = $derived(readPrint(card, entity, entities));
  const big = $derived(card.w > 1 && card.h > 1);
  const label = $derived(stateLabel(p.trouble || entity.state));
  const ROUND = 2 * Math.PI * 16;
</script>

<button type="button" class="pcard printer" class:on={entity.state === "printing"} class:wide={card.w > 1 && card.h === 1} class:big class:trouble={p.trouble === "error" || p.trouble === "shutdown"} aria-label={`${cardName(card, entity)}: ${label}`} onclick={() => onpopup?.(card.id)}>
  {#if big && p.camera}
    {#key p.camera.entity.entity_id}
      <span class="picture"><CameraView card={p.camera.live ? card : { ...card, rotate: 0 }} entity={p.camera.entity} fit={p.camera.live ? "cover" : "contain"} seconds={p.camera.live ? undefined : 60} /></span>
    {/key}
  {/if}
  <span class="line">
    <span class="ring">
      <svg viewBox="0 0 40 40" aria-hidden="true">
        <circle cx="20" cy="20" r="16" />
        <!-- The dash is as long as the part that is done, the gap covers the rest of the circle. -->
        {#if p.progress !== undefined}<circle class="done" cx="20" cy="20" r="16" stroke-dasharray={`${(p.progress / 100) * ROUND} ${ROUND}`} />{/if}
      </svg>
      {#if p.progress !== undefined}<b>{p.progress.toFixed(0)}</b>{:else}<Icon path={iconOf(card, mdiPrinter3dNozzle)} size={18} />{/if}
    </span>
    <span class="text">
      {#if card.w > 1}<span class="name">{cardName(card, entity)}</span>{/if}
      <small>{card.w > 1 || !p.left || p.trouble ? label : ""}{card.w > 1 && p.left && !p.trouble ? " · " : ""}{p.trouble ? "" : p.left}</small>
    </span>
    {#if card.w > 2 && p.nozzle}<small class="heat">{p.nozzle}<br />{p.bed}</small>{/if}
  </span>
</button>

<style>
  .printer {
    padding: var(--space-2);
    align-items: stretch;
    cursor: pointer;
  }
  .line {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }
  .wide .line,
  .big .line {
    flex-direction: row;
    gap: var(--space-2);
  }
  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    max-width: 100%;
  }
  .wide .text,
  .big .text {
    flex: 1;
  }
  .text small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .heat {
    flex: none;
    text-align: right;
  }
  .trouble small {
    color: var(--err);
  }
  .ring {
    flex: none;
    position: relative;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    font-size: var(--font-sm);
  }
  .ring svg {
    position: absolute;
    inset: 0;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
    opacity: 0.2;
  }
  circle.done {
    opacity: 1;
  }
  /* The picture is out of the layout, or it would stretch the grid rows. */
  .picture {
    flex: 1;
    min-height: 0;
    position: relative;
    display: grid;
    place-items: center;
  }
  .picture :global(img) {
    position: absolute;
    inset: 0;
  }
</style>
