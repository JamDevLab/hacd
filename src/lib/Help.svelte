<script lang="ts">
  // "?" button with a longer explanation in a bubble. A click opens it (keyboard works too); Esc, a click elsewhere or scrolling closes it.
  // Put it next to a <label>, not inside: there it would become part of the control's name.
  import { t } from "./i18n";

  let { text, about }: { text: string; /** What the text explains, for screen readers. */ about: string } = $props();

  const id = $props.id();
  const WIDTH = 340;
  const GAP = 6;
  let button: HTMLButtonElement;
  let bubble: HTMLDivElement;
  let place = $state("");

  // The browser draws a popover above everything else, so it has to be placed by hand.
  function onbeforetoggle(e: ToggleEvent) {
    if (e.newState !== "open") return;
    const at = button.getBoundingClientRect();
    const left = Math.max(GAP, Math.min(at.left, innerWidth - WIDTH - GAP));
    const below = at.bottom < innerHeight / 2;
    place = `left: ${left}px; ${below ? `top: ${at.bottom + GAP}px` : `bottom: ${innerHeight - at.top + GAP}px`}`;
  }
</script>

<svelte:window onscrollcapture={() => bubble.matches(":popover-open") && bubble.hidePopover()} />

<button bind:this={button} type="button" class="help" aria-label={t.explain(about)} title={t.explain(about)} popovertarget={id}>?</button>
<div bind:this={bubble} {id} class="bubble" popover="auto" style={`width: ${WIDTH}px; ${place}`} {onbeforetoggle}>{text}</div>

<style>
  .help {
    flex: none;
    width: 20px;
    height: 20px;
    padding: 0;
    font-size: var(--font-sm);
    line-height: 1;
    background: transparent;
    color: var(--muted);
    border: 1px solid var(--muted);
    border-radius: 50%;
  }
  .help:hover {
    color: var(--accent);
    border-color: var(--accent);
  }
  .bubble {
    position: fixed;
    inset: auto;
    margin: 0;
    box-sizing: border-box;
    max-width: calc(100vw - 12px);
    padding: var(--space-3);
    font-size: var(--font-md);
    font-weight: 400;
    color: var(--fg);
    background: var(--surface);
    border: 1px solid var(--muted);
    border-radius: var(--radius-card);
    box-shadow: var(--shadow);
    user-select: text;
  }
</style>
