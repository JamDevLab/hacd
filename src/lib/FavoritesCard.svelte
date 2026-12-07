<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { mdiClose, mdiStarOutline } from "@mdi/js";
  import { onMount } from "svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import { domainIcon, domainOf, isAction, isOn } from "./domainIcons";
  import { stateLabel, t } from "./i18n";
  import type { Entity } from "./types";

  let favorites = $state<string[]>([]);
  let entities = $state<Entity[]>([]);
  let editing = $state(false);
  let draft = $state<string[]>([]);
  let adding = $state("");
  let error = $state("");

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
  // Fall back to the id while HA is not connected, so the list still shows what is configured.
  const rows = $derived(favorites.map((id) => byId.get(id) ?? { entity_id: id, domain: domainOf(id), name: id, state: "" }));
  const addable = $derived(entities.filter((e) => !draft.includes(e.entity_id)));

  const loadEntities = () => invoke<Entity[]>("get_entities").then((e) => (entities = e));

  async function toggle(id: string) {
    error = "";
    try {
      await invoke("toggle_entity", { entityId: id });
    } catch (e) {
      error = String(e);
    }
  }

  function edit() {
    draft = [...favorites];
    error = "";
    editing = true;
  }

  async function save() {
    try {
      await invoke("set_favorites", { favorites: draft });
      favorites = draft;
      editing = false;
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  function add(id: string) {
    if (byId.has(id)) draft = [...draft, id];
    adding = "";
  }

  onMount(() => {
    invoke<string[]>("get_favorites").then((f) => (favorites = f));
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<section class="card" aria-labelledby="c-fav">
  <h2 id="c-fav"><Icon path={mdiStarOutline} /> {t.favorites}</h2>
  {#if editing}
    <ul>
      {#each draft as id}
        <li>
          <Icon path={domainIcon(domainOf(id))} />
          <span class="name">{byId.get(id)?.name ?? id}</span>
          <button type="button" class="secondary" aria-label={t.removeFavorite(byId.get(id)?.name ?? id)} onclick={() => (draft = draft.filter((d) => d !== id))}>
            <Icon path={mdiClose} />
          </button>
        </li>
      {/each}
    </ul>
    <EntityPicker bind:value={adding} entities={addable} label={t.addFavoriteLabel} onpick={add} />
    {#if entities.length === 0}<p class="hint" role="status">{t.hotkeysNoEntities}</p>{/if}
    <div class="actions">
      <button type="button" onclick={save}>{t.save}</button>
      <button type="button" class="secondary" onclick={() => (editing = false)}>{t.cancel}</button>
    </div>
  {:else}
    {#if rows.length === 0}
      <p class="hint">{t.noFavorites}</p>
    {:else}
      <ul>
        {#each rows as e}
          <li>
            <Icon path={domainIcon(e.domain)} />
            <span class="name">{e.name}</span>
            <small>{stateLabel(e.state)}</small>
            {#if isAction(e.domain)}
              <button type="button" class="secondary" onclick={() => toggle(e.entity_id)}>{t.activate}</button>
            {:else}
              <button type="button" class="switch" role="switch" aria-checked={isOn(e.state)} aria-label={t.switchEntity(e.name)} onclick={() => toggle(e.entity_id)}></button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    <button type="button" class="link" onclick={edit}>{t.edit}</button>
  {/if}
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--muted);
    font-size: var(--font-md);
  }
  ul {
    list-style: none;
    margin: 0 0 var(--space-2);
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-1) 0;
  }
  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .switch {
    position: relative;
    width: 40px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 11px;
    background: var(--bg);
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--muted);
  }
  .switch[aria-checked="true"] {
    background: var(--accent);
    border-color: var(--accent);
  }
  .switch[aria-checked="true"]::after {
    left: 20px;
    background: var(--on-accent);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .link {
    background: none;
    color: var(--accent);
    padding: 0;
    height: 32px;
  }
</style>
