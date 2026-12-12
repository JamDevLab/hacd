<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { Info, TrayClick, TrayIconStyle } from "./types";

  let { info }: { info: Info } = $props();

  /* svelte-ignore state_referenced_locally */
  let trayClick = $state<TrayClick>(info.tray_click);
  /* svelte-ignore state_referenced_locally */
  let trayIcon = $state<TrayIconStyle>(info.tray_icon);
  let formError = $state("");
  let dashEnabled = $state(false);
  let dashUrl = $state("");
  let dashHideOnBlur = $state(true);
  let dashWidth = $state(800);
  let dashHeight = $state(600);
  let dashError = $state("");
  let dashSaved = $state(false);
  type Style = { movable: boolean; resizable: boolean };
  let styles = $state<{ flyout: Style; dashboard: Style }>({ flyout: { movable: false, resizable: false }, dashboard: { movable: false, resizable: false } });

  const saveStyle = (popup: "flyout" | "dashboard") =>
    invoke("set_popup_style", { popup, movable: styles[popup].movable, resizable: styles[popup].resizable }).catch((e) => (formError = String(e)));

  const resetPopup = (popup: "flyout" | "dashboard") =>
    invoke("reset_popup_geometry", { popup })
      .then(loadDashboard)
      .catch((e) => (formError = String(e)));

  const loadDashboard = () =>
    invoke<{ enabled: boolean; url: string; hide_on_blur: boolean; width: number; height: number }>("get_dashboard_config").then((c) => {
      dashWidth = c.width;
      dashHeight = c.height;
    });

  onMount(() => {
    invoke<{ flyout: Style; dashboard: Style }>("get_popup_styles").then((s) => (styles = s));
    invoke<{ enabled: boolean; url: string; hide_on_blur: boolean; width: number; height: number }>("get_dashboard_config").then((c) => {
      dashWidth = c.width;
      dashHeight = c.height;
      dashEnabled = c.enabled;
      dashUrl = c.url;
      dashHideOnBlur = c.hide_on_blur;
    });
  });

  async function saveDashboard(event: Event) {
    event.preventDefault();
    dashError = "";
    dashSaved = false;
    try {
      await invoke("set_dashboard_config", { config: { enabled: dashEnabled, url: dashUrl, hide_on_blur: dashHideOnBlur, width: dashWidth, height: dashHeight } });
      dashSaved = true;
    } catch (e) {
      dashError = t.dashboardErrors[String(e)] ?? String(e);
    }
  }
</script>

<h1>{t.navTray}</h1>

<section class="card">
  <label>
    {t.trayClick}
    <select bind:value={trayClick} onchange={() => invoke("set_tray_click", { click: trayClick }).catch((e) => (formError = String(e)))}>
      <option value="panel">{t.trayClickPanel}</option>
      <option value="dashboard">{t.trayClickDashboard}</option>
    </select>
  </label>
  {#if trayClick === "dashboard" && !dashEnabled}<small>{t.trayClickNeedsDashboard}</small>{/if}
  <label>
    {t.trayIcon}
    <select bind:value={trayIcon} onchange={() => invoke("set_tray_icon", { style: trayIcon }).catch((e) => (formError = String(e)))}>
      <option value="color">{t.trayIconColor}</option>
      <option value="white">{t.trayIconWhite}</option>
    </select>
  </label>
  {#if formError}<p class="error-text" role="alert">{formError}</p>{/if}
</section>

<section class="card" aria-labelledby="popups">
  <h2 id="popups">{t.popupWindows}</h2>
  <p>{t.popupWindowsHint}</p>
  {#each [["flyout", t.quickPanel, t.popupMovableFlyoutHint], ["dashboard", t.dashboard, t.popupMovableDashboardHint]] as const as [popup, title, hint] (popup)}
    <fieldset>
      <legend>{title}</legend>
      <label class="check">
        <input type="checkbox" bind:checked={styles[popup].movable} onchange={() => saveStyle(popup)} />
        {t.popupMovable}
      </label>
      {#if styles[popup].movable}<small>{hint}</small>{/if}
      <label class="check">
        <input type="checkbox" bind:checked={styles[popup].resizable} onchange={() => saveStyle(popup)} />
        {t.popupResizable}
      </label>
      <div><button type="button" class="secondary" onclick={() => resetPopup(popup)}>{t.popupReset}</button></div>
    </fieldset>
  {/each}
</section>

<section class="card" aria-labelledby="dash">
  <h2 id="dash">{t.dashboard}</h2>
  <form onsubmit={saveDashboard}>
    <label class="check">
      <input type="checkbox" bind:checked={dashEnabled} />
      {t.dashboardEnable}
    </label>
    <label>
      {t.dashboardUrl}
      <input bind:value={dashUrl} placeholder={info.ha_url || "http://homeassistant.local:8123"} autocomplete="off" />
      <small>{t.dashboardUrlHint}</small>
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={dashHideOnBlur} />
      {t.dashboardHideOnBlur}
    </label>
    <label>
      {t.dashboardSize}
      <span class="size">
        <input type="number" min="320" max="4000" bind:value={dashWidth} aria-label={t.width} />×
        <input type="number" min="240" max="4000" bind:value={dashHeight} aria-label={t.height} />
      </span>
    </label>
    <small>{t.dashboardLoginHint}</small>
    <div><button type="submit">{t.save}</button></div>
    {#if dashError}<p class="error-text" role="alert">{dashError}</p>{/if}
    {#if dashSaved}<p role="status">{t.saved}</p>{/if}
  </form>
</section>

<style>
  .size {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
  .size input {
    width: 6em;
  }
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 0;
    padding: 0;
    margin: 0 0 var(--space-3);
  }
  legend {
    padding: 0;
    margin-bottom: var(--space-2);
    font-weight: 600;
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 480px;
  }
  p {
    margin: 0 0 var(--space-1);
  }
</style>
