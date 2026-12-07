<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "./i18n";
  import type { NotificationEntry, NotificationStyle } from "./types";

  let {
    notifications,
    style,
    allowExternalImages,
  }: { notifications: NotificationEntry[]; style: NotificationStyle; allowExternalImages: boolean } = $props();
  // svelte-ignore state_referenced_locally (initial value only; the select owns it afterwards)
  let selected = $state(style);
  // svelte-ignore state_referenced_locally
  let external = $state(allowExternalImages);
  let error = $state("");

  // Saved immediately; applies to the next notification.
  function save() {
    error = "";
    invoke("set_notification_style", { style: selected }).catch((e) => (error = String(e)));
  }

  function saveExternal() {
    error = "";
    invoke("set_allow_external_images", { allow: external }).catch((e) => {
      error = String(e);
      external = !external;
    });
  }
</script>

<h1>{t.notifications}</h1>

<section class="card">
  <label>
    {t.notificationStyle}
    <select bind:value={selected} onchange={save}>
      <option value="system">{t.notificationStyleSystem}</option>
      <option value="window">{t.notificationStyleWindow}</option>
    </select>
    <small>{t.notificationStyleHint}</small>
  </label>
  <label class="check">
    <input type="checkbox" bind:checked={external} onchange={saveExternal} />
    {t.allowExternalImages}
  </label>
  <small>{t.allowExternalImagesHint}</small>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<section class="card" aria-labelledby="history">
  <h2 id="history">{t.history}</h2>
  <p class="hint">{t.historyHint}</p>
  {#if notifications.length === 0}
    <p>{t.noNotifications}</p>
  {:else}
    <ul>
      {#each notifications as n}
        <li>
          <div class="head">
            <strong>{n.title || t.appName}</strong>
            <small>{#if n.tag}{n.tag} · {/if}<time datetime={new Date(n.time * 1000).toISOString()}>{new Date(n.time * 1000).toLocaleString()}</time></small>
          </div>
          <div>{n.message}</div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    padding: var(--space-3) 0;
    border-top: 1px solid var(--border);
  }
  li:first-child {
    border-top: 0;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-4);
  }
</style>
