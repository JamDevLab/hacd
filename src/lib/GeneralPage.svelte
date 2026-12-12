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
  /* svelte-ignore state_referenced_locally */
  let language = $state(info.language);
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

  // The settings window reloads in the new language (see `syncLanguage` in the main page); the tray menu follows after a restart.
  function saveLanguage() {
    invoke("set_language", { language })
      .then(() => {
        if (language === "auto") localStorage.removeItem("hacd-lang");
        else localStorage.setItem("hacd-lang", language);
        location.reload();
      })
      .catch((e) => (error = String(e)));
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
  <label>
    {t.language}
    <select bind:value={language} onchange={saveLanguage}>
      <option value="auto">{t.languageAuto}</option>
      <option value="de">Deutsch</option>
      <option value="en">English</option>
    </select>
  </label>
  <small>{t.languageHint}</small>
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
