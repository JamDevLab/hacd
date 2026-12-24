<script lang="ts">
  // Optional second address of the same Home Assistant (Rust switches between the two).
  import { invoke } from "@tauri-apps/api/core";
  import Help from "./Help.svelte";
  import { insecureUrl } from "./insecureUrl";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let { info, onsaved }: { info: Info; onsaved: () => void } = $props();

  /* svelte-ignore state_referenced_locally */
  let url = $state(info.ha_url_second);
  let error = $state("");
  const changed = $derived(url.trim() !== info.ha_url_second);

  async function save(event: Event) {
    event.preventDefault();
    error = "";
    try {
      await invoke("set_second_url", { url });
      onsaved();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<section class="card" aria-label={t.secondUrl}>
  <div class="with-help">
    <h2>{t.secondUrl}</h2>
    <Help text={t.secondUrlHelp} about={t.secondUrl} />
  </div>
  <form onsubmit={save}>
    <label>
      {t.haUrl}
      <input bind:value={url} type="url" placeholder="https://ha.example.org" />
      <small>{t.secondUrlSame}</small>
    </label>
    {#if insecureUrl(url)}<p class="warn" role="note">{t.httpWarning}</p>{/if}
    {#if info.ha_url_second && info.active_url}<small role="status">{t.addressInUse(info.active_url)}</small>{/if}
    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
    <div><button type="submit" disabled={!changed}>{t.save}</button></div>
  </form>
</section>

<style>
  form {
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
