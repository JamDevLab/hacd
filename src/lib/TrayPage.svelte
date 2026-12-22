<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { mdiArrowDown, mdiArrowUp } from "@mdi/js";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import type { Info, TrayClick, TrayIconStyle } from "./types";

  let { info }: { info: Info } = $props();

  /* svelte-ignore state_referenced_locally */
  let trayClick = $state<TrayClick>(info.tray_click);
  /* svelte-ignore state_referenced_locally */
  let trayIcon = $state<TrayIconStyle>(info.tray_icon);
  let error = $state("");

  // Mirrors `EntryView` (app/tray_menu.rs). Rust owns labels, order rules and the locked entry.
  type Entry = { id: string; on: boolean; label: string; locked: boolean };
  let menu = $state<Entry[]>([]);
  const failed = (e: unknown) => void (error = String(e));
  invoke<Entry[]>("get_tray_menu").then((m) => (menu = m), failed);

  /** Saves at once; the answer is the menu as it is now (empty list = default). */
  const saveMenu = (entries: Entry[]) =>
    invoke<Entry[]>("set_tray_menu", { entries: entries.map(({ id, on }) => ({ id, on })) }).then((m) => {
      menu = m;
      error = "";
    }, failed);

  function move(i: number, by: number) {
    const next = [...menu];
    next.splice(i + by, 0, ...next.splice(i, 1));
    saveMenu(next);
  }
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

<section class="card">
  <h2>{t.trayMenu}</h2>
  <p class="hint">{t.trayMenuHint}</p>
  <ul>
    {#each menu as e, i (e.id)}
      <li>
        <label class="check">
          <input type="checkbox" checked={e.on} disabled={e.locked} onchange={(ev) => saveMenu(menu.map((m) => (m.id === e.id ? { ...m, on: ev.currentTarget.checked } : m)))} />
          {e.label}
        </label>
        <button type="button" class="secondary mini" aria-label={t.moveUp(e.label)} title={t.moveUp(e.label)} disabled={i === 0} onclick={() => move(i, -1)}><Icon path={mdiArrowUp} /></button>
        <button type="button" class="secondary mini" aria-label={t.moveDown(e.label)} title={t.moveDown(e.label)} disabled={i === menu.length - 1} onclick={() => move(i, 1)}><Icon path={mdiArrowDown} /></button>
      </li>
    {/each}
  </ul>
  <button type="button" class="secondary" onclick={() => saveMenu([])}>{t.trayMenuReset}</button>
</section>

<style>
  ul {
    list-style: none;
    margin: 0 0 var(--space-3);
    padding: 0;
    max-width: 420px;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--border);
  }
  li label {
    flex: 1;
    margin: 0;
  }
  .mini {
    display: grid;
    place-items: center;
    padding: 0;
    width: 32px;
    height: 32px;
  }
</style>
