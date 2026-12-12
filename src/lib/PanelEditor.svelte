<script lang="ts">
  // Settings-window editor for the quick panel: columns and a list of cards. Rust validates on save.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiArrowDown, mdiArrowUp, mdiClose, mdiDragVertical } from "@mdi/js";
  import { onMount } from "svelte";
  import { cardName, kindsFor, missing, sizeOptions } from "./cards/cards";
  import { customIcons } from "./cards/customIcons";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import { domainIcon } from "./domainIcons";
  import { t } from "./i18n";
  import type { Card, CardType, Entity, PanelLayout } from "./types";

  let { entities, onsaved, oncancel }: { entities: Entity[]; onsaved: () => void; oncancel: () => void } = $props();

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

  async function add(id: string) {
    adding = "";
    if (draft.cards.length >= MAX_CARDS) return void (error = t.panelFull(MAX_CARDS));
    const card = await fresh(id, undefined, draft.cards.map((c) => c.id));
    if (!card) return;
    error = "";
    draft.cards.push(card);
    remember(card);
  }

  async function setType(i: number, type: CardType) {
    const old = draft.cards[i];
    const card = await fresh(old.entity, type, []);
    if (!card) return;
    draft.cards[i] = { ...card, id: old.id, label: old.label };
    remember(draft.cards[i]);
  }

  function setSize(card: Card, size: string) {
    [card.w, card.h] = size.split("x").map(Number);
  }

  function move(i: number, by: number) {
    const j = i + by;
    if (j < 0 || j >= draft.cards.length) return;
    [draft.cards[i], draft.cards[j]] = [draft.cards[j], draft.cards[i]];
  }

  let dragFrom = $state<number | null>(null);
  let dragOver = $state<number | null>(null);

  // The webview does not scroll while dragging, so nudge the page when the pointer nears its top or bottom edge.
  function autoscroll(ev: DragEvent) {
    if (dragFrom === null) return;
    const area = document.querySelector("main");
    if (!area) return;
    const { top, bottom } = area.getBoundingClientRect();
    const EDGE = 60;
    if (ev.clientY < top + EDGE) area.scrollBy(0, -20);
    else if (ev.clientY > bottom - EDGE) area.scrollBy(0, 20);
  }

  function drop(to: number) {
    if (dragFrom !== null && dragFrom !== to) {
      const [card] = draft.cards.splice(dragFrom, 1);
      draft.cards.splice(to, 0, card);
    }
    dragFrom = dragOver = null;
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
    });
  });
</script>

<svelte:window ondragover={autoscroll} />

<label class="cols">
  {t.panelColumns}
  <select bind:value={draft.columns}>
    {#each [2, 3, 4, 5, 6] as n}<option value={n}>{n}</option>{/each}
  </select>
</label>
<ul>
  {#each draft.cards as c, i (c.id)}
    {@const e = entityOf(c)}
    {@const name = cardName(c, e)}
    <li
      class:over={dragOver === i && dragFrom !== i}
      ondragover={(ev) => { if (dragFrom !== null) { ev.preventDefault(); dragOver = i; } }}
      ondrop={(ev) => { ev.preventDefault(); drop(i); }}
    >
      <div class="line">
        <span
          class="grip"
          role="presentation"
          draggable="true"
          title={t.dragToReorder}
          ondragstart={(ev) => { dragFrom = i; ev.dataTransfer?.setData("text/plain", c.id); }}
          ondragend={() => (dragFrom = dragOver = null)}
        ><Icon path={mdiDragVertical} /></span>
        <Icon path={domainIcon(e.domain)} />
        <input class="name" bind:value={c.label} placeholder={e.name} aria-label={t.cardName} maxlength="40" />
        <button type="button" class="secondary mini" aria-label={t.moveUp(name)} disabled={i === 0} onclick={() => move(i, -1)}><Icon path={mdiArrowUp} /></button>
        <button type="button" class="secondary mini" aria-label={t.moveDown(name)} disabled={i === draft.cards.length - 1} onclick={() => move(i, 1)}><Icon path={mdiArrowDown} /></button>
        <button type="button" class="secondary mini" aria-label={t.removeCard(name)} onclick={() => draft.cards.splice(i, 1)}><Icon path={mdiClose} /></button>
      </div>
      <div class="line">
        <small class="id">{c.entity}</small>
      </div>
      <div class="line">
        <select aria-label={t.cardType} value={c.type} onchange={(ev) => setType(i, ev.currentTarget.value as CardType)}>
          {#each kindsFor(e.domain) as k}<option value={k}>{t.cardTypes[k]}</option>{/each}
        </select>
        <select aria-label={t.cardSize} value={`${c.w}x${c.h}`} onchange={(ev) => setSize(c, ev.currentTarget.value)}>
          {#each new Set([`${c.w}x${c.h}`, ...sizeOptions(c.type, draft.columns)]) as s}<option value={s}>{s}</option>{/each}
        </select>
      </div>
      {#if c.type === "custom"}
        <div class="form">
          <select aria-label={t.customIcon} value={c.icon ?? ""} onchange={(ev) => (c.icon = ev.currentTarget.value)}>
            <option value="">{t.customIcons[""]}</option>
            {#each Object.keys(customIcons) as k}<option value={k}>{t.customIcons[k]}</option>{/each}
          </select>
          <input bind:value={c.service} placeholder="domain.service" aria-label={t.customService} />
          <input bind:value={dataText[c.id]} placeholder={`{"brightness_pct": 50}`} aria-label={t.customData} />
        </div>
      {:else if c.type === "climate"}
        <label class="check"><input type="checkbox" bind:checked={c.detail} />{t.climateDetail}</label>
      {:else if c.type === "camera"}
        <label class="check">{t.cameraInterval}<input type="number" min="5" max="300" bind:value={c.interval} /></label>
      {/if}
    </li>
  {/each}
</ul>
<EntityPicker bind:value={adding} {entities} label={t.addCardLabel} onpick={add} />
{#if entities.length === 0}<p class="hint" role="status">{t.hotkeysNoEntities}</p>{/if}
<div class="actions">
  <button type="button" onclick={save}>{t.save}</button>
  <button type="button" class="secondary" onclick={oncancel}>{t.cancel}</button>
</div>
{#if error}<p class="error-text" role="alert">{error}</p>{/if}

<style>
  .grip {
    cursor: grab;
    display: inline-flex;
    opacity: 0.6;
  }
  li.over {
    box-shadow: 0 -2px 0 var(--accent, currentColor);
  }
  .cols {
    margin-bottom: var(--space-2);
    max-width: 120px;
  }
  ul {
    list-style: none;
    margin: 0 0 var(--space-2);
    padding: 0;
  }
  li {
    margin-bottom: var(--space-2);
    padding: var(--space-2);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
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
  .form input,
  .form select {
    flex: 1 1 140px;
    min-width: 0;
  }
  .name {
    flex: 1;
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
