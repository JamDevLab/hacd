<script lang="ts">
  // Player popup: big cover, seek bar, previous / play-pause / next and volume.
  import { mdiPause, mdiPlay, mdiPower, mdiSkipNext, mdiSkipPrevious, mdiVolumeHigh, mdiVolumeOff } from "@mdi/js";
  import { onMount } from "svelte";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import { cardName, type Act } from "./cards";
  import MediaArt from "./MediaArt.svelte";
  import { clock, isOff, positionOf, supports } from "./media";
  import PanelPopup from "./PanelPopup.svelte";
  import type { Card, Entity } from "../types";

  let { card, entity, act, onclose }: { card: Card; entity: Entity; act: Act; onclose: () => void } = $props();

  let now = $state(Date.now());
  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });

  const text = (v: unknown) => (typeof v === "string" ? v : "");
  const title = $derived(text(entity.attrs.media_title));
  const duration = $derived(typeof entity.attrs.media_duration === "number" ? entity.attrs.media_duration : null);
  const position = $derived(positionOf(entity, now));
  const volume = $derived(typeof entity.attrs.volume_level === "number" ? Math.round(entity.attrs.volume_level * 100) : null);
  const muted = $derived(entity.attrs.is_volume_muted === true);
  const playing = $derived(entity.state === "playing");
  const subtitle = $derived([text(entity.attrs.media_artist), stateLabel(entity.state)].filter(Boolean).join(" · "));
</script>

<PanelPopup title={cardName(card, entity)} {subtitle} {onclose}>
  <div class="now">
    <MediaArt cardId={card.id} track={title} size={120} />
    <strong>{title || t.nothingPlaying}</strong>
  </div>
  {#if duration && position !== null && supports(entity, "seek")}
    <div class="seek">
      <small>{clock(position)}</small>
      <input type="range" min="0" max={Math.round(duration)} value={Math.round(position)} aria-label={t.mediaSeek} onchange={(e) => act("seek", Number(e.currentTarget.value))} />
      <small>{clock(duration)}</small>
    </div>
  {/if}
  <div class="controls">
    {#if supports(entity, "previous")}<button type="button" class="secondary" aria-label={t.mediaPrev} onclick={() => act("previous")}><Icon path={mdiSkipPrevious} /></button>{/if}
    <button type="button" aria-label={t.mediaPlay} onclick={() => act(isOff(entity) ? "on" : "play_pause")}><Icon path={isOff(entity) ? mdiPower : playing ? mdiPause : mdiPlay} /></button>
    {#if supports(entity, "next")}<button type="button" class="secondary" aria-label={t.mediaNext} onclick={() => act("next")}><Icon path={mdiSkipNext} /></button>{/if}
    {#if !isOff(entity)}<button type="button" class="secondary" aria-label={t.mediaOff} onclick={() => act("off")}><Icon path={mdiPower} /></button>{/if}
  </div>
  {#if volume !== null && supports(entity, "volume")}
    <div class="seek">
      <button type="button" class="secondary mute" aria-pressed={muted} aria-label={t.mediaMute} onclick={() => act("mute", muted ? 0 : 1)}><Icon path={muted ? mdiVolumeOff : mdiVolumeHigh} size={18} /></button>
      <input type="range" min="0" max="100" value={volume} aria-label={t.mediaVolume} onchange={(e) => act("volume", Number(e.currentTarget.value))} />
      <small>{volume}%</small>
    </div>
  {/if}
</PanelPopup>

<style>
  .now {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
    text-align: center;
  }
  .seek {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .seek input {
    flex: 1;
    accent-color: var(--accent);
  }
  .controls {
    display: flex;
    justify-content: center;
    gap: var(--space-3);
  }
  .mute {
    width: 36px;
    height: 32px;
    padding: 0;
    display: grid;
    place-items: center;
  }
  .controls button {
    width: 52px;
    height: 44px;
    padding: 0;
    display: grid;
    place-items: center;
  }
</style>
