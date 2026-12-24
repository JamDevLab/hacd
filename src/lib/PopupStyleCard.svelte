<script lang="ts">
  // Movable/resizable options plus reset for one tray popup; saved on change.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount, type Snippet } from "svelte";
  import Help from "./Help.svelte";
  import { t } from "./i18n";

  let { popup, canMove = true, onreset, children }: { popup: "flyout" | "dashboard"; canMove?: boolean; onreset?: () => void; children?: Snippet } = $props();

  let style = $state({ movable: false, resizable: false });
  let error = $state("");

  const save = () => invoke("set_popup_style", { popup, ...style }).catch((e) => (error = String(e)));
  const reset = () =>
    invoke("reset_popup_geometry", { popup })
      .then(() => onreset?.())
      .catch((e) => (error = String(e)));

  onMount(() => {
    invoke<Record<string, typeof style>>("get_popup_styles").then((s) => (style = s[popup]));
  });
</script>

<section class="card" aria-labelledby="win">
  <div class="with-help"><h2 id="win">{t.popupWindow}</h2><Help text={canMove ? t.popupWindowHint : t.popupWindowLightHint} about={t.popupWindow} /></div>
  {#if canMove}
  <label class="check">
    <input type="checkbox" bind:checked={style.movable} onchange={save} />
    {t.popupMovable}
  </label>
  {#if style.movable}<small>{popup === "flyout" ? t.popupMovableFlyoutHint : t.popupMovableDashboardHint}</small>{/if}
  {/if}
  <label class="check">
    <input type="checkbox" bind:checked={style.resizable} onchange={save} />
    {t.popupResizable}
  </label>
  {@render children?.()}
  <div><button type="button" class="secondary" onclick={reset}>{canMove ? t.popupReset : t.popupResetSize}</button></div>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  p,
  .with-help {
    margin: 0;
  }
</style>
