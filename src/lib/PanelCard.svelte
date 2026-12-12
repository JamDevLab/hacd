<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "./events";
  import { mdiStarOutline } from "@mdi/js";
  import { onMount } from "svelte";
  import PanelEditor from "./PanelEditor.svelte";
  import Icon from "./Icon.svelte";
  import { domainIcon, domainOf, isAction, isOn } from "./domainIcons";
  import { stateLabel, t } from "./i18n";
  import type { Entity } from "./types";

  let favorites = $state<string[]>([]);
  let entities = $state<Entity[]>([]);
  let editing = $state(false);
  let error = $state("");

  const byId = $derived(new Map(entities.map((e) => [e.entity_id, e])));
  // Fall back to the id while HA is not connected, so the list still shows what is configured.
  const rows = $derived(favorites.map((id) => byId.get(id) ?? { entity_id: id, domain: domainOf(id), name: id, state: "", attrs: {} }));

  const loadEntities = () => invoke<Entity[]>("get_panel_entities").then((e) => (entities = e));
  const loadFavorites = () => invoke<string[]>("get_favorites").then((f) => (favorites = f));

  async function toggle(id: string) {
    error = "";
    try {
      await invoke("toggle_entity", { entityId: id });
    } catch (e) {
      error = String(e);
    }
  }

  function saved() {
    editing = false;
    loadFavorites();
  }

  onMount(() => {
    loadFavorites();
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
    <h3>{t.panelCards}</h3>
    <PanelEditor {entities} onsaved={saved} oncancel={() => (editing = false)} />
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
    <button type="button" class="link" onclick={() => (editing = true)}>{t.edit}</button>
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
  .link {
    background: none;
    color: var(--accent);
    padding: 0;
    height: 32px;
  }
</style>
