<script lang="ts">
  // Settings-window editor for the quick panel: columns and a list of cards. Rust validates on save.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiArrowDown, mdiArrowUp, mdiContentCopy, mdiDeleteOutline } from "@mdi/js";
  import { onMount } from "svelte";
  import PanelGrid from "./cards/PanelGrid.svelte";
  import { cardColors, cardName, kindsFor, missing, sizeOptions } from "./cards/cards";
  import IconPicker from "./cards/IconPicker.svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import { domainIcon } from "./domainIcons";
  import { t } from "./i18n";
  import type { Card, CardType, Entity, PanelLayout } from "./types";

  let { entities, first = "", onsaved, oncancel }: { entities: Entity[]; /** Card to select at the start. */ first?: string; onsaved: () => void; oncancel: () => void } = $props();

  const MAX_CARDS = 24;
  let draft = $state<PanelLayout>({ columns: 3, cards: [] });
  let dataText = $state<Record<string, string>>({});
  let adding = $state("");
  let error = $state("");

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
  const entityOf = (c: Card) => byId.get(c.entity) ?? missing(c.entity);

  function remember(card: Card) {
    if (card.type === "custom") dataText[card.id] = JSON.stringify(card.data ?? {});
  }

  async function fresh(entityId: string, kind: CardType | undefined, taken: string[]) {
    try {
      return await invoke<Card>("new_panel_card", { entityId, kind, taken });
    } catch (e) {
      error = String(e);
      return null;
    }
  }

  async function add(id: string, kind?: CardType) {
    adding = "";
    if (draft.cards.length >= MAX_CARDS) return void (error = t.panelFull(MAX_CARDS));
    const card = await fresh(id, kind, draft.cards.map((c) => c.id));
    if (!card) return;
    error = "";
    snap();
    draft.cards.push(card);
    selected = card.id;
    remember(card);
  }

  async function duplicate(i: number) {
    if (draft.cards.length >= MAX_CARDS) return void (error = t.panelFull(MAX_CARDS));
    const old = $state.snapshot(draft.cards[i]) as Card;
    const card = await fresh(old.entity, old.type, draft.cards.map((c) => c.id));
    if (!card) return;
    error = "";
    snap();
    draft.cards.splice(i + 1, 0, { ...old, id: card.id });
    if (old.type === "custom") dataText[card.id] = dataText[old.id];
    selected = card.id;
  }

  async function setType(i: number, type: CardType) {
    const old = draft.cards[i];
    const card = await fresh(old.entity, type, []);
    if (!card) return;
    snap();
    draft.cards[i] = { ...card, id: old.id, label: old.label };
    remember(draft.cards[i]);
  }

  function setSize(card: Card, size: string) {
    snap();
    [card.w, card.h] = size.split("x").map(Number);
  }

  function move(i: number, by: number) {
    const j = i + by;
    if (j < 0 || j >= draft.cards.length) return;
    reorder(i, j);
  }

  // Undo: a snapshot of the draft before each structural change (not before every keystroke in a name).
  let history = $state<PanelLayout[]>([]);
  const snap = () => history.push($state.snapshot(draft) as PanelLayout);
  function undo() {
    const prev = history.pop();
    if (prev) draft = prev;
  }
  function key(ev: KeyboardEvent) {
    const typing = ev.target instanceof HTMLElement && ["INPUT", "TEXTAREA", "SELECT"].includes(ev.target.tagName);
    if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "z" && !typing) {
      ev.preventDefault();
      undo();
    }
    // Only while a card (or nothing) has the focus, so other controls keep their own keys.
    const onCard = ev.target === document.body || stage?.contains(ev.target as Node);
    const i = draft.cards.findIndex((c) => c.id === selected);
    const run = {
      Delete: () => remove(i),
      ArrowLeft: () => move(i, -1),
      ArrowRight: () => move(i, 1),
      ArrowUp: () => move(i, -draft.columns),
      ArrowDown: () => move(i, draft.columns),
    }[ev.key];
    if (run && onCard && i >= 0) {
      ev.preventDefault();
      run();
    }
  }

  // Unsaved changes: compare with the text form of what was loaded.
  const snapshot = () => JSON.stringify([draft, draft.cards.map((c) => c.type === "custom" && dataText[c.id])]);
  let loaded = $state("");
  const dirty = $derived(loaded !== "" && snapshot() !== loaded);
  let confirming = $state(false);
  function cancel() {
    if (dirty && !confirming) confirming = true;
    else oncancel();
  }

  // "20, 50 100" -> [20, 50, 100]; Rust checks count and range on save.
  const parsePresets = (text: string) =>
    text.split(/[\s,;]+/).filter(Boolean).map(Number).filter((n) => Number.isFinite(n)).map(Math.round);

  let selected = $state("");
  let stage = $state<HTMLElement>();
  const sel = $derived(draft.cards.find((c) => c.id === selected));

  function reorder(from: number, to: number) {
    snap();
    const [card] = draft.cards.splice(from, 1);
    draft.cards.splice(to, 0, card);
  }

  function remove(i: number) {
    snap();
    draft.cards.splice(i, 1);
    selected = draft.cards[Math.min(i, draft.cards.length - 1)]?.id ?? "";
  }

  // The webview does not scroll while dragging, so nudge the page when the pointer nears its top or bottom edge.
  function autoscroll(ev: DragEvent) {
    const area = document.querySelector("main");
    if (!area) return;
    const { top, bottom } = area.getBoundingClientRect();
    const EDGE = 60;
    if (ev.clientY < top + EDGE) area.scrollBy(0, -20);
    else if (ev.clientY > bottom - EDGE) area.scrollBy(0, 20);
  }

  async function save() {
    try {
      for (const c of draft.cards.filter((c) => c.type === "custom")) {
        const data = JSON.parse(dataText[c.id] || "{}");
        if (typeof data !== "object" || data === null || Array.isArray(data)) throw new Error(t.invalidData);
        c.data = data;
      }
    } catch {
      error = t.invalidData;
      return;
    }
    try {
      await invoke("set_panel_layout", { layout: draft });
      error = "";
      onsaved();
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    invoke<PanelLayout>("get_panel_layout").then((l) => {
      draft = l;
      l.cards.forEach(remember);
      loaded = snapshot();
      selected = first;
    });
  });
</script>

<svelte:window ondragover={autoscroll} onkeydown={key} />

<label class="cols">
  {t.panelColumns}
  <select value={draft.columns} onchange={(ev) => { snap(); draft.columns = Number(ev.currentTarget.value); }}>
    {#each [2, 3, 4, 5, 6] as n}<option value={n}>{n}</option>{/each}
  </select>
</label>
<p class="hint">{t.editHint}</p>
<div class="stage" bind:this={stage}>
  <PanelGrid layout={draft} {entities} onaction={() => {}} editor={{ selected, onselect: (id) => (selected = id), onmove: reorder }} />
</div>
{#if sel}
  {@const c = sel}
  {@const e = entityOf(c)}
  {@const i = draft.cards.indexOf(c)}
  {@const name = cardName(c, e)}
  <section class="detail" aria-label={name}>
    <div class="line">
      <Icon path={domainIcon(e.domain)} />
      <small class="id">{c.entity}</small>
      <button type="button" class="secondary mini" aria-label={t.moveUp(name)} title={t.moveUp(name)} disabled={i === 0} onclick={() => move(i, -1)}><Icon path={mdiArrowUp} /></button>
      <button type="button" class="secondary mini" aria-label={t.moveDown(name)} title={t.moveDown(name)} disabled={i === draft.cards.length - 1} onclick={() => move(i, 1)}><Icon path={mdiArrowDown} /></button>
      <button type="button" class="secondary mini" aria-label={t.duplicateCard(name)} title={t.duplicateCard(name)} onclick={() => duplicate(i)}><Icon path={mdiContentCopy} /></button>
      <button type="button" class="secondary mini" aria-label={t.removeCard(name)} title={t.removeCard(name)} onclick={() => remove(i)}><Icon path={mdiDeleteOutline} /></button>
    </div>
    {#if c.type !== "spacer"}
    <input bind:value={c.label} placeholder={c.type === "assist" ? "Assist" : e.name} aria-label={t.cardName} title={t.cardName} maxlength="40" />
    {/if}
    <div class="line">
      {#if c.entity}
      <select aria-label={t.cardType} title={t.cardType} value={c.type} onchange={(ev) => setType(i, ev.currentTarget.value as CardType)}>
        {#each kindsFor(e.domain) as k}<option value={k}>{t.cardTypes[k]}</option>{/each}
      </select>
      {/if}
      <select aria-label={t.cardSize} title={t.cardSize} value={`${c.w}x${c.h}`} onchange={(ev) => setSize(c, ev.currentTarget.value)}>
        {#each new Set([`${c.w}x${c.h}`, ...sizeOptions(c.type, draft.columns)]) as s}<option value={s}>{s}</option>{/each}
      </select>
    </div>
    {#if c.type !== "spacer"}
    <IconPicker value={c.icon ?? ""} entityIcon={e.icon} onpick={(k) => (c.icon = k)} />
    <div class="line">
      <select aria-label={t.cardColor} title={t.cardColor} value={c.color ?? ""} onchange={(ev) => (c.color = ev.currentTarget.value)}>
        <option value="">{t.cardColors[""]}</option>
        {#each Object.keys(cardColors) as k}<option value={k}>{t.cardColors[k]}</option>{/each}
      </select>
    </div>
    {#if c.type === "custom"}
      <div class="form">
        <input bind:value={c.service} placeholder="domain.service" aria-label={t.customService} title={t.customService} />
        <input bind:value={dataText[c.id]} placeholder={`{"brightness_pct": 50}`} aria-label={t.customData} title={t.customData} />
      </div>
    {:else if c.type === "climate"}
      <label class="check"><input type="checkbox" bind:checked={c.detail} />{t.climateDetail}</label>
    {:else if c.type === "cover"}
      <label class="check"><input type="checkbox" bind:checked={c.detail} />{t.coverDetail}</label>
      <label class="check">{t.coverPresets}<input value={(c.presets ?? [20, 50, 100]).join(", ")} placeholder="20, 50, 100" onchange={(ev) => (c.presets = parsePresets(ev.currentTarget.value))} /></label>
    {:else if c.type === "sensor"}
      <label class="check">{t.sensorHours}<input type="number" min="1" max="168" bind:value={c.hours} /></label>
    {:else if c.type === "camera"}
      <label class="check">{t.cameraInterval}<input type="number" min="5" max="300" bind:value={c.interval} /></label>
    {/if}
    {/if}
  </section>
{/if}
<EntityPicker bind:value={adding} {entities} label={t.addCardLabel} onpick={add} />
<div class="line">
  <button type="button" class="secondary" onclick={() => add("", "assist")}>{t.addAssist}</button>
  <button type="button" class="secondary" onclick={() => add("", "spacer")}>{t.addSpacer}</button>
</div>
{#if entities.length === 0}<p class="hint" role="status">{t.hotkeysNoEntities}</p>{/if}
<div class="actions">
  <button type="button" onclick={save}>{t.save}</button>
  <button type="button" class="secondary" disabled={history.length === 0} onclick={undo}>{t.undo}</button>
  <button type="button" class="secondary" onclick={cancel}>{confirming && dirty ? t.discard : t.cancel}</button>
</div>
{#if dirty}<p class="hint" role="status">{confirming ? t.discardHint : t.unsaved}</p>{/if}
{#if error}<p class="error-text" role="alert">{error}</p>{/if}

<style>
  .cols {
    margin-bottom: var(--space-2);
    max-width: 120px;
  }
  .stage {
    max-width: 460px;
    margin-bottom: var(--space-2);
  }
  .detail {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-width: 460px;
    margin-bottom: var(--space-2);
    padding: var(--space-2);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .detail .line {
    margin-top: 0;
  }
  .id {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
  }
  .line,
  .form {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-1);
  }
  .form {
    flex-wrap: wrap;
  }
  .form input {
    flex: 1 1 140px;
    min-width: 0;
  }
  .mini {
    display: grid;
    place-items: center;
    padding: 0;
    width: 32px;
    height: 32px;
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
</style>
