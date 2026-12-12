<script lang="ts">
  // A card centred over the quick panel with a margin all round (same window, so the panel does not lose focus and close).
  // The panel stays visible around it; Esc, the close button or a tap outside close it.
  import type { Snippet } from "svelte";
  import { mdiClose } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { title, subtitle = "", note = "", height = "auto", onclose, children }: {
    title: string;
    subtitle?: string;
    note?: string;
    height?: string;
    onclose: () => void;
    children: Snippet;
  } = $props();

  // Capture phase: Esc closes the popup first; the panel's own Esc handler must not also hide the window.
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    onclose();
  }
</script>

<svelte:window onkeydowncapture={key} />

<div class="backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="sheet" role="dialog" aria-label={title} style:height>
    <header>
      <div class="titles">
        <strong>{title}</strong>
        {#if subtitle}<small>{subtitle}</small>{/if}
        {#if note}<small class="note">{note}</small>{/if}
      </div>
      <button type="button" class="close" aria-label={t.dismiss} onclick={onclose}><Icon path={mdiClose} /></button>
    </header>
    <div class="content">{@render children()}</div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: center;
    padding: var(--space-4) var(--space-3);
    box-sizing: border-box;
    background: rgb(0 0 0 / 0.35);
    animation: fade-in 0.15s ease-out;
  }
  .sheet {
    box-sizing: border-box;
    width: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 16px;
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.35);
    animation: pop-in 0.18s ease-out;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .titles {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .titles small {
    color: var(--muted);
  }
  .close {
    flex: none;
    width: 32px;
    height: 32px;
    padding: 0;
    display: grid;
    place-items: center;
    background: transparent;
    color: var(--muted);
    border: none;
    border-radius: 50%;
  }
  .close:hover {
    background: var(--border);
    color: var(--fg);
  }
  .content {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    overflow-y: auto;
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  @keyframes pop-in {
    from {
      transform: scale(0.96);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .backdrop,
    .sheet {
      animation: none;
    }
  }
</style>
