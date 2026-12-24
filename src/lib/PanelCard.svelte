<script lang="ts">
  // Quick panel settings: a preview of the real card grid (a click opens that card), plus the editor.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "./events";
  import { mdiViewGridOutline } from "@mdi/js";
  import { onMount } from "svelte";
  import PanelEditor from "./PanelEditor.svelte";
  import PanelGrid from "./cards/PanelGrid.svelte";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import type { Entity, PanelLayout } from "./types";

  let layout = $state<PanelLayout>({ columns: 3, cards: [] });
  let entities = $state<Entity[]>([]);
  let { editing = $bindable(false) }: { editing?: boolean } = $props();
  let first = $state("");

  function edit(cardId = "") {
    first = cardId;
    editing = true;
  }

  const loadEntities = () => invoke<Entity[]>("get_panel_entities").then((e) => (entities = e));
  const loadLayout = () => invoke<PanelLayout>("get_panel_layout").then((l) => (layout = l));

  function saved() {
    editing = false;
    loadLayout();
  }

  onMount(() => {
    loadLayout();
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<section class="card" class:editing aria-labelledby="c-fav">
  <h2 id="c-fav"><Icon path={mdiViewGridOutline} /> {t.panelCards}</h2>
  {#if editing}
    <PanelEditor {entities} {first} onsaved={saved} oncancel={() => (editing = false)} />
  {:else}
    {#if layout.cards.length === 0}
      <p class="hint">{t.noCards}</p>
    {:else}
      <!-- With `editor` a click picks the card and never switches a real device. -->
      <p class="hint">{t.previewHint}</p>
      <div class="preview"><PanelGrid {layout} {entities} onaction={() => {}} editor={{ selected: "", onselect: edit }} /></div>
    {/if}
    <button type="button" class="secondary" onclick={() => edit()}>{t.edit}</button>
  {/if}
</section>

<style>
  .editing {
    grid-column: 1 / -1;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--muted);
    font-size: var(--font-md);
  }
  .preview {
    max-width: 460px;
    margin-bottom: var(--space-2);
    opacity: 0.95;
  }
</style>
