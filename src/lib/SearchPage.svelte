<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import EntityPicker from "./EntityPicker.svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import type { Entity } from "./types";

  type Mode = "off" | "hide" | "only";
  const EXAMPLES = ["light.*", "sensor.*_battery", "*kitchen*", "switch.desk_lamp"];

  let mode = $state<Mode>("off");
  let list = $state<string[]>([]);
  let newEntry = $state("");
  let entities = $state<Entity[]>([]);
  let error = $state("");

  // Saved immediately; Rust trims entries and drops empty ones, so do the same here to stay in step.
  function save() {
    list = list.map((v) => v.trim()).filter(Boolean);
    error = "";
    invoke("set_search_filter", { filter: { mode, entities: list } }).catch((e) => (error = String(e)));
  }

  function add(value: string) {
    const v = value.trim();
    if (v && !list.includes(v)) {
      list = [...list, v];
      save();
    }
  }

  onMount(() => {
    invoke<Entity[]>("get_panel_entities").then((e) => (entities = e));
    invoke<{ mode: Mode; entities: string[] }>("get_search_filter").then((f) => {
      mode = f.mode;
      list = f.entities;
    });
  });
</script>

<h1>{t.navSearch}</h1>

<section class="card" aria-labelledby="filter">
  <div class="with-help"><h2 id="filter">{t.entityFilter}</h2><Help text={t.entityFilterHint} about={t.entityFilter} /></div>
  <label>
    {t.entityFilterMode}
    <select bind:value={mode} onchange={save}>
      <option value="off">{t.entityFilterOff}</option>
      <option value="hide">{t.entityFilterHide}</option>
      <option value="only">{t.entityFilterOnly}</option>
    </select>
  </label>

  <div class="with-help"><h3>{t.entityFilterPatterns}</h3><Help text={t.entityFilterWildcard} about={t.entityFilterPatterns} /></div>
  {#each list as _, i}
    <div class="entry">
      <input bind:value={list[i]} onchange={save} aria-label={t.entityFilterEntry(i + 1)} autocomplete="off" spellcheck="false" />
      <button type="button" class="secondary" aria-label={t.entityFilterRemove(list[i])} onclick={() => ((list = list.filter((_, j) => j !== i)), save())}>×</button>
    </div>
  {/each}
  <form
    class="entry"
    onsubmit={(e) => {
      e.preventDefault();
      add(newEntry);
      newEntry = "";
    }}
  >
    <EntityPicker bind:value={newEntry} {entities} label={t.entityFilterAdd} onpick={(id) => { add(id); newEntry = ""; }} />
    <button type="submit">{t.entityFilterAdd}</button>
  </form>

  <h3>{t.entityFilterExamples}</h3>
  <div class="chips">
    {#each EXAMPLES as ex}
      <button type="button" class="secondary chip" title={t.entityFilterAddExample(ex)} onclick={() => add(ex)}><code>{ex}</code></button>
    {/each}
  </div>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<style>
  .with-help > h3 {
    margin: 0;
  }
  .with-help:has(> h3) {
    margin: var(--space-4) 0 var(--space-2);
  }
  .entry {
    display: flex;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  .entry input {
    flex: 1;
    min-width: 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-bottom: var(--space-2);
  }
  .chip {
    height: 28px;
    padding: 0 var(--space-3);
    border-radius: 14px;
    font-weight: 400;
  }
</style>
