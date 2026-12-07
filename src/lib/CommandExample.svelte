<script lang="ts">
  import Icon from "./Icon.svelte";
  import { mdiCodeBraces } from "@mdi/js";
  import { t } from "./i18n";

  // The HA action that sends one PC command, as YAML for Developer tools or an automation.
  let { service, message, data = {} }: { service: string; message: string; data?: Record<string, string | number> } =
    $props();
  let dialog: HTMLDialogElement;
  let copied = $state(false);

  const yaml = $derived(
    [
      `action: ${service}`,
      "data:",
      `  message: ${message}`,
      ...(Object.keys(data).length ? ["  data:", ...Object.entries(data).map(([k, v]) => `    ${k}: ${v}`)] : []),
    ].join("\n"),
  );

  async function copy() {
    await navigator.clipboard.writeText(yaml);
    copied = true;
  }
</script>

<button
  type="button"
  class="secondary example"
  title={t.showExample}
  onclick={() => {
    copied = false;
    dialog.showModal();
  }}
>
  <Icon path={mdiCodeBraces} size={16} />{t.example}
</button>

<dialog bind:this={dialog} aria-label={t.exampleTitle(message)}>
  <h3>{t.exampleTitle(message)}</h3>
  <p class="hint">{t.exampleHint}</p>
  <pre><code>{yaml}</code></pre>
  <div class="row">
    <button type="button" onclick={copy}>{copied ? t.copied : t.copy}</button>
    <button type="button" class="secondary" onclick={() => dialog.close()}>{t.dismiss}</button>
  </div>
</dialog>

<style>
  dialog {
    max-width: min(520px, 90vw);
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
    padding: var(--space-3);
    overflow-x: auto;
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
    padding: 0 var(--space-3);
    font-weight: 400;
  }
</style>
