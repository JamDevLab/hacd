<script lang="ts">
  // Switch and Wi-Fi names for the home/away state (device_tracker) of this PC.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiHomeMapMarker } from "@mdi/js";
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";

  let { enabled = $bindable(false) }: { enabled: boolean } = $props();
  let wifi = $state("");
  let error = $state("");

  function save() {
    error = "";
    invoke("set_location_config", { enabled, homeWifi: wifi.split(",") }).catch((e) => (error = String(e)));
  }

  onMount(() => {
    invoke<[boolean, string[]]>("get_location_config").then(([on, names]) => {
      enabled = on;
      wifi = names.join(", ");
    });
  });
</script>

<section class="card">
  <h3><Icon path={mdiHomeMapMarker} /> {t.location}</h3>
  <label class="check">
    <input type="checkbox" role="switch" bind:checked={enabled} onchange={save} />
    {t.locationReport}
  </label>
  <small>{t.locationHint}</small>
  {#if enabled}
    <label>
      {t.homeWifi}
      <input type="text" bind:value={wifi} onchange={save} autocomplete="off" />
    </label>
    <small>{t.homeWifiHint}</small>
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
</style>
