<script lang="ts">
  // Assist: type a sentence, Home Assistant answers. The window forgets everything when it closes.
  import { invoke } from "@tauri-apps/api/core";
  import { tick } from "svelte";
  import { t } from "./i18n";

  type Line = { mine: boolean; text: string; failed?: boolean };
  // Mirrors `Answer` (ha/assist.rs).
  type Answer = { text: string; failed: boolean; conversation_id: string | null };

  let lines = $state<Line[]>([]);
  let text = $state("");
  let busy = $state(false);
  let conversationId: string | null = null;
  let log: HTMLElement;

  async function add(line: Line) {
    lines.push(line);
    await tick(); // wait until the new line is drawn, then scroll to it
    log.scrollTop = log.scrollHeight;
  }

  async function ask(ev: SubmitEvent) {
    ev.preventDefault();
    const sentence = text.trim();
    if (!sentence || busy) return;
    text = "";
    busy = true;
    add({ mine: true, text: sentence });
    try {
      const a = await invoke<Answer>("ask_assist", { text: sentence, conversationId });
      conversationId = a.conversation_id;
      add({ mine: false, text: a.text || t.assistDone, failed: a.failed });
    } catch (e) {
      add({ mine: false, text: String(e), failed: true });
    }
    busy = false;
  }

  const keydown = (ev: KeyboardEvent) => ev.key === "Escape" && invoke("close_popup");
</script>

<svelte:window onkeydown={keydown} />

<main>
  <form onsubmit={ask}>
    <!-- svelte-ignore a11y_autofocus -->
    <input autofocus bind:value={text} maxlength="1000" aria-label={t.assist} placeholder={t.assistPlaceholder} autocomplete="off" />
  </form>
  <div class="log" bind:this={log} role="log" aria-label={t.assist}>
    {#each lines as line}
      <p class:mine={line.mine} class:failed={line.failed}>{line.text}</p>
    {/each}
    {#if busy}<p class="wait">…</p>{/if}
  </div>
  <footer><small>{t.assistFooter}</small></footer>
</main>

<style>
  main {
    box-sizing: border-box;
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border: 1px solid var(--border);
  }
  input {
    width: 100%;
    font-size: var(--font-lg);
  }
  form input:not([type="checkbox"]) {
    height: 44px;
  }
  .log {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  p {
    margin: 0;
    max-width: 85%;
    align-self: flex-start;
    padding: var(--space-2) var(--space-3);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .mine {
    align-self: flex-end;
    background: var(--accent);
    color: var(--on-accent);
  }
  .failed {
    border-color: var(--err);
    color: var(--err);
  }
  .wait {
    color: var(--muted);
  }
</style>
