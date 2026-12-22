<script lang="ts">
  // Second to last step of the first start: which functions should be on. Writes the same settings as the pages.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { Info, SensorEntry } from "./types";

  let { info, ondone }: { info: Info; ondone: () => void } = $props();

  const SENSORS = {
    load: ["cpu_usage", "memory_usage", "disk_usage", "cpu_temperature", "gpu_temperature", "gpu_load"],
    battery: ["battery_level", "battery_charging"],
    presence: ["user_active", "idle_time", "session_locked"],
    meeting: ["camera_in_use", "microphone_in_use"],
  };
  const COMMANDS = {
    power: ["lock", "sleep", "shutdown", "restart"],
    media: ["volume", "mute", "unmute", "media", "sound"],
  };
  type SensorKey = keyof typeof SENSORS;
  type CommandKey = keyof typeof COMMANDS;

  /* svelte-ignore state_referenced_locally */
  let panel = $state(info.flyout_enabled);
  /* svelte-ignore state_referenced_locally */
  let dashboard = $state(info.dashboard_enabled);
  let sensors = $state<Record<SensorKey, boolean>>({ load: false, battery: false, presence: false, meeting: false });
  let commands = $state<Record<CommandKey, boolean>>({ power: false, media: false });
  // What the boxes showed at first: a group nobody touched keeps its single settings.
  let shown = { sensors: $state.snapshot(sensors), commands: $state.snapshot(commands) };
  let loaded = $state(false);
  let list = $state<SensorEntry[]>([]);
  let busy = $state(false);
  let error = $state("");

  const usable = (key: SensorKey) => list.filter((s) => s.available && SENSORS[key].includes(s.id));
  const sensorKeys = $derived((Object.keys(SENSORS) as SensorKey[]).filter((k) => usable(k).length > 0));

  onMount(async () => {
    try {
      list = await invoke<SensorEntry[]>("get_sensor_config");
      const { enabled } = await invoke<{ enabled: Record<string, boolean> }>("get_commands_config");
      for (const key of Object.keys(SENSORS) as SensorKey[]) sensors[key] = usable(key).some((s) => s.enabled);
      for (const key of Object.keys(COMMANDS) as CommandKey[]) commands[key] = COMMANDS[key].some((c) => enabled[c]);
      shown = { sensors: $state.snapshot(sensors), commands: $state.snapshot(commands) };
      loaded = true;
    } catch (e) {
      error = String(e);
    }
  });

  async function apply() {
    busy = true;
    error = "";
    try {
      if (panel !== info.flyout_enabled) await invoke("set_flyout_enabled", { on: panel });
      if (dashboard !== info.dashboard_enabled) {
        const config = await invoke<Record<string, unknown>>("get_dashboard_config");
        await invoke("set_dashboard_config", { config: { ...config, enabled: dashboard } });
      }
      for (const key of sensorKeys.filter((k) => sensors[k] !== shown.sensors[k]))
        for (const s of usable(key)) await invoke("set_sensor_enabled", { id: s.id, enabled: sensors[key] });
      const changed = (Object.keys(COMMANDS) as CommandKey[]).filter((k) => commands[k] !== shown.commands[k]);
      if (changed.length) {
        const { enabled } = await invoke<{ enabled: Record<string, boolean> }>("get_commands_config");
        for (const key of changed) for (const c of COMMANDS[key]) enabled[c] = commands[key];
        await invoke("set_enabled_commands", { enabled });
      }
      ondone();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<h1>{t.featuresTitle}</h1>
<p>{t.featuresIntro}</p>
<section class="card">
  <strong>{t.featuresShow}</strong>
  <label class="check"><input type="checkbox" bind:checked={panel} />{t.featuresPanel}</label>
  <label class="check"><input type="checkbox" bind:checked={dashboard} />{t.featuresDashboard}</label>
</section>
<section class="card">
  <strong>{t.featuresSend}</strong>
  {#each sensorKeys as key}
    <label class="check"><input type="checkbox" bind:checked={sensors[key]} />{t.featureSensors[key]}</label>
  {/each}
</section>
<section class="card">
  <strong>{t.featuresAllow}</strong>
  {#each Object.keys(COMMANDS) as key}
    <label class="check"><input type="checkbox" bind:checked={commands[key as CommandKey]} />{t.featureCommands[key as CommandKey]}</label>
  {/each}
  <p class="hint">{t.featuresAllowHint}</p>
</section>
{#if error}<p class="error-text" role="alert">{error}</p>{/if}
<button type="button" onclick={apply} disabled={busy || !loaded}>{t.featuresNext}</button>

<style>
  .check {
    flex-wrap: nowrap;
  }
</style>
