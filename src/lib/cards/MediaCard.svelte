<script lang="ts">
  // Tile: a click plays/pauses (or switches an off player on), the corner menu opens the player popup.
  // 1x1 shows a state icon, wider tiles show the cover art with title and artist.
  import { mdiPause, mdiPlay, mdiPower } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import CardShell from "./CardShell.svelte";
  import MediaArt from "./MediaArt.svelte";
  import { stateLabel } from "../i18n";
  import { cardName, iconOf, type Act } from "./cards";
  import { isOff } from "./media";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onpopup }: { card: Card; entity: Entity; act: Act; onpopup?: (cardId: string) => void } = $props();

  const name = $derived(cardName(card, entity));
  const text = (v: unknown) => (typeof v === "string" ? v : "");
  const title = $derived(text(entity.attrs.media_title));
  const artist = $derived(text(entity.attrs.media_artist));
  const off = $derived(isOff(entity));
  const active = $derived(["playing", "paused", "buffering"].includes(entity.state));
  const small = $derived(card.w < 2);
  const headline = $derived(active && title ? title : name);
  const subline = $derived(active ? artist || stateLabel(entity.state) : stateLabel(entity.state));
</script>

<CardShell on={entity.state === "playing"} {name} onmain={() => act(off ? "on" : "play_pause")} oncorner={() => onpopup?.(card.id)}>
  {#snippet tile()}
    {#if small}
      <Icon path={iconOf(card, off ? mdiPower : entity.state === "playing" ? mdiPause : mdiPlay)} size={22} />
      <span class="name clamp">{headline}</span>
      <small class="clamp1">{subline}</small>
    {:else}
      <span class="line">
        <MediaArt cardId={card.id} track={title} size={card.h > 1 ? 56 : 40} />
        <span class="text">
          <span class="name clamp1">{headline}</span>
          <small class="clamp1">{subline}</small>
        </span>
      </span>
    {/if}
  {/snippet}
</CardShell>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-width: 0;
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .clamp,
  .clamp1 {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    overflow: hidden;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    word-break: break-word;
  }
  .clamp1 {
    -webkit-line-clamp: 1;
    line-clamp: 1;
  }
</style>
