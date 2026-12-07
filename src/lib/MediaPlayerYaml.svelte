<script lang="ts">
  import Icon from "./Icon.svelte";
  import { mdiCodeBraces } from "@mdi/js";
  import { t } from "./i18n";
  import { mediaPlayerYaml } from "./mediaPlayerYaml";

  let { deviceName }: { deviceName: string } = $props();
  let dialog: HTMLDialogElement;
  let copied = $state(false);
  const yaml = $derived(mediaPlayerYaml(deviceName));

  async function copy() {
    await navigator.clipboard.writeText(yaml);
    copied = true;
  }
</script>

<button
  type="button"
  class="secondary example"
  onclick={() => {
    copied = false;
    dialog.showModal();
  }}
>
  <Icon path={mdiCodeBraces} size={16} />{t.mediaPlayerYaml}
</button>

<dialog bind:this={dialog} aria-label={t.mediaPlayerTitle}>
  <h3>{t.mediaPlayerTitle}</h3>
  <p class="hint">{t.mediaPlayerHint}</p>
  <pre><code>{yaml}</code></pre>
  <div class="row">
    <button type="button" onclick={copy}>{copied ? t.copied : t.copy}</button>
    <button type="button" class="secondary" onclick={() => dialog.close()}>{t.dismiss}</button>
  </div>
</dialog>

<style>
  dialog {
    max-width: min(640px, 92vw);
    padding: var(--space-4);
    color: var(--fg);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  pre {
    max-height: 50vh;
    padding: var(--space-3);
    overflow: auto;
    background: var(--bg);
    border-radius: var(--radius-control);
    user-select: text;
  }
  .row {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
  }
  .example {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    height: 32px;
    margin-top: var(--space-1);
    padding: 0 var(--space-3);
    font-weight: 400;
  }
</style>
