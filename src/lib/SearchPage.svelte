<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "./events";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { Entity } from "./types";

  // Same order as SUPPORTED_DOMAINS in ha/entities.rs; Rust validates what is saved.
  const DOMAINS = ["light", "switch", "fan", "input_boolean", "automation", "cover", "media_player", "scene", "script", "button", "input_button"];

  let selected = $state<string[]>([]);
  let entities = $state<Entity[]>([]);
  let error = $state("");
  let filterMode = $state<"off" | "hide" | "only">("off");
  let filterList = $state<string[]>([]);
  let newEntry = $state("");

  const count = (d: string) => entities.filter((e) => e.domain === d).length;
  const loadEntities = () => invoke<Entity[]>("get_entities").then((e) => (entities = e));

  // Saved immediately. Nothing ticked means all domains.
  function save() {
    error = "";
    invoke("set_search_domains", { domains: selected }).catch((e) => (error = String(e)));
  }

  function saveFilter() {
    error = "";
    invoke("set_search_filter", { filter: { mode: filterMode, entities: filterList } }).catch((e) => (error = String(e)));
  }

  function addEntry(event: Event) {
    event.preventDefault();
    const v = newEntry.trim();
    if (v && !filterList.includes(v)) {
      filterList = [...filterList, v];
      saveFilter();
    }
    newEntry = "";
  }

  function removeEntry(v: string) {
    filterList = filterList.filter((x) => x !== v);
    saveFilter();
  }

  onMount(() => {
    invoke<{ mode: "off" | "hide" | "only"; entities: string[] }>("get_search_filter").then((f) => {
      filterMode = f.mode;
      filterList = f.entities;
    });
    invoke<string[]>("get_search_domains").then((d) => (selected = d));
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<h1>{t.navSearch}</h1>

<section class="card">
  <p>{t.searchDomainsHint}</p>
  <fieldset>
    <legend>{t.searchDomains}</legend>
    {#each DOMAINS as d}
      <label class="check">
        <input type="checkbox" bind:group={selected} value={d} onchange={save} />
        {t.domainNames[d]} <small>({count(d)})</small>
      </label>
    {/each}
  </fieldset>
  <small>{t.favoritesAlwaysShown}</small>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<section class="card" aria-labelledby="filter">
  <h2 id="filter">{t.entityFilter}</h2>
  <p>{t.entityFilterHint}</p>
  <label>
    {t.entityFilter}
    <select bind:value={filterMode} onchange={saveFilter}>
      <option value="off">{t.entityFilterOff}</option>
      <option value="hide">{t.entityFilterHide}</option>
      <option value="only">{t.entityFilterOnly}</option>
    </select>
  </label>
  <ul>
    {#each filterList as v (v)}
      <li>
        <code>{v}</code>
        <button type="button" class="secondary" aria-label={t.entityFilterRemove(v)} onclick={() => removeEntry(v)}>×</button>
      </li>
    {/each}
  </ul>
  <form onsubmit={addEntry}>
    <input bind:value={newEntry} placeholder="light.kitchen_*" aria-label={t.entityFilterAdd} autocomplete="off" />
    <button type="submit">{t.entityFilterAdd}</button>
  </form>
</section>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    border: 0;
    padding: 0;
    margin: 0 0 var(--space-3);
  }
  legend {
    padding: 0;
    margin-bottom: var(--space-2);
    font-weight: 600;
  }
  p {
    margin: 0 0 var(--space-3);
  }
  ul {
    list-style: none;
    padding: 0;
    margin: var(--space-3) 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  li,
  form {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }
</style>
