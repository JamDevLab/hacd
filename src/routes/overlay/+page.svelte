<script lang="ts">
  // One overlay window, two uses: Rust sets the flag when it builds the window (app/overlay.rs).
  import "#lib/theme.css";
  import "#lib/base.css";
  import AssistBox from "#lib/AssistBox.svelte";
  import SearchOverlay from "#lib/SearchOverlay.svelte";

  let assist = $state((window as { __HACD_ASSIST?: boolean }).__HACD_ASSIST);
</script>

{#if assist}<AssistBox />{:else}<SearchOverlay onassist={() => (assist = true)} />{/if}
