<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import PanelCard from "./PanelCard.svelte";
  import PersonMapCard from "./PersonMapCard.svelte";
  import PopupStyleCard from "./PopupStyleCard.svelte";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let keepLoaded = $state(true);
  let enabled = $state(true);
  let light = $state(false);
  let error = $state("");
  onMount(() => {
    invoke<Info>("get_status").then((i) => {
      keepLoaded = i.flyout_keep_loaded;
      enabled = i.flyout_enabled;
      light = i.flyout_light;
    });
  });
</script>

<h1>{t.quickPanel}</h1>
<section class="card">
  <label class="check">
    <input type="checkbox" bind:checked={enabled} onchange={() => invoke("set_flyout_enabled", { on: enabled }).catch((e) => (error = String(e)))} />
    {t.flyoutEnabled}
  </label>
  <small>{t.flyoutEnabledHint}</small>
  <label class="check">
    <input
      type="checkbox"
      bind:checked={light}
      disabled={!enabled}
      onchange={() =>
        invoke("set_flyout_light", { on: light }).catch((e) => {
          error = String(e);
          light = false;
        })}
    />
    {t.flyoutLight}
  </label>
  <small>{t.flyoutLightHint}</small>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>
{#if enabled}
<PanelCard />
<!-- The light panel has no map, is not kept loaded and always sits next to the tray icon. -->
{#if !light}
<PersonMapCard />
<PopupStyleCard popup="flyout">
  <label class="check">
    <input type="checkbox" bind:checked={keepLoaded} onchange={() => invoke("set_flyout_keep_loaded", { keep: keepLoaded }).catch((e) => (error = String(e)))} />
    {t.flyoutKeepLoaded}
  </label>
  <small>{t.flyoutKeepLoadedHint}</small>
</PopupStyleCard>
{/if}
{/if}
