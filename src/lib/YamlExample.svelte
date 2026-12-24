<script lang="ts">
  // Button that opens YAML to copy into Home Assistant.
  import { mdiCodeBraces } from "@mdi/js";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";

  let { label = t.example, title = t.example, hint, examples, note = "" }: {
    label?: string;
    title?: string;
    /** Where to paste it. */
    hint: string;
    examples: string[];
    note?: string;
  } = $props();

  let dialog: HTMLDialogElement;
  let copied = $state(-1);

  async function copy(i: number) {
    await navigator.clipboard.writeText(examples[i]);
    copied = i;
  }
</script>

<button
  type="button"
  class="secondary example"
  onclick={() => {
    copied = -1;
    dialog.showModal();
  }}
>
  <Icon path={mdiCodeBraces} size={16} />{label}
</button>

<dialog bind:this={dialog} aria-label={title}>
  <h3>{title}</h3>
  <p class="hint">{hint}</p>
  {#each examples as yaml, i}
    <pre><code>{yaml}</code></pre>
    <button type="button" class="secondary copy" onclick={() => copy(i)}>{copied === i ? t.copied : t.copy}</button>
  {/each}
  {#if note}<p class="hint note">{note}</p>{/if}
  <div class="row">
    <button type="button" class="secondary" onclick={() => dialog.close()}>{t.dismiss}</button>
  </div>
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: min(600px, 92vw);
    padding: var(--space-4);
    color: var(--fg);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  h3 {
    margin-top: 0;
  }
  pre {
    max-height: 50vh;
    margin: var(--space-3) 0 var(--space-1);
    padding: var(--space-3);
    overflow: auto;
    background: var(--bg);
    border-radius: var(--radius-control);
    user-select: text;
  }
  .copy {
    height: 28px;
    padding: 0 var(--space-3);
    font-weight: 400;
  }
  .note {
    margin-top: var(--space-3);
  }
  .row {
    display: flex;
    justify-content: flex-end;
    margin-top: var(--space-3);
  }
  .example {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 32px;
    padding: 0 var(--space-3);
    font-weight: 400;
    white-space: nowrap;
  }
</style>
