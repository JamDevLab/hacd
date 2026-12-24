<script lang="ts">
  // Cover art: Rust fetches the player's picture from HA; reloaded when the track changes.
  import { invoke } from "@tauri-apps/api/core";
  import { mdiMusicNote } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import type { Entity } from "../types";

  let { cardId, entity, size = 40 }: { cardId: string; entity: Entity; size?: number } = $props();

  // Some players report the title first and the cover a moment later.
  const picture = $derived(`${entity.attrs.media_title} ${entity.attrs.entity_picture_local} ${entity.attrs.entity_picture}`);

  let src = $state("");
  $effect(() => {
    picture;
    let current = true; // a slow answer for the previous track must not replace the new cover
    invoke<string | null>("get_media_art", { cardId })
      .then((a) => { if (current) src = a ?? ""; })
      .catch(() => { if (current) src = ""; });
    return () => (current = false);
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
