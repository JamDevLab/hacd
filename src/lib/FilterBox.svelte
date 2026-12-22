<script lang="ts">
  import { t } from "./i18n";

  let { value = $bindable(""), label, empty }: { value: string; label: string; empty: boolean } = $props();
</script>

<input type="search" bind:value placeholder={label} aria-label={label} autocomplete="off" spellcheck="false" />
<p class="hint" role="status">{empty ? t.filterEmpty : ""}</p>

<style>
  input {
    width: 100%;
    margin-bottom: var(--space-3);
  }
  p:empty {
    margin: 0;
  }
</style>
