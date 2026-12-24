<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import BackupCard from "./BackupCard.svelte";
  import { t } from "./i18n";
  import type { UpdateStatus } from "./types";

  let version = $state("");
  let update = $state<UpdateStatus | null>(null);
  let busy = $state(false);
  let installError = $state("");
  let confirmReset = $state(false);
  let resetError = $state("");

  // Rust saves the defaults and restarts the app, so there is nothing to do on success.
  const resetAll = () => invoke("reset_settings").catch((e) => (resetError = String(e)));

  onMount(() => {
    getVersion().then((v) => (version = v));
    // The check on start may already have found something.
    invoke<string | null>("get_pending_update").then((v) => {
      if (v) update = { kind: "available", version: v };
    });
  });

  async function check() {
    busy = true;
    update = await invoke<UpdateStatus>("check_for_updates");
    busy = false;
  }

  async function install() {
    busy = true;
    installError = "";
    try {
      await invoke("install_update"); // restarts the app on success
    } catch (e) {
      installError = String(e);
      busy = false;
    }
  }
</script>

<h1>{t.info}</h1>

<div class="flow">
  <section class="card" aria-label={t.info}>
    <p>{t.version}: {version}</p>
    <p>{t.copyright}</p>
    <p>{t.license}: Apache-2.0</p>
    <p>
      {t.project}:
      <button type="button" class="link" onclick={() => invoke("open_project_page")}>github.com/JamDevLab/hacd</button>
    </p>
    <div class="row">
      <button type="button" class="secondary" onclick={() => invoke("open_log_folder")}>{t.openLog}</button>
      <button type="button" class="secondary" onclick={() => invoke("open_issue", { feature: false })}>{t.reportBug}</button>
      <button type="button" class="secondary" onclick={() => invoke("open_issue", { feature: true })}>{t.requestFeature}</button>
    </div>
    <small>{t.issueHint}</small>
  </section>

  <section class="card" aria-label={t.checkForUpdates}>
    <button type="button" onclick={check} disabled={busy}>{busy && !update ? t.checkingUpdates : t.checkForUpdates}</button>
    {#if update?.kind === "up_to_date"}<p role="status">{t.upToDate}</p>{/if}
    {#if update?.kind === "no_info"}<p role="status">{t.noUpdateInfo}</p>{/if}
    {#if update?.kind === "error"}<p class="error-text" role="alert">{t.updateFailed}: {update.message}</p>{/if}
    {#if update?.kind === "available"}
      <p role="status">{t.updateAvailable(update.version)}</p>
      <button type="button" onclick={install} disabled={busy}>{busy ? t.installingUpdate : t.installAndRestart}</button>
    {/if}
    {#if installError}<p class="error-text" role="alert">{installError}</p>{/if}
  </section>

  <BackupCard />

  <section class="card" aria-label={t.resetAll}>
    <p>{t.resetAllHint}</p>
    {#if confirmReset}
      <p role="alert">{t.resetAllConfirm}</p>
      <button type="button" onclick={resetAll}>{t.resetAllYes}</button>
      <button type="button" class="secondary" onclick={() => (confirmReset = false)}>{t.cancel}</button>
    {:else}
      <button type="button" class="secondary" onclick={() => (confirmReset = true)}>{t.resetAll}</button>
    {/if}
    {#if resetError}<p class="error-text" role="alert">{resetError}</p>{/if}
  </section>
</div>

<style>
  p {
    margin: 0 0 var(--space-1);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: var(--space-2) 0;
  }
  .link {
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
    background: none;
    border: 0;
  }
</style>
