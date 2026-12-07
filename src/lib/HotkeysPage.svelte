<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { mdiDeleteOutline, mdiPlus } from "@mdi/js";
  import { onMount } from "svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import type { Entity } from "./types";

  // Mirrors `Hotkey` (app/settings.rs). Rust only lists supported domains.
  type Row = { keys: string; entity_id: string };

  let rows = $state<Row[]>([]);
  let entities = $state<Entity[]>([]);
  /** Row index being recorded; OVERLAY for the overlay hotkey. */
  const OVERLAY = -1;
  let overlayKeys = $state("");
  let recording = $state<number | null>(null);
  let error = $state("");
  let saved = $state(false);

  const loadEntities = () => invoke<Entity[]>("get_entities").then((e) => (entities = e));

  /** `Ctrl+Alt+KeyL` -> "Strg+Alt+L" for display. The stored string stays in the plugin's format. */
  function pretty(keys: string): string {
    return keys
      .split("+")
      .map((k) => t.modifierNames[k] ?? k.replace(/^(?:Key|Digit)(.)$/, "$1"))
      .join("+");
  }

  function record(e: KeyboardEvent) {
    if (recording === null) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.code === "Escape") {
      recording = null;
      return;
    }
    // Wait for the real key; a lone modifier is not a hotkey.
    if (/^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/.test(e.code)) return;
    const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"];
    const keys = [...mods.filter(Boolean), e.code].join("+");
    const target = recording;
    recording = null;
    invoke<boolean>("hotkey_supported", { keys }).then((ok) => {
      error = ok ? "" : t.keyNotSupported(pretty(keys));
      if (!ok) return;
      if (target === OVERLAY) overlayKeys = keys;
      else rows[target].keys = keys;
    });
  }

  async function save() {
    error = "";
    saved = false;
    try {
      await invoke("set_hotkeys", { hotkeys: rows, overlayHotkey: overlayKeys });
      saved = true;
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    invoke<Row[]>("get_hotkeys").then((h) => (rows = h));
    invoke<string>("get_overlay_hotkey").then((k) => (overlayKeys = k));
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<svelte:window onkeydowncapture={record} />

<h1>{t.navHotkeys}</h1>
<section class="card">
  <p class="hint">{t.hotkeysHint}</p>
  <div class="row overlay">
    <button type="button" class="secondary keys" aria-label={t.overlayHotkey} onclick={() => (recording = recording === OVERLAY ? null : OVERLAY)}>
      {recording === OVERLAY ? t.pressNow : overlayKeys ? pretty(overlayKeys) : t.off}
    </button>
    <span>{t.overlayHotkey}</span>
    <button type="button" class="secondary" aria-label={t.clearOverlayHotkey} disabled={!overlayKeys} onclick={() => (overlayKeys = "")}>
      <Icon path={mdiDeleteOutline} />
    </button>
  </div>
  {#if entities.length === 0}
    <p class="hint" role="status">{t.hotkeysNoEntities}</p>
  {/if}
  {#each rows as row, i}
    <div class="row">
      <button
        type="button"
        class="secondary keys"
        aria-label={`${t.hotkeyKeys} ${i + 1}`}
        onclick={() => (recording = recording === i ? null : i)}
      >
        {recording === i ? t.pressNow : row.keys ? pretty(row.keys) : t.pressKeys}
      </button>
      <EntityPicker bind:value={row.entity_id} {entities} label={`${t.hotkeyEntity} ${i + 1}`} />
      <button
        type="button"
        class="secondary"
        aria-label={t.removeHotkey(i + 1)}
        onclick={() => (rows = rows.filter((_, j) => j !== i))}
      >
        <Icon path={mdiDeleteOutline} />
      </button>
    </div>
  {/each}
  {#if recording !== null}<p class="hint" role="status">{t.recordingHint}</p>{/if}
  <div class="actions">
    <button type="button" class="secondary add" onclick={() => (rows = [...rows, { keys: "", entity_id: "" }])}>
      <Icon path={mdiPlus} />{t.addHotkey}
    </button>
    <button type="button" onclick={save}>{t.saveHotkeys}</button>
  </div>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
  {#if saved}<p class="hint" role="status">{t.saved}</p>{/if}
</section>

<style>
  .row {
    display: grid;
    grid-template-columns: 160px 1fr auto;
    gap: var(--space-2);
    align-items: center;
    margin-bottom: var(--space-2);
  }
  .keys {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .overlay {
    margin-bottom: var(--space-4);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .add {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
