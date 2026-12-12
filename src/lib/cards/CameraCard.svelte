<script lang="ts">
  // Still image, reloaded every `interval` seconds. The quick panel window is destroyed when it
  // closes, so the timer only runs while the panel is open; it also pauses while hidden.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "../i18n";
  import { cardName } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity }: { card: Card; entity: Entity } = $props();

  let src = $state("");
  let failed = $state(false);
  let loading = false;

  async function load() {
    if (loading) return;
    loading = true;
    try {
      src = await invoke<string>("get_camera_image", { cardId: card.id });
      failed = false;
    } catch {
      failed = true;
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    load();
    const timer = setInterval(() => document.hidden || load(), Math.max(5, card.interval ?? 10) * 1000);
    return () => clearInterval(timer);
  });
</script>

<div class="pcard cam">
  {#if src && !failed}
    <img {src} alt={cardName(card, entity)} />
  {:else}
    <small>{t.cameraUnavailable}</small>
  {/if}
</div>

<style>
  .cam {
    padding: 0;
    overflow: hidden;
    align-items: center;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
