<script lang="ts">
  // More drives, more network adapters and "is this program running" sensors. Rust validates and saves.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiPlaylistPlus } from "@mdi/js";
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import type { ExtraConfig, ExtraSensors } from "./types";

  let { active = $bindable(false) }: { active: boolean } = $props();
  let config = $state<ExtraConfig | null>(null);
  let program = $state("");
  let error = $state("");

  // An unplugged drive is not in the system list any more but must stay visible to be removable.
  const all = (listed: string[], chosen: string[]) => [...new Set([...listed, ...chosen])];
  const kinds = $derived(
    config
      ? ([
          { key: "disks", label: t.extraDisks, names: all(config.mounts, config.chosen.disks) },
          { key: "interfaces", label: t.extraInterfaces, names: all(config.interfaces, config.chosen.interfaces) },
        ] as const)
      : [],
  );

  function count(c: ExtraSensors) {
    active = c.disks.length + c.interfaces.length + c.processes.length > 0;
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

  function toggle(key: "disks" | "interfaces", name: string, on: boolean) {
    const rest = config!.chosen[key].filter((n) => n !== name);
    return save({ ...config!.chosen, [key]: on ? [...rest, name] : rest });
  }

  async function add() {
    const name = program.trim();
    if (name && (await save({ ...config!.chosen, processes: [...config!.chosen.processes, name] }))) program = "";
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

<section class="card">
  <h3><Icon path={mdiPlaylistPlus} /> {t.extraSensors}</h3>
  <small>{t.extraHint}</small>
  {#if config}
    {#each kinds as k (k.key)}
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
            {name}
          </label>
        {/each}
      </fieldset>
    {/each}
    <fieldset>
      <legend>{t.extraPrograms}</legend>
      {#each config.chosen.processes as name (name)}
        <div class="program">
          <span>{name}</span>
          <button
            type="button"
            class="secondary"
            aria-label={`${t.scriptRemove}: ${name}`}
            onclick={() => save({ ...config!.chosen, processes: config!.chosen.processes.filter((n) => n !== name) })}
          >{t.scriptRemove}</button>
        </div>
      {/each}
      <form
        class="program"
        onsubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <input type="text" list="running-programs" bind:value={program} aria-label={t.extraPrograms} placeholder={t.extraProgramPlaceholder} autocomplete="off" />
        <button type="submit" disabled={!program.trim()}>{t.extraAdd}</button>
      </form>
      <datalist id="running-programs">
        {#each config.programs as p}<option value={p}></option>{/each}
      </datalist>
    </fieldset>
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
    gap: var(--space-2);
  }
  .program span,
  .program input {
    flex: 1;
  }
</style>
