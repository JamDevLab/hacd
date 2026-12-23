<script lang="ts">
  // One overlay window, two uses: Rust sets the flag when it builds the window (app/overlay.rs).
  import "#lib/theme.css";
  import "#lib/base.css";
  import AssistBox from "#lib/AssistBox.svelte";
  import { listen } from "#lib/events.ts";
  import SearchOverlay from "#lib/SearchOverlay.svelte";
  import { onMount } from "svelte";

  const flags = window as { __HACD_ASSIST?: boolean; __HACD_VOICE?: boolean };
  let assist = $state(flags.__HACD_ASSIST);
  /** Goes up by one each time the voice hotkey starts a recording. */
  let voice = $state(flags.__HACD_VOICE ? 1 : 0);

  onMount(() => {
    const unlisten = listen("voice-start", () => {
      assist = true;
      voice += 1;
    });
    return () => void unlisten.then((f) => f());
  });
</script>

{#if assist}<AssistBox {voice} />{:else}<SearchOverlay onassist={() => (assist = true)} />{/if}
