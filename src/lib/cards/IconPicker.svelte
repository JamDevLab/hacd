<script lang="ts">
  // Card icon: a grid of the built-in icons plus any Home Assistant (Material Design) icon by name.
  import { mdiChevronDown } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { t } from "../i18n";
  import { customIcons } from "./customIcons";
  import { isMdi, mdiKey, mdiPath } from "./mdiLazy.svelte";

  let { value, entityIcon, onpick }: { value: string; entityIcon?: string | null; onpick: (key: string) => void } = $props();

  let typed = $state("");
  const typedKey = $derived(mdiKey(typed));
  const typedPath = $derived(typedKey ? mdiPath(typedKey) : undefined);
  const haKey = $derived(entityIcon ? mdiKey(entityIcon) : "");
  const current = $derived(customIcons[value] ?? (isMdi(value) ? mdiPath(value) : undefined));

  function apply() {
    if (typedPath) onpick(typedKey);
  }
</script>

<details class="picker">
  <summary>
    <span class="label">{t.cardIcon}</span>
    <span class="current">
      {#if current}<Icon path={current} size={20} />{:else}{t.customIcons[""]}{/if}
      {#if isMdi(value)}<small>{value.replace("mdi-", "mdi:")}</small>{/if}
    </span>
    <span class="change">{t.changeIcon}<Icon path={mdiChevronDown} size={18} /></span>
  </summary>
  <div class="grid">
    <button type="button" class="secondary" class:selected={value === ""} aria-pressed={value === ""} onclick={() => onpick("")}>{t.customIcons[""]}</button>
    {#each Object.entries(customIcons) as [key, path]}
      <button type="button" class="secondary ico" class:selected={value === key} aria-pressed={value === key} title={t.customIcons[key]} aria-label={t.customIcons[key]} onclick={() => onpick(key)}><Icon {path} size={20} /></button>
    {/each}
  </div>
  <label>
    {t.haIcon}
    <span class="line">
      <input bind:value={typed} placeholder="mdi:sofa" onchange={apply} onkeydown={(e) => e.key === "Enter" && (e.preventDefault(), apply())} />
      {#if typedPath}<Icon path={typedPath} size={22} />{/if}
    </span>
  </label>
  {#if typed && typedKey && !typedPath}<small role="status">{t.haIconUnknown}</small>{/if}
  {#if haKey && mdiPath(haKey) && value !== haKey}
    <button type="button" class="secondary" onclick={() => onpick(haKey)}><Icon path={mdiPath(haKey) ?? ""} size={18} /> {t.haIconFromEntity(entityIcon ?? "")}</button>
  {/if}
</details>

<style>
  .picker {
    width: 100%;
  }
  /* Looks like a button, so it is clear that it can be clicked. */
  summary {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background: var(--surface);
    cursor: pointer;
    list-style: none;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary:hover {
    border-color: var(--accent);
  }
  summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .label {
    color: var(--muted);
  }
  .current {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .change {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--accent);
    font-weight: 600;
  }
  .picker[open] .change :global(svg) {
    transform: rotate(180deg);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(40px, 1fr));
    gap: var(--space-1);
    margin: var(--space-2) 0;
  }
  .grid button {
    height: 36px;
    padding: 0 var(--space-1);
    display: grid;
    place-items: center;
  }
  .grid button:first-child {
    grid-column: span 2;
    font-size: var(--font-sm);
  }
  .selected {
    outline: 2px solid var(--accent);
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
