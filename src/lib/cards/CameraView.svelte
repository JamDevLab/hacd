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
  const turn = $derived(card.rotate ?? 0);
  /** As sent by HA; `src` is the turned one. */
  let raw = $state("");
  let src = $state("");
  /** Failures in a row; one is forgiven, so a short gap does not blank the picture. */
  let misses = $state(0);
  let loading = false;

  async function load() {
    if (loading) return;
    loading = true;
    try {
      raw = await invoke<string>("get_camera_image", { cardId: card.id });
      misses = 0;
    } catch {
      misses++;
    } finally {
      loading = false;
    }
  }

  // Also runs when the angle changes in the editor, without waiting for the next picture.
  $effect(() => {
    if (!raw) return;
    let stale = false;
    rotated(raw, turn).then((s) => stale || (src = s), () => stale || (misses = 2));
    return () => (stale = true);
  });

  onMount(() => {
    load();
    const timer = setInterval(() => document.hidden || load(), (seconds ?? Math.max(5, card.interval ?? 10)) * 1000);
    return () => clearInterval(timer);
  });
</script>

{#if src && misses < 2}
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
