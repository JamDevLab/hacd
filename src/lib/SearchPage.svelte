<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { Entity } from "./types";

  // Same order as SUPPORTED_DOMAINS in ha/entities.rs; Rust validates what is saved.
  const DOMAINS = ["light", "switch", "fan", "input_boolean", "automation", "cover", "media_player", "scene", "script", "button", "input_button"];

  let selected = $state<string[]>([]);
  let entities = $state<Entity[]>([]);
  let error = $state("");

  const count = (d: string) => entities.filter((e) => e.domain === d).length;
  const loadEntities = () => invoke<Entity[]>("get_entities").then((e) => (entities = e));

  // Saved immediately. Nothing ticked means all domains.
  function save() {
    error = "";
    invoke("set_search_domains", { domains: selected }).catch((e) => (error = String(e)));
  }

  onMount(() => {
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
</style>
