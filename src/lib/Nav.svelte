<script lang="ts">
  import { mdiBellOutline, mdiChartLine, mdiCogOutline, mdiConsoleLine, mdiDockWindow, mdiGestureTap, mdiInformationOutline, mdiKeyboardOutline, mdiLanConnect, mdiMagnify, mdiMonitorDashboard, mdiViewDashboardOutline } from "@mdi/js";
  import icon from "../../docs/icon.svg";
  import Icon from "./Icon.svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import type { PageId } from "./types";

  let { page, onselect }: { page: PageId; onselect: (p: PageId) => void } = $props();

  let version = $state("");
  onMount(() => void getVersion().then((v) => (version = v)));

  const groups = [
    { label: "", items: [{ id: "overview", label: t.navOverview, icon: mdiViewDashboardOutline }] },
    {
      label: t.navGroupControl,
      items: [
        { id: "hotkeys", label: t.navHotkeys, icon: mdiKeyboardOutline },
        { id: "commands", label: t.navCommands, icon: mdiConsoleLine },
      ],
    },
    {
      label: t.navGroupData,
      items: [
        { id: "sensors", label: t.navSensors, icon: mdiChartLine },
        { id: "notifications", label: t.navNotifications, icon: mdiBellOutline },
      ],
    },
    {
      label: t.navSettings,
      items: [
        { id: "connection", label: t.connection, icon: mdiLanConnect },
        { id: "tray", label: t.navTray, icon: mdiDockWindow },
        { id: "quickpanel", label: t.quickPanel, icon: mdiGestureTap },
        { id: "dashboard", label: t.dashboard, icon: mdiMonitorDashboard },
        { id: "search", label: t.navSearch, icon: mdiMagnify },
        { id: "general", label: t.navGeneral, icon: mdiCogOutline },
        { id: "info", label: t.info, icon: mdiInformationOutline },
      ],
    },
  ] as const;
</script>

<nav aria-label={t.navLabel}>
  <div class="brand"><img src={icon} alt="" width="28" height="28" /> {t.appName}</div>
  {#snippet item(id: PageId, label: string, path: string)}
    <button class="item" class:active={page === id} aria-current={page === id ? "page" : undefined} onclick={() => onselect(id)}>
      <Icon {path} />{label}
    </button>
  {/snippet}
  {#each groups as g}
    <div class="group" role="group" aria-label={g.label || undefined}>
      {#if g.label}<span class="heading" aria-hidden="true">{g.label}</span>{/if}
      {#each g.items as m}{@render item(m.id, m.label, m.icon)}{/each}
    </div>
  {/each}
  <small>{version}</small>
</nav>

<style>
  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-4) var(--space-2);
    background: var(--sidebar);
    border-right: 1px solid var(--border);
    height: 100%;
    box-sizing: border-box;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 0 var(--space-3) var(--space-4);
    font-size: var(--font-lg);
    font-weight: 600;
  }
  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    height: 40px;
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--fg);
    font-weight: 400;
    text-align: left;
  }
  .item > :global(svg) {
    flex: none;
  }
  .item.active {
    background: var(--surface);
    box-shadow: var(--shadow);
    font-weight: 600;
  }
  .item.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: var(--space-2);
    bottom: var(--space-2);
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }
  .heading {
    padding: var(--space-3) var(--space-3) var(--space-1);
    font-size: var(--font-sm);
    color: var(--muted);
  }
  small {
    margin-top: auto;
    padding: 0 var(--space-3);
  }
</style>
