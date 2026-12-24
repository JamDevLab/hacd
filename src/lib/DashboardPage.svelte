<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import PopupStyleCard from "./PopupStyleCard.svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import { guardUnsaved } from "./unsaved.svelte";
  import type { Info } from "./types";

  let { info }: { info: Info } = $props();

  type Config = { enabled: boolean; url: string; hide_on_blur: boolean; width: number; height: number };
  let cfg = $state<Config>({ enabled: false, url: "", hide_on_blur: true, width: 800, height: 600 });
  const originOf = (u: string) => {
    try {
      return new URL(u.trim()).origin;
    } catch {
      return "";
    }
  };
  // Absolute address on another origin than the HA URL (a leading / or ? stays on the HA URL).
  const otherHost = $derived(!!cfg.url.trim() && !/^[/?]/.test(cfg.url.trim()) && originOf(cfg.url) !== originOf(info.ha_url));
  /* svelte-ignore state_referenced_locally */
  let keepLoaded = $state(info.dashboard_keep_loaded);
  let error = $state("");
  let saved = $state(false);

  const load = () => invoke<Config>("get_dashboard_config").then((c) => {
      cfg = c;
      guard.mark();
    });
  const guard = guardUnsaved(() => cfg, save);

  async function save(event?: Event) {
    event?.preventDefault();
    error = "";
    saved = false;
    try {
      await invoke("set_dashboard_config", { config: cfg });
      guard.mark();
      saved = true;
      return true;
    } catch (e) {
      error = t.dashboardErrors[String(e)] ?? String(e);
      return false;
    }
  }

  onMount(() => {
    load();
  });
</script>

<h1>{t.dashboard}</h1>

<div class="columns">
  <section class="card">
    <form onsubmit={save}>
      <label class="check">
        <input type="checkbox" bind:checked={cfg.enabled} />
        {t.dashboardEnable}
      </label>
      <div class="field">
        <div class="with-help">
          <label for="dashboard-url">{t.dashboardUrl}</label>
          <Help text={t.dashboardUrlHint} about={t.dashboardUrl} />
        </div>
        <input id="dashboard-url" bind:value={cfg.url} placeholder={info.ha_url || "http://homeassistant.local:8123"} autocomplete="off" />
        {#if otherHost}<small class="warn" role="status">{t.dashboardOtherHost}</small>{/if}
      </div>
      <label class="check">
        <input type="checkbox" bind:checked={cfg.hide_on_blur} />
        {t.dashboardHideOnBlur}
      </label>
      <label>
        {t.dashboardSize}
        <span class="size">
          <input type="number" min="320" max="4000" bind:value={cfg.width} aria-label={t.width} />×
          <input type="number" min="240" max="4000" bind:value={cfg.height} aria-label={t.height} />
        </span>
      </label>
      <small>{t.dashboardLoginHint}</small>
      <div><button type="submit">{t.save}</button></div>
      {#if error}<p class="error-text" role="alert">{error}</p>{/if}
      {#if saved}<p role="status">{t.saved}</p>{/if}
    </form>
  </section>

  <PopupStyleCard popup="dashboard" onreset={load}>
    <div class="with-help">
      <label class="check">
        <input type="checkbox" bind:checked={keepLoaded} onchange={() => invoke("set_dashboard_keep_loaded", { keep: keepLoaded }).catch((e) => (error = String(e)))} />
        {t.dashboardKeepLoaded}
      </label>
      <Help text={t.dashboardKeepLoadedHint} about={t.dashboardKeepLoaded} />
    </div>
  </PopupStyleCard>
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .size {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .size input {
    width: 6em;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 480px;
  }
  .warn {
    color: var(--warn);
  }
</style>
