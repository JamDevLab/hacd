<script lang="ts">
  // Search overlay: type, arrow keys, Enter switches the selected entity. Rust creates and destroys the window.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "#lib/events.ts";
  import { onMount, tick } from "svelte";
  import Icon from "#lib/Icon.svelte";
  import { domainIcon } from "#lib/domainIcons.ts";
  import { stateLabel, t } from "#lib/i18n.ts";
  import type { Entity } from "#lib/types.ts";
  import { mdiCommentProcessingOutline } from "@mdi/js";

  let { onassist }: { onassist: () => void } = $props();
  /** Extra row that opens Assist; an entity id always has a dot, so it cannot clash. */
  const ASSIST: Entity = { entity_id: "assist", domain: "assist", name: "Assist", state: "", attrs: {} };

  const MAX_ROWS = 8;

  let entities = $state<Entity[]>([]);
  let favorites = $state<string[]>([]);
  let query = $state("");
  let selected = $state(0);
  let error = $state("");

  const words = $derived(query.toLowerCase().split(/\s+/).filter(Boolean));
  const results = $derived.by(() => {
    if (words.length === 0) {
      const rank = (e: Entity) => favorites.indexOf(e.entity_id);
      const favs = entities.filter((e) => rank(e) >= 0).sort((a, b) => rank(a) - rank(b));
      return [...favs, ...entities.filter((e) => rank(e) < 0)].slice(0, MAX_ROWS);
    }
    const typed = words.join(" ");
    const assist = typed.length >= 3 && "assist".startsWith(typed) ? [ASSIST] : [];
    const found = entities
      .filter((e) => {
        const hay = `${e.name} ${e.entity_id}`.toLowerCase();
        return words.every((w) => hay.includes(w));
      });
    return [...assist, ...found].slice(0, MAX_ROWS);
  });

  /** Splits `text` into [plain, match, plain, ...] so matches can be marked. */
  function parts(text: string): string[] {
    if (words.length === 0) return [text];
    const escaped = [...words].sort((a, b) => b.length - a.length).map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
    return text.split(new RegExp(`(${escaped.join("|")})`, "i"));
  }

  const close = () => invoke("close_popup");
  const loadEntities = () => invoke<Entity[]>("get_search_entities").then((e) => (entities = e));

  async function run(e: Entity | undefined) {
    if (!e) return;
    if (e === ASSIST) return onassist();
    try {
      await invoke("toggle_entity", { entityId: e.entity_id });
      await close();
    } catch (err) {
      error = String(err);
    }
  }

  function keydown(ev: KeyboardEvent) {
    if (ev.key === "Escape") return close();
    if (ev.key === "Enter") return run(results[selected]);
    const step = ev.key === "ArrowDown" ? 1 : ev.key === "ArrowUp" ? -1 : 0;
    if (!step || results.length === 0) return;
    ev.preventDefault();
    selected = (selected + step + results.length) % results.length;
    tick().then(() => document.getElementById(`opt-${selected}`)?.scrollIntoView({ block: "nearest" }));
  }

  $effect(() => {
    query; // a new query starts at the top
    selected = 0;
  });

  onMount(() => {
    invoke<string[]>("get_favorites").then((f) => (favorites = f));
    loadEntities();
    const unlisten = listen("entities-changed", loadEntities);
    return () => {
      unlisten.then((f) => f());
    };
  });
</script>

<svelte:window onkeydown={keydown} />

<main>
  <!-- svelte-ignore a11y_autofocus -->
  <input
    autofocus
    bind:value={query}
    role="combobox"
    aria-expanded="true"
    aria-controls="results"
    aria-activedescendant={results.length ? `opt-${selected}` : undefined}
    aria-label={t.searchEntities}
    placeholder={t.overlayPlaceholder}
    autocomplete="off"
  />
  {#if entities.length === 0 && results.length === 0}
    <p class="hint" role="status">{t.hotkeysNoEntities}</p>
  {:else if results.length === 0}
    <p class="hint" role="status">{t.noResults}</p>
  {/if}
  <ul id="results" role="listbox" aria-label={t.searchEntities}>
    {#each results as e, i (e.entity_id)}
      <li id="opt-{i}" role="option" aria-selected={i === selected}>
        <button type="button" tabindex="-1" class:sel={i === selected} onmousemove={() => (selected = i)} onclick={() => run(e)}>
          <Icon path={e === ASSIST ? mdiCommentProcessingOutline : domainIcon(e.domain)} />
          <span class="text">
            <span class="name">{#each parts(e.name) as p, k}{#if k % 2}<mark>{p}</mark>{:else}{p}{/if}{/each}</span>
            <small>{e === ASSIST ? t.assistPlaceholder : `${e.entity_id} · ${stateLabel(e.state)}`}</small>
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
  <footer><small>{t.overlayHint}</small></footer>
</main>

<style>
  :global(body) {
    overflow: hidden;
  }
  main {
    box-sizing: border-box;
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: 1px solid var(--border);
  }
  main > input:not([type="checkbox"]) {
    height: 44px;
    font-size: var(--font-lg);
  }
  ul {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    height: 40px;
    background: transparent;
    color: var(--fg);
    font-weight: 400;
    text-align: left;
  }
  button.sel {
    background: var(--accent);
    color: var(--on-accent);
  }
  button.sel small {
    color: var(--on-accent);
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.2;
  }
  .text > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  mark {
    background: none;
    color: inherit;
    font-weight: 700;
    text-decoration: underline;
  }
  p {
    margin: 0;
  }
</style>
