<script lang="ts">
  import Icon from "./Icon.svelte";
  import { mdiCodeBraces } from "@mdi/js";
  import { t } from "./i18n";

  // The HA action that sends a PC command, as YAML for Developer tools or an automation.
  // One tab per command group; `message` only picks the tab that opens first.
  let { service, message, id = "backup" }: { service: string; message: string; id?: string } = $props();
  type Example = { message: string; data?: Record<string, string | number> };
  const groups: { key: string; label: string; hint: string; examples: Example[] }[] = $derived([
    { key: "basic", label: t.exampleGroups.basic, hint: t.exampleHints.basic, examples: [{ message: "command_lock" }] },
    {
      key: "volume",
      label: t.exampleGroups.volume,
      hint: t.exampleHints.volume,
      examples: [{ message: "command_volume", data: { level: 30 } }, { message: "command_audio_output", data: { name: "Headphones" } }, { message: "command_audio_input", data: { name: "Headset" } }, { message: "command_app_volume", data: { name: "spotify", level: 30 } }, { message: "command_media_play_pause" }, { message: "command_brightness", data: { level: 60 } }] as Example[],
    },
    { key: "url", label: t.exampleGroups.url, hint: t.exampleHints.url, examples: [{ message: "command_open_url", data: { url: "https://www.home-assistant.io" } }] },
    { key: "custom", label: t.exampleGroups.custom, hint: t.exampleHints.custom, examples: [{ message: "command_run", data: { id } }] },
    { key: "sound", label: t.exampleGroups.sound, hint: t.exampleHints.sound, examples: [{ message: "command_play_sound", data: { url: "/local/chime.wav" } }, { message: "command_stop_sound" }, { message: "command_tts", data: { text: "The washing machine is done" } }] },
  ]);

  const groupOf = (m: string) =>
    /volume|mute|media|audio|brightness/.test(m) ? "volume" : m === "command_open_url" ? "url" : m === "command_run" ? "custom" : /sound/.test(m) ? "sound" : "basic";

  let dialog: HTMLDialogElement;
  let tab = $state("basic");
  let copied = $state("");

  const yaml = (e: Example) =>
    [
      `action: ${service}`,
      "data:",
      `  message: ${e.message}`,
      ...(e.data ? ["  data:", ...Object.entries(e.data).map(([k, v]) => `    ${k}: ${v}`)] : []),
    ].join("\n");

  async function copy(e: Example) {
    await navigator.clipboard.writeText(yaml(e));
    copied = e.message;
  }
</script>

<button
  type="button"
  class="secondary example"
  title={t.showExample}
  onclick={() => {
    tab = groupOf(message);
    copied = "";
    dialog.showModal();
  }}
>
  <Icon path={mdiCodeBraces} size={16} />{t.example}
</button>

<dialog bind:this={dialog} aria-label={t.example}>
  <h3>{t.example}</h3>
  <p class="hint">{t.exampleHint}</p>
  <div class="tabs" role="tablist">
    {#each groups as g}
      <button type="button" role="tab" class="secondary" aria-selected={tab === g.key} onclick={() => (tab = g.key)}>{g.label}</button>
    {/each}
  </div>
  {#each groups.filter((g) => g.key === tab) as g}
    <div role="tabpanel">
      {#each g.examples as e}
        <pre><code>{yaml(e)}</code></pre>
        <button type="button" class="secondary copy" onclick={() => copy(e)}>{copied === e.message ? t.copied : t.copy}</button>
      {/each}
      <p class="hint">{g.hint}</p>
    </div>
  {/each}
  <div class="row">
    <button type="button" class="secondary" onclick={() => dialog.close()}>{t.dismiss}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, 90vw);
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
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
  .tabs button {
    height: 30px;
    padding: 0 var(--space-3);
    font-weight: 400;
  }
  .tabs button[aria-selected="true"] {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }
  pre {
    margin: var(--space-3) 0 var(--space-1);
    padding: var(--space-3);
    overflow-x: auto;
    background: var(--bg);
    border-radius: var(--radius-control);
    user-select: text;
  }
  .copy {
    height: 28px;
    padding: 0 var(--space-3);
    font-weight: 400;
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
  }
</style>
