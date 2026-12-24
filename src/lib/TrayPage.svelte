<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { mdiArrowDown, mdiArrowUp, mdiDeleteOutline, mdiPlus } from "@mdi/js";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import type { Entity, Info, TrayClick, TrayIconStyle } from "./types";
  import { guardUnsaved } from "./unsaved.svelte";

  let { info }: { info: Info } = $props();

  /* svelte-ignore state_referenced_locally */
  let trayClick = $state<TrayClick>(info.tray_click);
  /* svelte-ignore state_referenced_locally */
  let trayIcon = $state<TrayIconStyle>(info.tray_icon);
  let error = $state("");

  // Mirrors `EntryView` (app/tray_menu.rs). Rust owns labels, order rules and the locked entry.
  type Entry = { id: string; on: boolean; label: string; locked: boolean };
  let menu = $state<Entry[]>([]);
  // Mirrors `TrayValue` (tray_value.rs).
  type TrayValue = { entity_id: string; color: string };
  const COLORS = ["#03669c", "#b3261e", "#2e7d32"];
  let values = $state<TrayValue[]>([]);
  let entities = $state<Entity[]>([]);
  let valuesSaved = $state(false);
  let valuesError = $state("");
  const failed = (e: unknown) => void (error = String(e));
  invoke<Entry[]>("get_tray_menu").then((m) => (menu = m), failed);

  /** Saves at once; the answer is the menu as it is now (empty list = default). */
  const saveMenu = (entries: Entry[]) =>
    invoke<Entry[]>("set_tray_menu", { entries: entries.map(({ id, on }) => ({ id, on })) }).then((m) => {
      menu = m;
      error = "";
    }, failed);

  const guard = guardUnsaved(() => values, saveValues);
  invoke<TrayValue[]>("get_tray_values").then((v) => {
    values = v;
    guard.mark();
  }, failed);
  invoke<Entity[]>("get_tray_value_entities").then((e) => (entities = e), failed);

  async function saveValues() {
    valuesError = "";
    valuesSaved = false;
    try {
      await invoke("set_tray_values", { values });
      guard.mark();
      valuesSaved = true;
      return true;
    } catch (e) {
      valuesError = String(e);
      return false;
    }
  }

  function move(i: number, by: number) {
    const next = [...menu];
    next.splice(i + by, 0, ...next.splice(i, 1));
    saveMenu(next);
  }
</script>

<h1>{t.navTray}</h1>

<div class="columns">
  <div class="stack">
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
      <div class="with-help"><h2>{t.trayMenu}</h2><Help text={t.trayMenuHint} about={t.trayMenu} /></div>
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
  </div>

  <section class="card">
    <div class="with-help"><h2>{t.trayValues}</h2><Help text={t.trayValuesHint} about={t.trayValues} /></div>
    {#each values as value, i}
      <div class="value">
        <input type="color" bind:value={value.color} aria-label={`${t.trayValueColor} ${i + 1}`} title={t.trayValueColor} />
        <EntityPicker bind:value={value.entity_id} {entities} label={`${t.trayValues} ${i + 1}`} />
        <button type="button" class="secondary mini" aria-label={t.trayValueRemove(i + 1)} title={t.trayValueRemove(i + 1)} onclick={() => values.splice(i, 1)}><Icon path={mdiDeleteOutline} /></button>
      </div>
    {/each}
    <div class="actions">
      <button type="button" class="secondary add" disabled={values.length >= COLORS.length} onclick={() => values.push({ entity_id: "", color: COLORS[values.length] })}><Icon path={mdiPlus} />{t.trayValueAdd}</button>
      <button type="button" onclick={saveValues}>{t.save}</button>
    </div>
    {#if valuesError}<p class="error-text" role="alert">{valuesError}</p>{/if}
    {#if valuesSaved}<p class="hint" role="status">{t.saved}</p>{/if}
  </section>
</div>

<style>
  .value {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  input[type="color"] {
    width: 40px;
    height: 32px;
    padding: 2px;
  }
  .actions,
  .add {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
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
