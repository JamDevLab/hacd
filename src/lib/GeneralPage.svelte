<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let { info }: { info: Info } = $props();

  /* svelte-ignore state_referenced_locally */
  let autostart = $state(info.autostart);
  /* svelte-ignore state_referenced_locally */
  let checkUpdates = $state(info.check_updates_on_start);
  /* svelte-ignore state_referenced_locally */
  let notifyErrors = $state(info.notify_connection_errors);
  let error = $state("");

  // Saved immediately.
  function saveAutostart() {
    invoke("set_autostart", { enabled: autostart }).catch((e) => {
      error = String(e);
      autostart = !autostart; // revert: the OS setting did not change
    });
  }

  function saveCheckUpdates() {
    invoke("set_check_updates_on_start", { enabled: checkUpdates }).catch((e) => {
      error = String(e);
      checkUpdates = !checkUpdates;
    });
  }

  function saveNotifyErrors() {
    invoke("set_notify_connection_errors", { enabled: notifyErrors }).catch((e) => {
      error = String(e);
      notifyErrors = !notifyErrors;
    });
  }
</script>

<h1>{t.navGeneral}</h1>

<section class="card">
  <label class="check">
    <input type="checkbox" bind:checked={autostart} onchange={saveAutostart} />
    {t.startWithSystem}
  </label>
  <label class="check">
    <input type="checkbox" bind:checked={checkUpdates} onchange={saveCheckUpdates} />
    {t.checkUpdatesOnStart}
  </label>
  <label class="check">
    <input type="checkbox" bind:checked={notifyErrors} onchange={saveNotifyErrors} />
    {t.notifyConnectionErrors}
  </label>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
