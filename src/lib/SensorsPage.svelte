<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { mdiAccountClock, mdiBattery, mdiChip, mdiLanConnect } from "@mdi/js";
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import MediaPlayerYaml from "./MediaPlayerYaml.svelte";
  import { t } from "./i18n";
  import type { SensorEntry, SensorTargets, SensorValue, Sensors } from "./types";

  let { sensors, deviceName }: { sensors: Sensors | null; deviceName: string } = $props();

  let entries = $state<SensorEntry[]>([]);
  let error = $state("");
  let targets = $state<SensorTargets | null>(null);

  // Group order and icons; the entries arrive in this order from Rust.
  const groups = [
    { id: "system", icon: mdiChip },
    { id: "power", icon: mdiBattery },
    { id: "network", icon: mdiLanConnect },
    { id: "home_office", icon: mdiAccountClock },
  ];

  const values = $derived(new Map((sensors?.sensors ?? []).map((s) => [s.unique_id, s])));

  async function load() {
    try {
      entries = await invoke<SensorEntry[]>("get_sensor_config");
    } catch (e) {
      error = String(e);
    }
  }

  // Rust saves the switch and wakes the sensor loop; the value arrives with the next "sensors-updated".
  async function toggle(e: SensorEntry) {
    error = "";
    try {
      await invoke("set_sensor_enabled", { id: e.id, enabled: e.enabled });
    } catch (err) {
      error = String(err);
    }
  }

  // Rust checks the choice against the same list and wakes the sensor loop.
  async function pick(kind: "disk" | "network", choice: string) {
    error = "";
    try {
      await invoke("set_sensor_target", { kind, choice });
    } catch (err) {
      error = String(err);
    }
  }

  function show(s: SensorValue | undefined): string {
    if (!s || s.state === null) return "–";
    if (typeof s.state === "boolean") return s.state ? t.yes : t.no;
    if (s.device_class === "timestamp") return new Date(s.state).toLocaleString();
    return `${s.state}${s.unit_of_measurement ? " " + s.unit_of_measurement : ""}`;
  }

  function note(e: SensorEntry): string {
    if (e.available) return "";
    return e.id.startsWith("battery_") ? t.noBatteryFound : t.sensorNotAvailable;
  }

  onMount(() => {
    load();
    invoke<SensorTargets>("get_sensor_targets").then((x) => (targets = x));
  });
</script>

<h1>{t.sensors}</h1>
<p class="hint">{t.sensorsHint}</p>
{#if error}<p class="error-text" role="alert">{error}</p>{/if}
{#each groups as g}
  <section class="card">
    <h3><Icon path={g.icon} /> {t.sensorGroups[g.id]}</h3>
    {#each entries.filter((e) => e.group === g.id) as e}
      <label class="check row">
        <span>
          <input
            type="checkbox"
            role="switch"
            bind:checked={e.enabled}
            disabled={!e.available && !e.enabled}
            onchange={() => toggle(e)}
          />
          {t.sensorNames[e.id]}
        </span>
        <small class="value">{e.enabled ? (note(e) || show(values.get(e.id))) : note(e)}</small>
      </label>
      {#if targets && e.id === "disk_usage"}
        <label class="pick">
          {t.diskSelect}
          <select bind:value={targets.disk_mount} onchange={() => pick("disk", targets!.disk_mount)}>
            <option value="">{t.diskSystem}</option>
            {#each targets.mounts as m}<option value={m}>{m}</option>{/each}
          </select>
        </label>
      {/if}
      {#if targets && e.id === "network_sent"}
        <label class="pick">
          {t.netSelect}
          <select bind:value={targets.network_interface} onchange={() => pick("network", targets!.network_interface)}>
            <option value="">{t.netAll}</option>
            {#each targets.interfaces as n}<option value={n}>{n}</option>{/each}
          </select>
        </label>
      {/if}
      {#if e.id === "now_playing"}<MediaPlayerYaml {deviceName} />{/if}
    {/each}
  </section>
{/each}
<p class="hint">{t.sensorsPrivacy}</p>

<style>
  h3 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-2);
  }
  .row {
    justify-content: space-between;
  }
  .pick {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0 0 var(--space-2) var(--space-5, 1.5rem);
    font-size: var(--font-sm);
  }
  .value {
    color: var(--muted);
    font-size: var(--font-sm);
  }
</style>
