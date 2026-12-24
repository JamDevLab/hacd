<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "./i18n";
  import type { NotificationEntry, NotificationStyle } from "./types";

  let {
    notifications,
    style,
    allowExternalImages,
    sound,
  }: {
    notifications: NotificationEntry[];
    style: NotificationStyle;
    allowExternalImages: boolean;
    sound: string;
  } = $props();
  // svelte-ignore state_referenced_locally (initial value only; the select owns it afterwards)
  let selected = $state(style);
  // svelte-ignore state_referenced_locally
  let external = $state(allowExternalImages);
  let error = $state("");
  // svelte-ignore state_referenced_locally
  let kind = $state(sound.startsWith("file:") ? "file" : sound.trim() || "default");
  let names = $state<string[]>([]);
  invoke<string[]>("get_sound_names").then((n) => (names = n));
  // svelte-ignore state_referenced_locally
  let path = $state(sound.startsWith("file:") ? sound.slice(5).trim() : "");

  function saveSound() {
    error = "";
    const value = kind === "file" ? `file:${path.trim()}` : kind;
    invoke("set_notification_sound", { sound: value }).catch((e) => (error = String(e)));
  }

  function testSound() {
    error = "";
    invoke("test_notification_sound").catch((e) => (error = String(e)));
  }
  const stopSound = () => invoke("stop_sound").catch((e) => (error = String(e)));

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

<div class="columns">
  <section class="card">
    <label>
      {t.notificationStyle}
      <select bind:value={selected} onchange={save}>
        <option value="system">{t.notificationStyleSystem}</option>
        <option value="window">{t.notificationStyleWindow}</option>
      </select>
      <small>{t.notificationStyleHint}</small>
    </label>
    <label>
      {t.soundLabel}
      <select bind:value={kind} onchange={saveSound}>
        <option value="default">{t.soundDefault}</option>
        <option value="silent">{t.soundSilent}</option>
        {#each names as n}<option value={n}>{n}</option>{/each}
        <option value="file">{t.soundFile}</option>
      </select>
    </label>
    {#if kind !== "default" && kind !== "silent" && kind !== "file"}
      <div class="row">
        <button type="button" onclick={testSound}>{t.soundTest}</button>
        <button type="button" class="secondary" onclick={stopSound}>{t.soundStop}</button>
      </div>
    {/if}
    {#if kind === "file"}
      <div class="row">
        <input type="text" placeholder={t.soundPath} bind:value={path} onchange={saveSound} />
        <button type="button" onclick={testSound} disabled={!/\.(wav|mp3|ogg|flac)$/i.test(path.trim())}>{t.soundTest}</button>
        <button type="button" class="secondary" onclick={stopSound}>{t.soundStop}</button>
      </div>
      <small>{t.soundHint}</small>
    {/if}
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
</div>

<style>
  .row {
    display: flex;
    gap: var(--space-2);
    margin: var(--space-2) 0;
  }
  .row input {
    flex: 1;
  }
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
