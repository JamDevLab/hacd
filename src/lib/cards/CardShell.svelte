<script lang="ts">
  // Card frame: the whole tile is the main button; an optional corner button opens a layer over the card.
  import type { Snippet } from "svelte";
  import { mdiClose, mdiDotsHorizontal } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { on = false, tone = "", name, onmain, oncorner, tile, layer, open = $bindable(false) }: {
    open?: boolean;
    on?: boolean;
    tone?: string;
    name: string;
    onmain?: () => void; // omitted: the tile itself opens the layer
    tile: Snippet;
    layer?: Snippet;
    oncorner?: () => void; // the corner button runs this (e.g. opens a popup) instead of toggling the layer
  } = $props();

  let root = $state<HTMLElement>();
  let menu = $state<HTMLButtonElement>();

  // Capture phase: Esc closes the layer first; the popup's own Esc handler must not also hide the window.
  function key(e: KeyboardEvent) {
    if (!open || e.key !== "Escape") return;
    e.stopPropagation();
    open = false;
    menu?.focus();
  }
</script>

<svelte:window onpointerdown={(e) => open && !root?.contains(e.target as Node) && (open = false)} onkeydowncapture={key} />

<div class="pcard shell {tone}" class:on bind:this={root}>
  <button type="button" class="main" onclick={onmain ?? (() => (open = !open))}>{@render tile()}</button>
  {#if layer || oncorner}
    {#if open && layer}<div class="layer">{@render layer()}</div>{/if}
    <button type="button" class="corner" bind:this={menu} aria-expanded={oncorner ? undefined : open} aria-label={t.cardMenu(name)} onclick={() => (oncorner ? oncorner() : (open = !open))}>
      <Icon path={open && !oncorner ? mdiClose : mdiDotsHorizontal} size={16} />
    </button>
  {/if}
</div>
