<script lang="ts">
  // Main window: sidebar + one page. Display only: all logic runs in Rust (src-tauri/src/app/).
  // The window is created on demand, so every state is loaded here on mount and kept fresh by events.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import "#lib/theme.css";
  import "#lib/base.css";
  import CommandsPage from "#lib/CommandsPage.svelte";
  import ConnectionPage from "#lib/ConnectionPage.svelte";
  import GeneralPage from "#lib/GeneralPage.svelte";
  import HotkeysPage from "#lib/HotkeysPage.svelte";
  import InfoPage from "#lib/InfoPage.svelte";
  import Nav from "#lib/Nav.svelte";
  import NotificationsPage from "#lib/NotificationsPage.svelte";
  import Overview from "#lib/Overview.svelte";
  import SearchPage from "#lib/SearchPage.svelte";
  import SensorsPage from "#lib/SensorsPage.svelte";
  import TrayPage from "#lib/TrayPage.svelte";
    import type { Info, NotificationEntry, PageId, Sensors, Status } from "#lib/types.ts";

  let info = $state<Info | null>(null);
  let page = $state<PageId>("overview");
  let sensors = $state<Sensors | null>(null);
  let notifications = $state<NotificationEntry[]>([]);

  const loadInfo = () => invoke<Info>("get_status").then((i) => (info = i));

  onMount(() => {
    loadInfo().then((i) => (page = i.configured ? "overview" : "connection"));
    invoke<Sensors | null>("get_sensors").then((s) => (sensors = s));
    invoke<NotificationEntry[]>("get_notifications").then((n) => (notifications = n));
    const unlisten = [
      listen<Status>("status-changed", (e) => info && (info.status = e.payload)),
      listen<Sensors>("sensors-updated", (e) => (sensors = e.payload)),
      listen<NotificationEntry>("notification-added", (e) => (notifications = [e.payload, ...notifications].slice(0, 50))),
    ];
    return () => unlisten.forEach((u) => u.then((f) => f()));
  });
</script>

{#if info}
  <div class="shell">
    <Nav {page} onselect={(p) => (page = p)} />
    <main>
      {#if page === "overview"}
        <Overview {info} {sensors} {notifications} onselect={(p) => (page = p)} />
      {:else if page === "notifications"}
        <NotificationsPage {notifications} style={info.notification_style} allowExternalImages={info.allow_external_images} />
      {:else if page === "sensors"}
        <SensorsPage {sensors} deviceName={info.device_name} />
      {:else if page === "commands"}
        <CommandsPage deviceName={info.device_name} />
      {:else if page === "hotkeys"}
        <HotkeysPage />
      {:else if page === "connection"}
        <ConnectionPage {info} onconnected={loadInfo} />
      {:else if page === "tray"}
        <TrayPage {info} />
      {:else if page === "search"}
        <SearchPage />
      {:else if page === "general"}
        <GeneralPage {info} />
      {:else}
        <InfoPage />
      {/if}
    </main>
  </div>
{/if}

<style>
  .shell {
    display: grid;
    grid-template-columns: 216px 1fr;
    height: 100vh;
  }
  main {
    overflow-y: auto;
    padding: var(--space-6);
  }
</style>
