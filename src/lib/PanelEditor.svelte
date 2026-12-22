<script lang="ts">
  // Settings-window editor for the quick panel: columns and a list of cards. Rust validates on save.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import PanelGrid from "./cards/PanelGrid.svelte";
  import { kindsFor, missing } from "./cards/cards";
  import CardDetail from "./CardDetail.svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import { domainOf } from "./domainIcons";
  import { t } from "./i18n";
  import { guardUnsaved } from "./unsaved.svelte";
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

  /** Another type or entity keeps the place and look the user gave the card. */
  async function swap(i: number, entityId: string, type?: CardType) {
    const old = $state.snapshot(draft.cards[i]) as Card;
    const card = await fresh(entityId, type, []);
    if (!card) return;
    error = "";
    snap();
    const { id, w, h, label, icon, color } = old;
    draft.cards[i] = { ...card, id, w, h, label, icon, color };
    remember(draft.cards[i]);
  }

  function setEntity(i: number, entityId: string) {
    const card = draft.cards[i];
    if (!kindsFor(domainOf(entityId)).includes(card.type)) return swap(i, entityId);
    snap();
    card.entity = entityId;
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
    if (ev.key === "Escape") selected = "";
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

  const guard = guardUnsaved(() => [draft, draft.cards.map((c) => c.type === "custom" && dataText[c.id])], save);
  let confirming = $state(false);
  function cancel() {
    if (guard.dirty && !confirming) confirming = true;
    else oncancel();
  }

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
      return false;
    }
    try {
      await invoke("set_panel_layout", { layout: draft });
      error = "";
      onsaved();
      return true;
    } catch (e) {
      error = String(e);
      return false;
    }
  }

  onMount(() => {
    invoke<PanelLayout>("get_panel_layout").then((l) => {
      draft = l;
      l.cards.forEach(remember);
      guard.mark();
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
  <PanelGrid layout={draft} {entities} onaction={() => {}} editor={{ selected, onselect: (id) => (selected = selected === id ? "" : id), onmove: reorder }} />
</div>
{#if sel}
  {@const i = draft.cards.indexOf(sel)}
  <CardDetail
    card={sel}
    entity={entityOf(sel)}
    {entities}
    columns={draft.columns}
    index={i}
    count={draft.cards.length}
    data={dataText[sel.id] ?? ""}
    ondata={(text) => (dataText[sel.id] = text)}
    onpatch={(patch) => Object.assign(sel, patch)}
    ontype={(type) => swap(i, sel.entity, type)}
    onentity={(id) => setEntity(i, id)}
    onsize={(size) => setSize(sel, size)}
    onmove={(by) => move(i, by)}
    onduplicate={() => duplicate(i)}
    onremove={() => remove(i)}
    onclose={() => (selected = "")}
  />
{/if}
<section class="add" aria-labelledby="add-card">
  <h3 id="add-card">{t.addCardLabel}</h3>
  <EntityPicker bind:value={adding} {entities} label={t.addCardLabel} onpick={add} />
  <div class="line">
    <button type="button" class="secondary" onclick={() => add("", "assist")}>{t.addAssist}</button>
    <button type="button" class="secondary" onclick={() => add("", "command")}>{t.addCommand}</button>
    <button type="button" class="secondary" onclick={() => add("", "spacer")}>{t.addSpacer}</button>
  </div>
</section>
{#if entities.length === 0}<p class="hint" role="status">{t.hotkeysNoEntities}</p>{/if}
<div class="actions">
  <button type="button" onclick={save}>{t.save}</button>
  <button type="button" class="secondary" disabled={history.length === 0} onclick={undo}>{t.undo}</button>
  <button type="button" class="secondary" onclick={cancel}>{confirming && guard.dirty ? t.discard : t.cancel}</button>
</div>
{#if guard.dirty}<p class="hint" role="status">{confirming ? t.discardHint : t.unsaved}</p>{/if}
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
  .add {
    max-width: 460px;
  }
  h3 {
    margin: 0 0 var(--space-1);
    font-size: inherit;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
</style>
