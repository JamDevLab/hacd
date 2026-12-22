<script lang="ts">
  // A row "label, current value, Change" that opens its content below.
  import { mdiChevronDown } from "@mdi/js";
  import type { Snippet } from "svelte";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";

  let { label, current, children, open = $bindable(false) }: { label: string; current: Snippet; children: Snippet; open?: boolean } = $props();
</script>

<details bind:open>
  <summary>
    <span class="label">{label}</span>
    <span class="current">{@render current()}</span>
    <span class="change">{t.changeIcon}<Icon path={mdiChevronDown} size={18} /></span>
  </summary>
  {@render children()}
</details>

<style>
  details {
    width: 100%;
  }
  /* Looks like a button, so it is clear that it can be clicked. */
  summary {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background: var(--surface);
    cursor: pointer;
    list-style: none;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary:hover {
    border-color: var(--accent);
  }
  summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .label {
    color: var(--muted);
  }
  .current {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .change {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--accent);
    font-weight: 600;
  }
  details[open] .change :global(svg) {
    transform: rotate(180deg);
  }
</style>
