<script lang="ts">
  // Text field with a dropdown of matching entities (by name or entity id). Free text stays allowed.
  import Icon from "./Icon.svelte";
  import { domainIcon, domainOf } from "./domainIcons";
  import { stateLabel, t } from "./i18n";
  import type { Entity } from "./types";

  let { value = $bindable(), entities, label, onpick }: {
    value: string;
    entities: Entity[];
    label: string;
    onpick?: (entityId: string) => void;
  } = $props();

  let focused = $state(false);

  const current = $derived(entities.find((e) => e.entity_id === value));
  const matches = $derived.by(() => {
    const q = value.trim().toLowerCase();
    return entities
      .filter((e) => e.entity_id !== value && (e.entity_id.includes(q) || e.name.toLowerCase().includes(q)))
      .slice(0, 50);
  });

  function leave(e: FocusEvent) {
    if (!(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) focused = false;
  }

  function pick(id: string) {
    value = id;
    focused = false;
    onpick?.(id);
  }
</script>

<div class="entity" onfocusin={() => (focused = true)} onfocusout={leave}>
  <Icon path={domainIcon(current?.domain ?? domainOf(value))} />
  <input bind:value placeholder={t.entityPlaceholder} aria-label={label} autocomplete="off" onclick={() => (focused = true)} oninput={() => (focused = true)} />
  {#if current}<small>{stateLabel(current.state)}</small>{/if}
  {#if focused && matches.length}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <!-- mousedown on the scrollbar would blur the input and close the list -->
    <ul onmousedown={(e) => e.preventDefault()}>
      {#each matches as m}
        <li>
          <!-- mousedown would blur the input before the click lands -->
          <button type="button" class="pick" onmousedown={(e) => e.preventDefault()} onclick={() => pick(m.entity_id)}>
            <Icon path={domainIcon(m.domain)} />
            <span class="text">{m.name}<small>{stateLabel(m.state)} · {m.entity_id}</small></span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .entity {
    min-width: 0;
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  input {
    flex: 1;
    min-width: 0;
  }
  ul {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    z-index: 1;
    max-height: 280px;
    overflow-y: auto;
    margin: var(--space-1) 0 0;
    padding: var(--space-1);
    list-style: none;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    box-shadow: var(--shadow);
  }
  .pick {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    height: auto;
    padding: var(--space-1) var(--space-2);
    background: transparent;
    color: var(--fg);
    font-weight: 400;
    text-align: left;
  }
  .pick:hover {
    background: var(--bg);
  }
  /* Wraps instead of cutting off: long ids often differ only at the end. */
  .text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .text small {
    display: block;
  }
</style>
