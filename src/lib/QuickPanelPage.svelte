<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import PanelCard from "./PanelCard.svelte";
  import PersonMapCard from "./PersonMapCard.svelte";
  import PopupStyleCard from "./PopupStyleCard.svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let keepWeb = $state(true);
  let keepLight = $state(false);
  let enabled = $state(true);
  let light = $state(false);
  let error = $state("");
  const setKeep = (e: Event) => {
    const keep = (e.currentTarget as HTMLInputElement).checked;
    if (light) keepLight = keep;
    else keepWeb = keep;
    invoke("set_flyout_keep_loaded", { keep }).catch((e) => (error = String(e)));
  };
  onMount(() => {
    invoke<Info>("get_status").then((i) => {
      keepWeb = i.flyout_keep_loaded;
      keepLight = i.flyout_light_keep_loaded;
      enabled = i.flyout_enabled;
      light = i.flyout_light;
    });
  });

  let editing = $state(false);
</script>

<h1>{t.quickPanel}</h1>
<!-- The editor needs the whole width; its preview fits next to the settings. -->
<div class={editing ? "columns" : "flow"}>
  {#if enabled}<PanelCard bind:editing />{/if}
  <section class="card">
    <div class="with-help">
      <label class="check">
        <input type="checkbox" bind:checked={enabled} onchange={() => invoke("set_flyout_enabled", { on: enabled }).catch((e) => (error = String(e)))} />
        {t.flyoutEnabled}
      </label>
      <Help text={t.flyoutEnabledHint} about={t.flyoutEnabled} />
    </div>
    <div class="with-help">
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
      <Help text={t.flyoutLightHint} about={t.flyoutLight} />
    </div>
    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
  </section>
  {#if enabled}
    <PersonMapCard />
    <!-- The light panel always opens at the tray icon. -->
    <PopupStyleCard popup="flyout" canMove={!light}>
      <div class="with-help">
        <label class="check">
          <input type="checkbox" checked={light ? keepLight : keepWeb} onchange={setKeep} />
          {t.flyoutKeepLoaded}
        </label>
        <Help text={light ? t.flyoutLightKeepLoadedHint : t.flyoutKeepLoadedHint} about={t.flyoutKeepLoaded} />
      </div>
    </PopupStyleCard>
  {/if}
</div>
