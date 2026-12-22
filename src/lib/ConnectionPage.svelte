<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "./i18n";
  import type { Info } from "./types";

  let { info, onconnected }: { info: Info; onconnected: () => void } = $props();

  // Initial values only; the form is the source of truth while the page is open.
  /* svelte-ignore state_referenced_locally */
  let haUrl = $state(info.ha_url || "http://127.0.0.1:8123");
  let signIn = $state<"browser" | "token">("browser");
  let token = $state("");
  /* svelte-ignore state_referenced_locally */
  let deviceName = $state(info.device_name);
  let busy = $state(false);
  let searching = $state(false);
  let found = $state<{ name: string; url: string }[] | null>(null);
  async function search() {
    searching = true;
    try {
      found = await invoke<{ name: string; url: string }[]>("discover_ha");
    } catch {
      found = [];
    } finally {
      searching = false;
    }
  }
  let formError = $state("");
  let okMessage = $state("");
  // Plain http is fine on this machine; anywhere else the token travels unencrypted.
  let insecure = $derived.by(() => {
    try {
      const u = new URL(haUrl.trim());
      return u.protocol === "http:" && !["localhost", "127.0.0.1", "[::1]"].includes(u.hostname);
    } catch {
      return false;
    }
  });

  let confirming = $state(false);

  async function disconnect() {
    formError = "";
    try {
      await invoke("disconnect");
      confirming = false;
      onconnected();
    } catch (e) {
      formError = String(e);
    }
  }

  async function connect(event: Event) {
    event.preventDefault();
    busy = true;
    formError = "";
    okMessage = "";
    try {
      if (signIn === "browser") await invoke("login_with_browser", { haUrl, deviceName });
      else await invoke("connect", { haUrl, token, deviceName });
      token = ""; // stored in the OS keyring now, no need to keep it in the page
      okMessage = t.connectedOk;
      onconnected();
    } catch (e) {
      formError = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<h1>{t.connection}</h1>

{#if info.configured}
  <section class="card" aria-label={t.signIn}>
    <p>{t.signedInTo(info.ha_url, info.device_name)}</p>
    {#if confirming}
      <p>{t.disconnectConfirm}</p>
      <div class="row">
        <button type="button" onclick={disconnect}>{t.disconnectYes}</button>
        <button type="button" class="secondary" onclick={() => (confirming = false)}>{t.cancel}</button>
      </div>
    {:else}
      <button type="button" class="secondary" onclick={() => (confirming = true)}>{t.disconnect}</button>
    {/if}
  </section>
{/if}

<section class="card" aria-label={t.connection}>
  {#if info.configured}<h2>{t.reconnect}</h2>{/if}
  <form onsubmit={connect}>
    <label>
      {t.haUrl}
      <input bind:value={haUrl} type="url" required placeholder="http://homeassistant.local:8123" />
    </label>
    <div class="find">
      <button type="button" class="secondary" disabled={searching} onclick={search}>{searching ? t.searching : t.searchHa}</button>
      {#each found ?? [] as f}
        <button type="button" class="secondary" onclick={() => (haUrl = f.url)}>{f.name} · {f.url}</button>
      {/each}
      {#if found && found.length === 0}<small role="status">{t.searchNone}</small>{/if}
    </div>
    {#if insecure}<p class="warn" role="note">{t.httpWarning}</p>{/if}
    <label>
      {t.deviceName}
      <input bind:value={deviceName} required />
    </label>
    <fieldset disabled={busy}>
      <legend>{t.signIn}</legend>
      <div class="choice">
        <label><input type="radio" name="sign-in" value="browser" bind:group={signIn} /><span>{t.signInBrowser}</span></label>
        <label><input type="radio" name="sign-in" value="token" bind:group={signIn} /><span>{t.signInToken}</span></label>
      </div>
    </fieldset>
    {#if signIn === "browser"}
      <small role="status">{busy ? t.loginBrowserHint : t.loginBrowserInfo}</small>
    {:else}
      <label>
        {t.token}
        <input bind:value={token} type="password" required autocomplete="off" />
        <small>{t.tokenHint}</small>
      </label>
    {/if}
    <div class="row">
      <button type="submit" disabled={busy}>{busy ? t.connecting : signIn === "browser" ? t.loginBrowser : t.connect}</button>
    </div>
    {#if okMessage}<p class="ok-text" role="status">{okMessage}</p>{/if}
    {#if formError}<p class="error-text" role="alert">{formError}</p>{/if}
  </form>
</section>

<style>
  .row {
    display: flex;
    gap: var(--space-2);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 480px;
  }
  p {
    margin: 0 0 var(--space-1);
  }
  .ok-text {
    color: var(--ok);
  }
  .warn {
    color: var(--warn);
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: none;
  }
  legend {
    padding: 0;
    margin-bottom: var(--space-1);
    font-weight: 600;
  }
  .choice {
    display: inline-flex;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    overflow: hidden;
  }
  /* The radio stays in the page for keyboard and screen reader, only its circle is hidden. */
  .choice input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .choice span {
    padding: var(--space-2) var(--space-4);
    font-weight: 400;
    cursor: pointer;
  }
  .choice input:checked + span {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }
  .choice input:focus-visible + span {
    outline: 2px solid var(--fg);
    outline-offset: -4px;
  }
  .find {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
