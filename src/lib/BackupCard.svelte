<script lang="ts">
  // Settings backup: Rust writes the file; for a restore the browser file picker reads it and Rust checks it.
  import { invoke } from "@tauri-apps/api/core";
  import Help from "./Help.svelte";
  import { t } from "./i18n";

  let savedTo = $state("");
  let error = $state("");
  /** The checked backup, waiting for the confirmation. */
  let pending = $state<{ text: string; programs: string[] } | null>(null);
  let picker: HTMLInputElement;

  const fail = (e: unknown) => (error = String(e));

  function save() {
    error = "";
    invoke<string>("export_settings").then((path) => (savedTo = path), fail);
  }

  async function pick() {
    error = "";
    savedTo = "";
    const file = picker.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      pending = { text, programs: await invoke<string[]>("check_backup", { text }) };
    } catch (e) {
      fail(e);
    }
    picker.value = ""; // the same file can be picked again
  }

  // Rust saves and restarts the app, so there is nothing to do on success.
  const restore = () => invoke("restore_settings", { text: pending?.text }).catch(fail);
</script>

<section class="card" aria-labelledby="backup">
  <div class="with-help"><h2 id="backup">{t.backup}</h2><Help text={t.backupHint} about={t.backup} /></div>
  {#if pending}
    <p role="alert">{t.restoreConfirm}</p>
    {#if pending.programs.length > 0}
      <p>{t.restorePrograms}</p>
      <ul>
        {#each pending.programs as p}<li><code>{p}</code></li>{/each}
      </ul>
    {/if}
    <button type="button" onclick={restore}>{t.restoreYes}</button>
    <button type="button" class="secondary" onclick={() => (pending = null)}>{t.cancel}</button>
  {:else}
    <div class="row">
      <button type="button" class="secondary" onclick={save}>{t.backupSave}</button>
      <button type="button" class="secondary" onclick={() => picker.click()}>{t.backupRestore}</button>
    </div>
  {/if}
  <input bind:this={picker} type="file" accept=".json,application/json" hidden onchange={pick} />
  {#if savedTo}<p class="hint" role="status">{t.backupSaved(savedTo)}</p>{/if}
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  code {
    overflow-wrap: anywhere;
  }
</style>
