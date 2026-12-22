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
  p:empty {
    margin: 0;
  }
</style>
