<script lang="ts">
  // A sheet that slides up from the bottom of the quick panel (same window, so the panel does not lose focus and close).
  // The top of the panel stays visible; Esc, the close button or a tap above the sheet close it.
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
    <span class="grab"></span>
    <header>
      <div class="titles">
        <strong>{title}</strong>
        {#if subtitle}<small>{subtitle}</small>{/if}
        {#if note}<small class="note">{note}</small>{/if}
      </div>
      <button type="button" class="secondary icon" aria-label={t.dismiss} onclick={onclose}><Icon path={mdiClose} /></button>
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
    align-items: flex-end;
    background: rgb(0 0 0 / 0.35);
    animation: fade-in 0.15s ease-out;
  }
  .sheet {
    box-sizing: border-box;
    width: 100%;
    max-height: 85%;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3) var(--space-3);
    background: var(--surface);
    border-top: 1px solid var(--border);
    border-radius: 16px 16px 0 0;
    box-shadow: 0 -10px 30px rgb(0 0 0 / 0.35);
    animation: slide-up 0.18s ease-out;
  }
  .grab {
    align-self: center;
    width: 36px;
    height: 4px;
    border-radius: 2px;
    background: var(--border);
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
  @keyframes slide-up {
    from {
      transform: translateY(24px);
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
