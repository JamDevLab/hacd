<script lang="ts">
  // Tile: cover, title and artist; a click plays/pauses, the corner menu opens the player popup.
  import CardShell from "./CardShell.svelte";
  import MediaArt from "./MediaArt.svelte";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onpopup }: { card: Card; entity: Entity; act: Act; onpopup?: (cardId: string) => void } = $props();

  const name = $derived(cardName(card, entity));
  const title = $derived(typeof entity.attrs.media_title === "string" ? entity.attrs.media_title : "");
  const artist = $derived(typeof entity.attrs.media_artist === "string" ? entity.attrs.media_artist : "");
  const active = $derived(["playing", "paused", "buffering"].includes(entity.state));
</script>

<CardShell on={entity.state === "playing"} {name} onmain={() => act("play_pause")} oncorner={() => onpopup?.(card.id)}>
  {#snippet tile()}
    <span class="line">
      <MediaArt cardId={card.id} track={title} size={card.h > 1 ? 56 : 40} />
      <span class="text">
        <span class="name">{active && title ? title : name}</span>
        <small>{active ? artist || stateLabel(entity.state) : stateLabel(entity.state)}</small>
      </span>
    </span>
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
</style>
