<script lang="ts">
  // More drives, more network adapters and sensors for programs, services, windows and Bluetooth devices. Rust validates and saves.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiPlaylistPlus } from "@mdi/js";
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import { targetSlug } from "./sensorId";
  import { sensorText } from "./sensorValue";
  import type { ExtraConfig, ExtraSensors, SensorValue } from "./types";

  let { values, active = $bindable(false) }: { values: Map<string, SensorValue>; active: boolean } = $props();
  let config = $state<ExtraConfig | null>(null);
  let drafts = $state({ processes: "", services: "", windows: "", titles: "" });
  let error = $state("");

  // An unplugged drive is not in the system list any more but must stay visible to be removable.
  const all = (listed: string[], chosen: string[]) => [...new Set([...listed, ...chosen])];
  const kinds = $derived(
    config
      ? ([
          { key: "disks", label: t.extraDisks, names: all(config.mounts, config.chosen.disks) },
          { key: "interfaces", label: t.extraInterfaces, names: all(config.interfaces, config.chosen.interfaces) },
          { key: "bluetooth", label: t.extraBluetooth, names: all(config.bluetooth, config.chosen.bluetooth) },
        ] as const)
      : [],
  );

  const PREFIX = { disks: "disk_usage", processes: "process", services: "service", windows: "window", bluetooth: "bluetooth", titles: "title" };
  type Named = "processes" | "services" | "windows" | "titles";
  function valueOf(key: keyof ExtraSensors, name: string): string {
    const get = (prefix: string) => sensorText(values.get(`${prefix}_${targetSlug(name)}`));
    return key === "interfaces" ? `↓ ${get("network_received")} · ↑ ${get("network_sent")}` : get(PREFIX[key]);
  }

  function count(c: ExtraSensors) {
    active = Object.values(c).some((names) => names.length > 0);
  }

  async function save(chosen: ExtraSensors) {
    error = "";
    try {
      await invoke("set_extra_sensors", { chosen });
      config!.chosen = chosen;
      count(chosen);
      return true;
    } catch (e) {
      error = String(e);
      return false;
    }
  }

  function toggle(key: "disks" | "interfaces" | "bluetooth", name: string, on: boolean) {
    const rest = config!.chosen[key].filter((n) => n !== name);
    return save({ ...config!.chosen, [key]: on ? [...rest, name] : rest });
  }

  async function add(key: Named) {
    const name = drafts[key].trim();
    if (name && (await save({ ...config!.chosen, [key]: [...config!.chosen[key], name] }))) drafts[key] = "";
  }

  onMount(() => {
    invoke<ExtraConfig>("get_extra_sensors").then(
      (c) => {
        config = c;
        count(c.chosen);
      },
      (e) => (error = String(e)),
    );
  });
</script>

{#snippet named(key: Named, label: string, placeholder: string, hint = "")}
  <fieldset>
    <legend>{label}</legend>
    {#if hint}<small>{hint}</small>{/if}
    {#each config!.chosen[key] as name (name)}
      <div class="program">
        <span>{name}</span>
        <small>{valueOf(key, name)}</small>
        <button
          type="button"
          class="secondary"
          aria-label={`${t.scriptRemove}: ${name}`}
          onclick={() => save({ ...config!.chosen, [key]: config!.chosen[key].filter((n) => n !== name) })}
        >{t.scriptRemove}</button>
      </div>
    {/each}
    <form
      class="program"
      onsubmit={(e) => {
        e.preventDefault();
        add(key);
      }}
    >
      <input type="text" list={key === "processes" || key === "windows" ? "running-programs" : undefined} bind:value={drafts[key]} aria-label={label} {placeholder} autocomplete="off" />
      <button type="submit" disabled={!drafts[key].trim()}>{t.extraAdd}</button>
    </form>
  </fieldset>
{/snippet}

<section class="card">
  <h3><Icon path={mdiPlaylistPlus} /> {t.extraSensors}</h3>
  <small>{t.extraHint}</small>
  {#if config}
    {#each kinds.filter((k) => k.names.length) as k (k.key)}
      <fieldset>
        <legend>{k.label}</legend>
        {#each k.names as name (name)}
          <label class="check">
            <input
              type="checkbox"
              checked={config.chosen[k.key].includes(name)}
              onchange={async (e) => {
                const box = e.currentTarget;
                if (!(await toggle(k.key, name, box.checked))) box.checked = !box.checked;
              }}
            />
            <span>{name}</span>
            {#if config.chosen[k.key].includes(name)}<small>{valueOf(k.key, name)}</small>{/if}
          </label>
        {/each}
      </fieldset>
    {/each}
    {@render named("processes", t.extraPrograms, t.extraProgramPlaceholder)}
    {#if config.has_windows}
      {@render named("windows", t.extraWindows, t.extraProgramPlaceholder)}
      {@render named("titles", t.extraTitles, t.extraTitlePlaceholder, t.extraTitleHint)}
    {/if}
    {#if config.has_services}{@render named("services", t.extraServices, t.extraServicePlaceholder)}{/if}
    <datalist id="running-programs">
      {#each config.programs as p}<option value={p}></option>{/each}
    </datalist>
  {/if}
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<style>
  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-2);
  }
  fieldset {
    margin: var(--space-3) 0 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0;
    font-weight: 600;
  }
  .program {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-top: var(--space-2);
  }
  span,
  .program input {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
