<script lang="ts">
  // Card frame: the whole tile is the main button; an optional corner button opens a layer over the card.
  import type { Snippet } from "svelte";
  import { mdiClose, mdiDotsHorizontal } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { on = false, tone = "", name, onmain, tile, layer }: {
    on?: boolean;
    tone?: string;
    name: string;
    onmain?: () => void; // omitted: the tile itself opens the layer
    tile: Snippet;
    layer?: Snippet;
  } = $props();

  let open = $state(false);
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
  {#if layer}
    {#if open}
      <!-- A layer without a corner button is closed by tapping it (buttons inside keep their own action). -->
      <div class="layer" role="presentation" onclick={(e) => !onmain && !(e.target as HTMLElement).closest("button") && (open = false)}>{@render layer()}</div>
    {/if}
    {#if onmain}<button type="button" class="corner" bind:this={menu} aria-expanded={open} aria-label={t.cardMenu(name)} onclick={() => (open = !open)}>
      <Icon path={open ? mdiClose : mdiDotsHorizontal} size={16} />
    </button>{/if}
  {/if}
</div>
