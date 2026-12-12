<script lang="ts">
  // Cover art: Rust fetches the player's picture from HA; reloaded when the track changes.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiMusicNote } from "@mdi/js";
  import Icon from "../Icon.svelte";

  let { cardId, track, size = 40 }: { cardId: string; track: string; size?: number } = $props();

  let src = $state("");
  $effect(() => {
    track;
    invoke<string | null>("get_media_art", { cardId })
      .then((a) => (src = a ?? ""))
      .catch(() => (src = ""));
  });
</script>

<span class="art" style:width="{size}px" style:height="{size}px">
  {#if src}<img {src} alt="" draggable="false" />{:else}<Icon path={mdiMusicNote} size={size / 2} />{/if}
</span>

<style>
  .art {
    flex: none;
    display: grid;
    place-items: center;
    overflow: hidden;
    border-radius: 6px;
    background: color-mix(in srgb, currentColor 15%, transparent);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
