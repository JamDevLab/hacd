<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "./events";
  import { mdiDeleteOutline, mdiPlus } from "@mdi/js";
  import { onMount } from "svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import YamlExample from "./YamlExample.svelte";
  import { hotkeyYaml } from "./commandYaml";
  import { guardUnsaved } from "./unsaved.svelte";
  import type { Entity } from "./types";

  // Mirrors `Hotkey` (app/settings.rs). Rust only lists supported domains.
  type Row = { keys: string; entity_id: string; /** Fires an event with this name instead. */ event?: string };

  let rows = $state<Row[]>([]);
  let entities = $state<Entity[]>([]);
  /** Keys that open a window: search, Assist, speaking to Assist. Empty = off. */
  let popupKeys = $state(["", "", ""]);
  const popups = [
    { label: t.overlayHotkey, clear: t.clearOverlayHotkey, help: "" },
    { label: t.assistHotkey, clear: t.clearAssistHotkey, help: t.assistHint },
    { label: t.voiceHotkey, clear: t.clearVoiceHotkey, help: t.voiceHint },
  ];
  /** Row index being recorded; negative for `popups` (-1 is the first). */
  let recording = $state<number | null>(null);
  /** The recorded key is still down. Its repeats would trigger the hotkey if it came back on now. */
  let held = $state(false);
  const suspended = $derived(recording !== null || held);
  let error = $state("");
  let saved = $state(false);

  const loadEntities = () => invoke<Entity[]>("get_entities").then((e) => (entities = e));

  /** Key position -> character on this keyboard (`Backslash` -> "#"). WebKitGTK does not know it. */
  let layout = $state.raw<Map<string, string>>(new Map());
  type LayoutApi = { keyboard?: { getLayoutMap(): Promise<Map<string, string>> } };
  (navigator as LayoutApi).keyboard?.getLayoutMap().then((m) => (layout = m), () => {});

  function keyName(code: string): string {
    const char = layout.get(code);
    // "ß" in capitals would be "SS".
    if (char) return char.toUpperCase().length === 1 ? char.toUpperCase() : char;
    return code.replace(/^(?:Key|Digit)(.)$/, "$1");
  }

  /** `Ctrl+Alt+KeyL` -> "Strg+Alt+L" for display. The stored string stays in the plugin's format. */
  function pretty(keys: string): string {
    return keys
      .split("+")
      .map((k) => t.modifierNames[k] ?? keyName(k))
      .join("+");
  }

  // The OS keeps a registered hotkey to itself, so the page could not record one that is already in use.
  $effect(() => {
    if (!suspended) return;
    invoke("suspend_hotkeys", { suspended: true });
    return () => void invoke("suspend_hotkeys", { suspended: false });
  });

  function stopRecording() {
    recording = null;
    held = false;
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
    // Windows reports Ctrl+Pause as the key "Cancel" (Break) without a usable code.
    const keys = [...mods.filter(Boolean), e.key === "Cancel" ? "Pause" : e.code].join("+");
    const target = recording;
    held = true;
    recording = null;
    invoke<boolean>("hotkey_supported", { keys }).then((ok) => {
      error = ok ? "" : t.keyNotSupported(pretty(keys));
      if (!ok) return;
      if (target < 0) popupKeys[-target - 1] = keys;
      else rows[target].keys = keys;
    });
  }

  const guard = guardUnsaved(() => [rows, popupKeys], save);

  async function save() {
    error = "";
    saved = false;
    try {
      await invoke("set_hotkeys", { hotkeys: rows, popupKeys });
      guard.mark();
      saved = true;
      return true;
    } catch (e) {
      error = String(e);
      return false;
    }
  }

  onMount(() => {
    Promise.all([invoke<Row[]>("get_hotkeys"), invoke<string[]>("get_overlay_hotkeys")]).then(([h, k]) => {
      rows = h;
      popupKeys = k;
      guard.mark();
    });
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<svelte:window onkeydowncapture={record} onkeyupcapture={() => (held = false)} onblur={stopRecording} />

<div class="with-help"><h1>{t.navHotkeys}</h1><Help text={t.hotkeysHint} about={t.navHotkeys} /></div>
<section class="card">
  {#if navigator.userAgent.includes("Linux")}<p class="hint">{t.hotkeysLinux}</p>{/if}
  {#each popups as popup, i}
    {@const slot = -i - 1}
    <div class="row">
      <button type="button" class="secondary keys" aria-label={popup.label} onclick={() => (recording = recording === slot ? null : slot)}>
        {recording === slot ? t.pressNow : popupKeys[i] ? pretty(popupKeys[i]) : t.off}
      </button>
      <span class="with-help">{popup.label}{#if popup.help}<Help text={popup.help} about={popup.label} />{/if}</span>
      <button type="button" class="secondary" aria-label={popup.clear} title={popup.clear} disabled={!popupKeys[i]} onclick={() => (popupKeys[i] = "")}>
        <Icon path={mdiDeleteOutline} />
      </button>
    </div>
  {/each}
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
      {#if row.event === undefined}
        <EntityPicker bind:value={row.entity_id} {entities} label={`${t.hotkeyEntity} ${i + 1}`} />
      {:else}
        <span class="event">
          <input type="text" maxlength="64" bind:value={row.event} aria-label={`${t.hotkeyEvent} ${i + 1}`} placeholder={t.hotkeyEventPlaceholder} autocomplete="off" />
          <YamlExample hint={t.hotkeyExampleHint} examples={[hotkeyYaml(row.event.trim() || t.hotkeyExampleName)]} note={t.hotkeyExampleNote} />
        </span>
      {/if}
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
    <button type="button" class="secondary add" onclick={() => (rows = [...rows, { keys: "", entity_id: "", event: "" }])}>
      <Icon path={mdiPlus} />{t.addHotkeyEvent}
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
  .event {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .event input {
    flex: 1;
    min-width: 0;
  }
  .keys {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .add {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
