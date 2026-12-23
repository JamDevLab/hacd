<script lang="ts">
  // Main window: sidebar + one page. Display only: all logic runs in Rust (src-tauri/src/app/).
  // The window is created on demand, so every state is loaded here on mount and kept fresh by events.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "#lib/events.ts";
  import { onMount } from "svelte";
  import "#lib/theme.css";
  import "#lib/base.css";
  import CommandsPage from "#lib/CommandsPage.svelte";
  import ConnectionPage from "#lib/ConnectionPage.svelte";
  import DashboardPage from "#lib/DashboardPage.svelte";
  import GeneralPage from "#lib/GeneralPage.svelte";
  import HotkeysPage from "#lib/HotkeysPage.svelte";
  import InfoPage from "#lib/InfoPage.svelte";
  import Nav from "#lib/Nav.svelte";
  import NotificationsPage from "#lib/NotificationsPage.svelte";
  import Onboarding from "#lib/Onboarding.svelte";
  import Overview from "#lib/Overview.svelte";
  import QuickPanelPage from "#lib/QuickPanelPage.svelte";
  import SearchPage from "#lib/SearchPage.svelte";
  import SensorsPage from "#lib/SensorsPage.svelte";
  import TrayPage from "#lib/TrayPage.svelte";
  import UnsavedDialog from "#lib/UnsavedDialog.svelte";
  import type { Info, NotificationEntry, PageId, Sensors, Status } from "#lib/types.ts";

  let info = $state<Info | null>(null);
  let page = $state<PageId>("overview");
  let sensors = $state<Sensors | null>(null);
  // On a new install (a saved address means the app was connected before) and after "Reset all settings".
  let onboarding = $state(false);
  const ONBOARDED = "hacd-onboarded";

  async function finishOnboarding(p: PageId) {
    if (info?.setup_again) await invoke("finish_setup").catch(console.error);
    localStorage.setItem(ONBOARDED, "1");
    go(p).finally(() => (onboarding = false));
  }
  let notifications = $state<NotificationEntry[]>([]);

  // Mirrors the saved language into localStorage; a change (or first start) reloads once so all texts switch.
  function syncLanguage(i: Info) {
    const stored = localStorage.getItem("hacd-lang") ?? "auto";
    if (stored === i.language) return;
    if (i.language === "auto") localStorage.removeItem("hacd-lang");
    else localStorage.setItem("hacd-lang", i.language);
    location.reload();
  }

  const loadInfo = () => invoke<Info>("get_status").then((i) => (syncLanguage(i), (info = i)));

  // Pages read `info` once when they open, so refresh it first or a page shows what it showed before the last change.
  const go = (p: PageId) => loadInfo().finally(() => (page = p));

  let unsaved: UnsavedDialog;
  /** Page change by the user: asks first if the current page has unsaved changes. */
  const select = (p: PageId) => (p === page ? void go(p) : unsaved.leave(() => void go(p)));

  onMount(() => {
    loadInfo().then((i) => {
      page = i.configured ? "overview" : "connection";
      onboarding = i.setup_again || (!i.configured && !i.ha_url && !localStorage.getItem(ONBOARDED));
    });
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

<UnsavedDialog bind:this={unsaved} />
{#if info && onboarding}
  <Onboarding {info} onconnected={loadInfo} onfinish={finishOnboarding} />
{:else if info}
  <div class="shell">
    <Nav {page} onselect={select} />
    <main>
      {#if page === "overview"}
        <Overview {info} {sensors} {notifications} onselect={select} />
      {:else if page === "notifications"}
        <NotificationsPage {notifications} style={info.notification_style} allowExternalImages={info.allow_external_images} sound={info.notification_sound} />
      {:else if page === "sensors"}
        <SensorsPage {sensors} deviceName={info.device_name} />
      {:else if page === "commands"}
        <CommandsPage deviceName={info.device_name} />
      {:else if page === "hotkeys"}
        <HotkeysPage />
      {:else if page === "connection"}
        <ConnectionPage {info} onconnected={loadInfo} />
      {:else if page === "quickpanel"}
        <QuickPanelPage />
      {:else if page === "tray"}
        <TrayPage {info} />
      {:else if page === "dashboard"}
        <DashboardPage {info} />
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
