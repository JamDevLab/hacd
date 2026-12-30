<script lang="ts">
  // Optional second address of the same Home Assistant (Rust switches between the two).
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import Help from "./Help.svelte";
  import { insecureUrl } from "./insecureUrl";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let { info, onsaved }: { info: Info; onsaved: () => void } = $props();

  /* svelte-ignore state_referenced_locally */
  let url = $state(info.ha_url_second);
  let error = $state("");
  // Home Wi-Fi names: the same setting as on the Sensors page.
  let location = $state<[boolean, string[]]>([false, []]);
  let wifi = $state("");
  const guarded = $derived(!!url.trim() && insecureUrl(info.ha_url));
  const wifiChanged = $derived(wifi !== location[1].join(", "));
  const changed = $derived(url.trim() !== info.ha_url_second || (guarded && wifiChanged));

  onMount(async () => {
    location = await invoke<[boolean, string[]]>("get_location_config");
    wifi = location[1].join(", ");
  });

  async function save(event: Event) {
    event.preventDefault();
    error = "";
    try {
      if (guarded && wifiChanged) {
        const homeWifi = wifi.split(",").map((name) => name.trim()).filter(Boolean);
        await invoke("set_location_config", { enabled: location[0], homeWifi });
        location = [location[0], homeWifi];
        wifi = homeWifi.join(", ");
      }
      await invoke("set_second_url", { url });
      onsaved();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<details class="card">
  <summary>
    {t.secondUrl}
    {#if info.ha_url_second && info.active_url}<small role="status">{t.addressInUse(info.active_url)}</small>{/if}
  </summary>
  <form onsubmit={save}>
    <div class="with-help">
      <small>{t.secondUrlSame}</small>
      <Help text={t.secondUrlHelp} about={t.secondUrl} />
    </div>
    <label>
      {t.haUrl}
      <input bind:value={url} type="url" placeholder="https://ha.example.org" />
    </label>
    {#if insecureUrl(url)}<p class="warn" role="note">{t.httpWarning}</p>{/if}
    {#if guarded}
      <label>
        {t.homeWifi}
        <input bind:value={wifi} type="text" autocomplete="off" />
        <small>{t.homeWifiGuard}</small>
      </label>
    {/if}
    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
    <div><button type="submit" disabled={!changed}>{t.save}</button></div>
  </form>
</details>

<style>
  summary small {
    margin-left: var(--space-2);
    font-weight: 400;
  }
  form {
    margin-top: var(--space-3);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 480px;
  }
  p {
    margin: 0;
  }
  .warn {
    color: var(--warn);
  }
</style>
