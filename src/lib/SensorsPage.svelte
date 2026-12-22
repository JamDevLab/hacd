<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { mdiAccountClock, mdiBattery, mdiChip, mdiLanConnect } from "@mdi/js";
  import { onMount } from "svelte";
  import FilterBox from "./FilterBox.svelte";
  import { matches } from "./filter";
  import Icon from "./Icon.svelte";
  import LocationCard from "./LocationCard.svelte";
  import ExtraSensors from "./ExtraSensors.svelte";
  import ScriptSensors from "./ScriptSensors.svelte";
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

  let query = $state("");
  let onlyOn = $state(false);
  let locationOn = $state(false);
  let scriptsOn = $state(false);
  let extraOn = $state(false);
  const shown = $derived(entries.filter((e) => (!onlyOn || e.enabled) && matches(query, t.sensorNames[e.id], e.id, t.sensorGroups[e.group])));
  const locationShown = $derived((!onlyOn || locationOn) && matches(query, t.location, t.locationReport, "device_tracker"));
  const extraShown = $derived((!onlyOn || extraOn) && matches(query, t.extraSensors, t.extraDisks, t.extraInterfaces, t.extraPrograms));
  const scriptsShown = $derived((!onlyOn || scriptsOn) && matches(query, t.scriptSensors));
  const advancedShown = $derived(!onlyOn && matches(query, t.advanced, t.sensorInterval, t.sensorIntervalFast));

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

  let normal = $state(30);
  let fast = $state(5);

  function saveIntervals() {
    error = "";
    invoke("set_sensor_intervals", { normal, fast }).catch((e) => (error = String(e)));
  }

  onMount(() => {
    load();
    invoke<SensorTargets>("get_sensor_targets").then((x) => (targets = x));
    invoke<[number, number]>("get_sensor_intervals").then(([n, f]) => ([normal, fast] = [n, f]));
  });
</script>

<h1>{t.sensors}</h1>
<p class="hint">{t.sensorsHint}</p>
{#if error}<p class="error-text" role="alert">{error}</p>{/if}
<FilterBox
  bind:value={query}
  bind:onlyOn
  label={t.filterSensors}
  empty={entries.length > 0 && !shown.length && !locationShown && !extraShown && !scriptsShown && !advancedShown}
/>
{#each groups.filter((g) => shown.some((e) => e.group === g.id)) as g (g.id)}
  <section class="card">
    <h3><Icon path={g.icon} /> {t.sensorGroups[g.id]}</h3>
    {#each shown.filter((e) => e.group === g.id) as e (e.id)}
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
          {#if targets && e.id === "disk_usage"}
            <select class="inline" aria-label={t.diskSelect} bind:value={targets.disk_mount} onchange={() => pick("disk", targets!.disk_mount)}>
              <option value="">{t.diskSystem}</option>
              {#each targets.mounts as m}<option value={m}>{m}</option>{/each}
            </select>
          {/if}
          {#if targets && e.id === "network_sent"}
            <select class="inline" aria-label={t.netSelect} bind:value={targets.network_interface} onchange={() => pick("network", targets!.network_interface)}>
              <option value="">{t.netAll}</option>
              {#each targets.interfaces as n}<option value={n}>{n}</option>{/each}
            </select>
          {/if}
        </span>
        <small class="value">{e.enabled ? (note(e) || show(values.get(e.id))) : note(e)}</small>
      </label>
      {#if e.id === "now_playing"}<MediaPlayerYaml {deviceName} />{/if}
    {/each}
  </section>
{/each}
<!-- Hidden, not removed: unsaved input must survive a search. -->
<div hidden={!locationShown}><LocationCard bind:enabled={locationOn} /></div>
<div hidden={!extraShown}><ExtraSensors bind:active={extraOn} /></div>
<div hidden={!scriptsShown}><ScriptSensors bind:active={scriptsOn} /></div>
<details class="card" hidden={!advancedShown}>
  <summary>{t.advanced}</summary>
  <label>
    {t.sensorInterval}
    <input type="number" min="10" max="3600" bind:value={normal} onchange={saveIntervals} />
  </label>
  <label>
    {t.sensorIntervalFast}
    <input type="number" min="2" max="60" bind:value={fast} onchange={saveIntervals} />
  </label>
  <small>{t.sensorIntervalHint}</small>
</details>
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
  .inline {
    height: 28px;
    max-width: 16em;
    margin-left: var(--space-2);
    font-size: var(--font-sm);
  }
  .value {
    color: var(--muted);
    font-size: var(--font-sm);
  }
</style>
