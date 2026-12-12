<script lang="ts">
  // Opt-in for the person card map: the tiles come from openstreetmap.org.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let enabled = $state(false);
  let distance = $state(true);
  let error = $state("");

  const save = () => invoke("set_person_map", { enabled, distance }).catch((e) => (error = String(e)));

  onMount(() => {
    invoke<Info>("get_status").then((i) => {
      enabled = i.person_map;
      distance = i.person_map_distance;
    });
  });
</script>

<section class="card" aria-labelledby="pmap">
  <h2 id="pmap">{t.personMap}</h2>
  <p class="hint">{t.personMapHint}</p>
  <label class="check">
    <input type="checkbox" bind:checked={enabled} onchange={save} />
    {t.personMapEnable}
  </label>
  <label class="check">
    <input type="checkbox" bind:checked={distance} disabled={!enabled} onchange={save} />
    {t.personMapDistance}
  </label>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
