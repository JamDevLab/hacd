<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "./i18n";
  import type { Info, TrayClick, TrayIconStyle } from "./types";

  let { info }: { info: Info } = $props();

  /* svelte-ignore state_referenced_locally */
  let trayClick = $state<TrayClick>(info.tray_click);
  /* svelte-ignore state_referenced_locally */
  let trayIcon = $state<TrayIconStyle>(info.tray_icon);
  let error = $state("");
</script>

<h1>{t.navTray}</h1>

<section class="card">
  <label>
    {t.trayClick}
    <select bind:value={trayClick} onchange={() => invoke("set_tray_click", { click: trayClick }).catch((e) => (error = String(e)))}>
      <option value="panel">{t.trayClickPanel}</option>
      <option value="dashboard">{t.trayClickDashboard}</option>
    </select>
  </label>
  {#if trayClick === "dashboard" && !info.dashboard_enabled}<small>{t.trayClickNeedsDashboard}</small>{/if}
  <label>
    {t.trayIcon}
    <select bind:value={trayIcon} onchange={() => invoke("set_tray_icon", { style: trayIcon }).catch((e) => (error = String(e)))}>
      <option value="color">{t.trayIconColor}</option>
      <option value="white">{t.trayIconWhite}</option>
    </select>
  </label>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
