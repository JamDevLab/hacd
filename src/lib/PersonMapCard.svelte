<script lang="ts">
  // Opt-in for the person card map: the tiles come from openstreetmap.org.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let enabled = $state(false);
  let error = $state("");

  const save = () => invoke("set_person_map", { enabled }).catch((e) => (error = String(e)));

  onMount(() => {
    invoke<Info>("get_status").then((i) => (enabled = i.person_map));
  });
</script>

<section class="card" aria-labelledby="pmap">
  <div class="with-help"><h2 id="pmap">{t.personMap}</h2><Help text={t.personMapHelp} about={t.personMap} /></div>
  <p class="hint">{t.personMapHint}</p>
  <label class="check">
    <input type="checkbox" bind:checked={enabled} onchange={save} />
    {t.personMapEnable}
  </label>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
