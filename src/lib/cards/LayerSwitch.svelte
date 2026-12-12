<script lang="ts">
  // Tiny two-way switch (icons only, so it fits a 1x1 card); sits left of the corner button.
  import Icon from "../Icon.svelte";

  let { items, value = $bindable() }: { items: { id: string; icon: string; label: string }[]; value: string } = $props();
</script>

<div class="seg" role="group">
  {#each items as it}
    <button type="button" aria-pressed={value === it.id} aria-label={it.label} title={it.label} onclick={() => (value = it.id)}><Icon path={it.icon} size={14} /></button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    border: 1px solid var(--border);
    border-radius: 999px;
    overflow: hidden;
  }
  button {
    width: 28px;
    height: 20px;
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 0;
    background: transparent;
    color: var(--fg);
  }
  button[aria-pressed="true"] {
    background: var(--accent);
    color: var(--on-accent);
  }
  button:focus-visible {
    outline-offset: -2px;
  }
</style>
