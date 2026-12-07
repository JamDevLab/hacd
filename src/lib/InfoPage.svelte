<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { UpdateStatus } from "./types";

  let version = $state("");
  let update = $state<UpdateStatus | null>(null);
  let busy = $state(false);
  let installError = $state("");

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

<section class="card" aria-label={t.info}>
  <p>{t.version}: {version}</p>
  <p>{t.copyright}</p>
  <p>{t.license}: AGPL-3.0-or-later</p>
  <p>
    {t.project}:
    <button type="button" class="link" onclick={() => invoke("open_project_page")}>github.com/JamDevLab/hacd</button>
  </p>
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

<style>
  p {
    margin: 0 0 var(--space-1);
  }
  .link {
    padding: 0;
    color: var(--accent);
    text-decoration: underline;
    background: none;
    border: 0;
  }
</style>
