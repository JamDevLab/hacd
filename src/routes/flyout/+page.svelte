<script lang="ts">
  // Quick panel at the tray icon. Display only; Rust creates the window on tray click and destroys it on blur (or only hides it when kept loaded).
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "#lib/events.ts";
  import { mdiCog, mdiViewDashboard } from "@mdi/js";
  import { onMount } from "svelte";
  import "#lib/theme.css";
  import "#lib/base.css";
  import Icon from "#lib/Icon.svelte";
  import PanelGrid from "#lib/cards/PanelGrid.svelte";
  import { missing, type Value } from "#lib/cards/cards.ts";
  import CardPopup from "#lib/cards/CardPopup.svelte";
  import { t } from "#lib/i18n.ts";
  import type { Entity, Info, NotificationEntry, PanelLayout } from "#lib/types.ts";

  let info = $state<Info | null>(null);
  let layout = $state<PanelLayout>({ columns: 3, cards: [] });
  let entities = $state<Entity[]>([]);
  let notifications = $state<NotificationEntry[]>([]);
  let error = $state("");
  let popupId = $state<string | null>(null);
  const popupCard = $derived(layout.cards.find((c) => c.id === popupId));

  const parts = $derived(info ? [info.status.sensors, info.status.push] : []);
  const worst = $derived(parts.find((p) => p.state === "error") ?? parts.find((p) => p.state === "pending") ?? parts.find((p) => p.state === "off") ?? parts[0]);
  const statusText = $derived(!worst ? "" : worst.state === "ok" ? t.connected : worst.state === "off" ? t.notConnected : worst.message);

  const loadEntities = () =>
    invoke<Entity[]>("get_panel_entities").then((e) => {
      entities = e;
      confirmChanged();
    });
  // The header drags the window when "movable" is on (needs core:window:allow-start-dragging).
  let drag = $state<Record<string, boolean>>({});
  const close = () => invoke("close_popup");
  const openMain = () => invoke("open_main_window");
  const openDashboard = () => invoke("open_dashboard");

  // Cards waiting for HA: a toggle shows the new state at once; without a state change within
  // CONFIRM_MS it is taken back and reported.
  const CONFIRM_MS = 6000;
  type Pending = { entity: string; from: string; flip: boolean };
  let pending = $state<Record<string, Pending>>({});
  const timers = new Map<string, ReturnType<typeof setTimeout>>();

  function settle(cardId: string) {
    clearTimeout(timers.get(cardId));
    timers.delete(cardId);
    delete pending[cardId];
  }

  // Optimistic state: the toggled entity shows its opposite until HA confirms.
  const shown = $derived(
    entities.map((e) => {
      const flipped = Object.values(pending).some((p) => p.flip && p.entity === e.entity_id);
      return flipped ? { ...e, state: e.state === "on" ? "off" : "on" } : e;
    }),
  );

  async function act(cardId: string, action: string, value?: Value) {
    error = "";
    const card = layout.cards.find((c) => c.id === cardId);
    const entity = entities.find((e) => e.entity_id === card?.entity);
    if (card && entity && !pending[cardId]) {
      pending[cardId] = { entity: entity.entity_id, from: entity.state, flip: action === "toggle" && ["on", "off"].includes(entity.state) };
      timers.set(
        cardId,
        setTimeout(() => {
          settle(cardId);
          error = t.noConfirmation(entity.name);
        }, CONFIRM_MS),
      );
    }
    try {
      await invoke("panel_action", { cardId, action, value });
      if (pending[cardId] && !pending[cardId].flip) settle(cardId);
    } catch (e) {
      settle(cardId);
      error = String(e);
    }
  }

  // A changed state confirms the action.
  function confirmChanged() {
    for (const [id, p] of Object.entries(pending)) {
      const now = entities.find((e) => e.entity_id === p.entity);
      if (!now || now.state !== p.from) settle(id);
    }
  }

  // On mount, and again when a kept-loaded panel is shown.
  function refresh() {
    popupId = null;
    invoke<Info>("get_status").then((i) => (info = i));
    invoke<{ flyout: { movable: boolean } }>("get_popup_styles").then((s) => (drag = s.flyout.movable ? { "data-tauri-drag-region": true } : {}));
    invoke<PanelLayout>("get_panel_layout").then((l) => (layout = l));
    invoke<NotificationEntry[]>("get_notifications").then((n) => (notifications = n));
    loadEntities();
  }

  onMount(() => {
    refresh();
    const unlisten = [
      listen("flyout-shown", refresh),
      listen("entities-changed", loadEntities),
      listen<NotificationEntry>("notification-added", (e) => (notifications = [e.payload, ...notifications].slice(0, 50))),
      listen<Info["status"]>("status-changed", (e) => info && (info.status = e.payload)),
    ];
    return () => unlisten.forEach((u) => u.then((f) => f()));
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && close()} />

<main>
  <header {...drag}>
    <img src="/icon.svg" alt="" width="28" height="28" {...drag} />
    <div class="title" {...drag}>
      <strong {...drag}>{t.appName}</strong>
      <small {...drag}><span class="dot {worst?.state ?? 'off'}"></span>{statusText}</small>
    </div>
    {#if info?.dashboard_enabled}
      <button type="button" class="secondary icon" aria-label={t.openDashboard} title={t.openDashboard} onclick={openDashboard}>
        <Icon path={mdiViewDashboard} />
      </button>
    {/if}
    <button type="button" class="secondary icon" aria-label={t.openWindow} title={t.openWindow} onclick={openMain}>
      <Icon path={mdiCog} />
    </button>
  </header>

  <section class="favs" aria-label={t.favorites}>
    {#if layout.cards.length === 0}
      <p class="hint">{t.noFavoritesHint}</p>
      <button type="button" onclick={openMain}>{t.chooseFavorites}</button>
    {:else}
      <PanelGrid {layout} entities={shown} map={!!info?.person_map} onpopup={(id) => (popupId = id)} pending={Object.keys(pending)} onaction={act} />
    {/if}
    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
  </section>

  <section aria-labelledby="f-notif">
    <h2 id="f-notif">{t.recentNotifications}</h2>
    {#if notifications.length === 0}
      <p class="hint">{t.noNotifications}</p>
    {:else}
      <ul>
        {#each notifications.slice(0, 3) as n}
          <li><strong>{n.title || t.appName}</strong> {n.message}</li>
        {/each}
      </ul>
    {/if}
  </section>
  {#if popupCard}
    <CardPopup card={popupCard} entity={shown.find((e) => e.entity_id === popupCard.entity) ?? missing(popupCard.entity)} entities={shown} act={(action, value) => act(popupCard.id, action, value)} onclose={() => (popupId = null)} />
  {/if}
</main>

<style>
  :global(body) {
    overflow: hidden;
  }
  main {
    box-sizing: border-box;
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-4);
    border: 1px solid var(--border);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .title {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: var(--space-1);
    border-radius: 50%;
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
  .icon {
    display: grid;
    place-items: center;
    padding: 0;
    width: 36px;
  }
  .favs {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }
  h2 {
    color: var(--muted);
    font-size: var(--font-md);
    margin-bottom: var(--space-2);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    padding: var(--space-1) 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
