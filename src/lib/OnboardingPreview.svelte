<script lang="ts">
  // Example quick panel above a drawn taskbar. Uses the real cards with made-up entities; clicks only change this page.
  import PanelGrid from "./cards/PanelGrid.svelte";
  import { t } from "./i18n";
  import type { Card, Entity, PanelLayout } from "./types";

  let { trayIcon }: { trayIcon: string } = $props();

  const card = (id: string, type: Card["type"], entity: string, w = 1): Card => ({ id, type, entity, w, h: 1 });
  const layout: PanelLayout = {
    columns: 3,
    cards: [
      card("1", "light", "light.demo", 2),
      card("2", "switch", "switch.demo"),
      card("3", "button", "scene.demo"),
      card("4", "switch", "fan.demo"),
      card("5", "assist", ""),
    ],
  };
  const entity = (domain: string, name: string, state: string, attrs = {}): Entity => ({ entity_id: `${domain}.demo`, domain, name, state, attrs });
  let entities = $state<Entity[]>([
    entity("light", t.demoNames.light, "on", { brightness: 180, supported_color_modes: ["brightness"], color_mode: "brightness" }),
    entity("switch", t.demoNames.switch, "on"),
    entity("scene", t.demoNames.scene, ""),
    entity("fan", t.demoNames.fan, "off"),
  ]);

  function act(cardId: string, action: string) {
    const e = entities.find((x) => x.entity_id === layout.cards.find((c) => c.id === cardId)?.entity);
    if (e && action === "toggle" && ["on", "off"].includes(e.state)) e.state = e.state === "on" ? "off" : "on";
  }
</script>

<aside aria-label={t.onboardingPreview}>
  <div class="panel">
    <strong>{t.appName}</strong>
    <PanelGrid {layout} {entities} onaction={act} />
  </div>
  <div class="taskbar" aria-hidden="true"><img src={trayIcon} alt="" width="20" height="20" /><span>12:00</span></div>
  <small>{t.onboardingPreviewHint}</small>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-6);
    background: var(--sidebar);
    border-left: 1px solid var(--border);
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: var(--shadow);
  }
  /* Dark in both themes, so the white tray icon stays visible. */
  .taskbar {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: #1b1d21;
    color: #e8eaed;
    font-size: var(--font-sm);
  }
  small {
    text-align: center;
  }
</style>
