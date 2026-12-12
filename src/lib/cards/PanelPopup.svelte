<script lang="ts">
  // A sheet over the quick panel (same window, so the panel does not lose focus and close). Esc, the close button or a click outside close it.
  import type { Snippet } from "svelte";
  import { mdiClose } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { title, subtitle = "", onclose, children }: { title: string; subtitle?: string; onclose: () => void; children: Snippet } = $props();

  // Capture phase: Esc closes the popup first; the panel's own Esc handler must not also hide the window.
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    onclose();
  }
</script>

<svelte:window onkeydowncapture={key} />

<div class="backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="sheet" role="dialog" aria-label={title}>
    <header>
      <div class="titles">
        <strong>{title}</strong>
        {#if subtitle}<small>{subtitle}</small>{/if}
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
    display: grid;
    padding: var(--space-3);
    background: rgb(0 0 0 / 0.5);
    animation: fade-in 0.12s ease-out;
  }
  .sheet {
    display: flex;
    flex-direction: column;
    min-height: 0;
    gap: var(--space-2);
    padding: var(--space-3);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius, 10px);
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
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
