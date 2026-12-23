<script lang="ts">
  import { t } from "./i18n";

  let { value = $bindable(""), onlyOn = $bindable(false), label, empty }: { value: string; onlyOn: boolean; label: string; empty: boolean } = $props();
</script>

<div>
  <input type="search" bind:value placeholder={label} aria-label={label} autocomplete="off" spellcheck="false" />
  <label class="check"><input type="checkbox" role="switch" bind:checked={onlyOn} />{t.filterOnlyOn}</label>
</div>
<p class="hint" role="status">{empty ? t.filterEmpty : ""}</p>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
    margin-bottom: var(--space-3);
  }
  input[type="search"] {
    flex: 1 1 16em;
  }
  /* The browser's own clear button ignores the theme. */
  input::-webkit-search-cancel-button {
    appearance: none;
    width: 20px;
    height: 20px;
    margin-left: var(--space-2);
    background: var(--muted);
    /* A mask, not clip-path: that would also cut the clickable area down to the lines. */
    mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='M19 6.41 17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z'/%3E%3C/svg%3E") center / contain no-repeat;
    cursor: pointer;
  }
  input::-webkit-search-cancel-button:hover {
    background: var(--fg);
  }
  p:empty {
    margin: 0;
  }
</style>
