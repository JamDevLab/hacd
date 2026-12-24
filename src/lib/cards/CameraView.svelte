<script lang="ts">
  // Still image, reloaded every `interval` seconds. The quick panel window is destroyed when it
  // closes, so the timer only runs while the panel is open; it also pauses while hidden.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "../i18n";
  import { cardName } from "./cards";
  import { rotated } from "./rotate";
  import type { Card, Entity } from "../types";

  let { card, entity, fit = "cover", seconds }: { card: Card; entity: Entity; fit?: "cover" | "contain"; seconds?: number } = $props();

  const at = $derived(50 + (card.crop ?? 0));
  let src = $state("");
  let failed = $state(false);
  let loading = false;

  async function load() {
    if (loading) return;
    loading = true;
    try {
      src = await rotated(await invoke<string>("get_camera_image", { cardId: card.id }), card.rotate);
      failed = false;
    } catch {
      failed = true;
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();
    const timer = setInterval(() => document.hidden || load(), (seconds ?? Math.max(5, card.interval ?? 10)) * 1000);
    return () => clearInterval(timer);
  });
</script>

{#if src && !failed}
  <img {src} alt={cardName(card, entity)} style:object-fit={fit} style:object-position={`${at}% ${at}%`} />
{:else}
  <small>{t.cameraUnavailable}</small>
{/if}

<style>
  img {
    width: 100%;
    height: 100%;
    max-height: inherit;
    border-radius: 6px;
  }
</style>
