<script lang="ts">
  // Quick panel settings: a read-only preview of the real card grid, plus the editor.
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
  let editing = $state(false);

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

<section class="card" aria-labelledby="c-fav">
  <h2 id="c-fav"><Icon path={mdiViewGridOutline} /> {t.panelCards}</h2>
  {#if editing}
    <PanelEditor {entities} onsaved={saved} oncancel={() => (editing = false)} />
  {:else}
    {#if layout.cards.length === 0}
      <p class="hint">{t.noCards}</p>
    {:else}
      <!-- inert: a preview must not switch real devices -->
      <div class="preview" inert><PanelGrid {layout} {entities} onaction={() => {}} /></div>
    {/if}
    <button type="button" class="link" onclick={() => (editing = true)}>{t.edit}</button>
  {/if}
</section>

<style>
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
  .link {
    background: none;
    color: var(--accent);
    padding: 0;
    height: 32px;
  }
</style>
