<script lang="ts">
  // Asks before unsaved changes get lost: on a page change (`leave`) and when the window closes.
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { t } from "./i18n";
  import { unsavedGuards } from "./unsaved.svelte";

  let dialog: HTMLDialogElement;
  let next = () => {};
  const dirty = $derived(unsavedGuards().length > 0);

  export function leave(then: () => void) {
    if (!dirty) return then();
    next = then;
    if (!dialog.open) dialog.showModal();
  }

  // Tauri leaves closing to the page while a listener exists, so listen only when there is something to ask.
  $effect(() => {
    if (!dirty) return;
    const win = getCurrentWindow();
    const unlisten = win.onCloseRequested((e) => {
      e.preventDefault();
      leave(() => void win.destroy());
    });
    return () => void unlisten.then((f) => f());
  });

  async function save() {
    for (const g of unsavedGuards()) {
      // The page shows why it could not save.
      if (!(await g.save())) return dialog.close();
    }
    discard();
  }

  function discard() {
    dialog.close();
    next();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="unsaved-title">
  <h3 id="unsaved-title">{t.unsavedTitle}</h3>
  <p>{t.unsavedText}</p>
  <div class="row">
    <button type="button" onclick={save}>{t.save}</button>
    <button type="button" class="secondary" onclick={discard}>{t.discardShort}</button>
    <button type="button" class="secondary" onclick={() => dialog.close()}>{t.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    max-width: min(440px, 92vw);
    padding: var(--space-4);
    color: var(--fg);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-card);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: flex-end;
  }
</style>
