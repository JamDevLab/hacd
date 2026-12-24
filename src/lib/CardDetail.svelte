<script lang="ts">
  // The fields of the card selected in the quick panel editor. Changes go to the editor as patches.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiArrowDown, mdiArrowUp, mdiClose, mdiContentCopy, mdiDeleteOutline } from "@mdi/js";
  import ChangeRow from "./cards/ChangeRow.svelte";
  import IconPicker from "./cards/IconPicker.svelte";
  import { cardColors, cardName, kindsFor, sizeOptions } from "./cards/cards";
  import EntityPicker from "./EntityPicker.svelte";
  import Icon from "./Icon.svelte";
  import { domainIcon } from "./domainIcons";
  import { t } from "./i18n";
  import type { Card, CardType, Entity } from "./types";

  let { card: c, entity: e, entities, columns, index, count, data, ondata, onpatch, ontype, onentity, onsize, onmove, onduplicate, onremove, onclose }: {
    card: Card;
    entity: Entity;
    entities: Entity[];
    columns: number;
    index: number;
    count: number;
    /** Custom card: the service data as typed. */
    data: string;
    ondata: (text: string) => void;
    onpatch: (patch: Partial<Card>) => void;
    ontype: (type: CardType) => void;
    onentity: (entityId: string) => void;
    onsize: (size: string) => void;
    onmove: (by: number) => void;
    onduplicate: () => void;
    onremove: () => void;
    onclose: () => void;
  } = $props();

  const name = $derived(c.type === "spacer" ? t.cardTypes.spacer : cardName(c, e));
  const sizes = $derived(new Set([`${c.w}x${c.h}`, ...sizeOptions(c.type, columns)]));
  // Same kind of entity first: that is the usual swap, and the list is cut after 50.
  const choices = $derived.by(() => {
    const others = entities.filter((x) => x.entity_id !== c.entity);
    return [...others.filter((x) => x.domain === e.domain), ...others.filter((x) => x.domain !== e.domain)];
  });
  let own = $state<string[]>([]);
  $effect(() => {
    if (c.type === "command") invoke<{ custom: { id: string }[] }>("get_commands_config").then((r) => (own = r.custom.map((x) => x.id)));
  });
  let search = $state("");
  let changing = $state(false);
  let box = $state<HTMLElement>();

  // In a narrow window the detail sits below the grid and can be out of view.
  $effect(() => {
    void c.id;
    search = "";
    changing = false;
    if (matchMedia("(max-width: 959px)").matches) box?.scrollIntoView({ block: "nearest" });
  });

  // "20, 50 100" -> [20, 50, 100]; Rust checks count and range on save.
  const parsePresets = (text: string) =>
    text.split(/[\s,;]+/).filter(Boolean).map(Number).filter((n) => Number.isFinite(n)).map(Math.round);
</script>

{#snippet tool(label: string, path: string, run: () => void, disabled = false)}
  <button type="button" class="secondary mini" aria-label={label} title={label} {disabled} onclick={run}><Icon {path} /></button>
{/snippet}

<section class="detail" aria-label={name} bind:this={box}>
  <div class="line">
    <Icon path={domainIcon(e.domain)} />
    <strong class="name">{name}</strong>
    {@render tool(t.moveUp(name), mdiArrowUp, () => onmove(-1), index === 0)}
    {@render tool(t.moveDown(name), mdiArrowDown, () => onmove(1), index === count - 1)}
    {@render tool(t.duplicateCard(name), mdiContentCopy, onduplicate)}
    {@render tool(t.removeCard(name), mdiDeleteOutline, onremove)}
    {@render tool(t.closeCard, mdiClose, onclose)}
  </div>
  {#if c.entity}
    <ChangeRow label={t.cardEntity} bind:open={changing}>
      {#snippet current()}<span>{e.name}{#if e.name !== c.entity}<br /><small>{c.entity}</small>{/if}</span>{/snippet}
      <div class="swap"><EntityPicker bind:value={search} entities={choices} label={t.cardEntity} onpick={(id) => { search = ""; changing = false; onentity(id); }} /></div>
    </ChangeRow>
  {/if}
  {#if c.type !== "spacer"}
    <label>{t.cardName}<input value={c.label ?? ""} placeholder={cardName({ ...c, label: "" }, e)} maxlength="40" oninput={(ev) => onpatch({ label: ev.currentTarget.value })} /></label>
  {/if}
  <div class="fields">
    {#if c.entity}
      <label>{t.cardType}
        <select value={c.type} onchange={(ev) => ontype(ev.currentTarget.value as CardType)}>
          {#each kindsFor(e.domain) as k}<option value={k}>{t.cardTypes[k]}</option>{/each}
        </select>
      </label>
    {/if}
    <label>{t.cardSize}
      <select value={`${c.w}x${c.h}`} onchange={(ev) => onsize(ev.currentTarget.value)}>
        {#each sizes as s}<option value={s}>{s.replace("x", " × ")}</option>{/each}
      </select>
    </label>
    {#if c.type !== "spacer"}
      <label>{t.cardColor}
        <select value={c.color ?? ""} onchange={(ev) => onpatch({ color: ev.currentTarget.value })}>
          <option value="">{t.cardColors[""]}</option>
          {#each Object.keys(cardColors) as k}<option value={k}>{t.cardColors[k]}</option>{/each}
        </select>
      </label>
    {/if}
  </div>
  {#if c.type !== "spacer"}
    <IconPicker value={c.icon ?? ""} entityIcon={e.icon} onpick={(icon) => onpatch({ icon })} />
  {/if}
  {#if c.type === "custom"}
    <label>{t.customService}<input value={c.service ?? ""} placeholder="domain.service" oninput={(ev) => onpatch({ service: ev.currentTarget.value })} /></label>
    <label>{t.customData}<input value={data} placeholder={`{"brightness_pct": 50}`} oninput={(ev) => ondata(ev.currentTarget.value)} /></label>
  {:else if c.type === "command"}
    <label>{t.cardCommand}
      <select value={c.command ?? ""} onchange={(ev) => onpatch({ command: ev.currentTarget.value })}>
        <option value="" disabled>{t.cardCommandPick}</option>
        {#each new Set([...own, ...(c.command ? [c.command] : [])]) as id}<option value={id}>{id}</option>{/each}
      </select>
    </label>
    {#if own.length === 0}<p class="hint">{t.cardCommandNone}</p>{/if}
  {:else if c.type === "climate" || c.type === "cover"}
    <label class="check"><input type="checkbox" checked={!!c.detail} onchange={(ev) => onpatch({ detail: ev.currentTarget.checked })} />{c.type === "climate" ? t.climateDetail : t.coverDetail}</label>
    {#if c.type === "cover"}
      <label>{t.coverPresets}<input value={(c.presets ?? [20, 50, 100]).join(", ")} placeholder="20, 50, 100" onchange={(ev) => onpatch({ presets: parsePresets(ev.currentTarget.value) })} /></label>
    {/if}
  {:else if c.type === "person"}
    <label class="check"><input type="checkbox" checked={!!c.distance} onchange={(ev) => onpatch({ distance: ev.currentTarget.checked })} />{t.personDistance}</label>
  {:else if c.type === "sensor"}
    <label>{t.sensorHours}<input type="number" min="1" max="168" value={c.hours} onchange={(ev) => onpatch({ hours: ev.currentTarget.valueAsNumber || 24 })} /></label>
  {:else if c.type === "camera" || c.type === "printer"}
    <label>{t.cameraInterval}<input type="number" min="5" max="300" value={c.interval} onchange={(ev) => onpatch({ interval: ev.currentTarget.valueAsNumber || 10 })} /></label>
    <label>{t.cameraRotate}
      <select value={c.rotate ?? 0} onchange={(ev) => onpatch({ rotate: Number(ev.currentTarget.value) })}>
        {#each [0, 90, 180, 270] as deg}<option value={deg}>{t.cameraRotations[deg]}</option>{/each}
      </select>
    </label>
    {#if c.type === "camera"}
    <label>{t.cameraCrop}
      <input type="range" min="-50" max="50" value={c.crop ?? 0} oninput={(ev) => onpatch({ crop: ev.currentTarget.valueAsNumber })} />
      <span class="ends"><span>{t.cameraCropStart}</span><span>{t.cameraCropEnd}</span></span>
    </label>
    {/if}
  {/if}
</section>

<style>
  .detail {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    box-sizing: border-box;
    margin-bottom: var(--space-3);
    padding: var(--space-3);
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: 10px;
  }
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }
  .fields label {
    flex: 1 1 120px;
    min-width: 0;
  }
  .detail :is(input, select) {
    font-weight: 400;
  }
  .ends {
    display: flex;
    justify-content: space-between;
    color: var(--muted);
    font-size: var(--font-sm);
    font-weight: 400;
  }
  .swap {
    margin-top: var(--space-2);
  }
  .mini {
    display: grid;
    place-items: center;
    padding: 0;
    width: 32px;
    height: 32px;
  }
</style>
