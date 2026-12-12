<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { mdiBellOutline, mdiChartLine, mdiConsoleLine, mdiLanConnect } from "@mdi/js";
  import { onMount } from "svelte";
  import FavoritesCard from "./FavoritesCard.svelte";
  import Icon from "./Icon.svelte";
  import { ago, t } from "./i18n";
  import type { Info, NotificationEntry, PageId, Part, Sensors } from "./types";

  let { info, sensors, notifications, onselect }: {
    info: Info;
    sensors: Sensors | null;
    notifications: NotificationEntry[];
    onselect: (p: PageId) => void;
  } = $props();

  // Custom programs count as active once defined; the built-ins are the keys Rust sends.
  let commands = $state<{ enabled: Record<string, boolean>; custom: unknown[] } | null>(null);
  onMount(() => {
    invoke<{ enabled: Record<string, boolean>; custom: unknown[] }>("get_commands_config").then((c) => (commands = c));
  });

  // Worst part wins: error, then pending, then off.
  const parts = $derived<Part[]>([info.status.sensors, info.status.push]);
  const worst = $derived(
    parts.find((p) => p.state === "error") ?? parts.find((p) => p.state === "pending") ?? parts.find((p) => p.state === "off") ?? parts[0],
  );
  const connectionText = $derived(worst.state === "ok" ? t.connected : worst.state === "off" ? t.notConnected : worst.message);
  const host = $derived.by(() => {
    try {
      return info.configured ? new URL(info.ha_url).host : "";
    } catch {
      return "";
    }
  });
  const active = $derived(commands ? Object.values(commands.enabled).filter(Boolean).length + commands.custom.length : 0);
</script>

<h1>{t.navOverview}</h1>
<div class="row">
  <section class="card" aria-labelledby="c-conn">
    <h2 id="c-conn"><Icon path={mdiLanConnect} /> {t.connection}</h2>
    <p class="big"><span class="dot {worst.state}"></span>{connectionText}</p>
    <small>{host || "–"}</small>
  </section>
  <section class="card" aria-labelledby="c-sens">
    <h2 id="c-sens"><Icon path={mdiChartLine} /> {t.sensors}</h2>
    <p class="big">{sensors?.sensors.length ?? 0}</p>
    <small>{sensors ? t.sentAgo(ago(sensors.sent_at)) : t.nothingSentYet}</small>
  </section>
  <section class="card" aria-labelledby="c-cmd">
    <h2 id="c-cmd"><Icon path={mdiConsoleLine} /> {t.pcCommands}</h2>
    <p class="big">{active}</p>
    <small>{commands ? t.commandsActive(active, Object.keys(commands.enabled).length + commands.custom.length) : ""}</small>
  </section>
</div>

<FavoritesCard />

<section class="card" aria-labelledby="c-notif">
  <h2 id="c-notif"><Icon path={mdiBellOutline} /> {t.recentNotifications}</h2>
  {#if notifications.length === 0}
    <p class="hint">{t.noNotifications}</p>
  {:else}
    <ul>
      {#each notifications.slice(0, 5) as n}
        <li><strong>{n.title || t.appName}</strong> {n.message}</li>
      {/each}
    </ul>
  {/if}
  <button class="link" onclick={() => onselect("notifications")}>{t.showAll}</button>
</section>

<style>
  .row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-4);
  }
  .row .card {
    margin: 0;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--muted);
    font-size: var(--font-md);
  }
  .big {
    margin: 0 0 var(--space-1);
    font-size: var(--font-xl);
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex: none;
    background: var(--muted);
  }
  .dot.ok {
    background: var(--ok);
  }
  .dot.pending {
    background: var(--warn);
  }
  .dot.error {
    background: var(--err);
  }
  .row + :global(.card) {
    margin-top: var(--space-4);
  }
  ul {
    list-style: none;
    margin: 0 0 var(--space-2);
    padding: 0;
  }
  li {
    padding: var(--space-1) 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .link {
    background: none;
    color: var(--accent);
    padding: 0;
    height: 32px;
  }
</style>
