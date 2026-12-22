<script lang="ts">
  // Toast window: shows notifications pushed by Home Assistant.
  // Rust sends "toast-show"/"toast-clear" events; we report our height so Rust can size
  // and place the window (height 0 hides it).
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "#lib/events.ts";
  import { onMount, tick } from "svelte";
  import { t } from "#lib/i18n.ts";

  type Toast = {
    id: number;
    title: string;
    message: string;
    tag: string | null;
    image_data: string | null;
    actions: { action: string; title: string; reply: boolean }[];
  };

  const MAX_VISIBLE = 3;
  const AUTO_HIDE_MS = 10_000;

  let toasts = $state<Toast[]>([]);
  let content: HTMLElement;
  const timers = new Map<number, ReturnType<typeof setTimeout>>();

  // Every change goes through here, so a timer never outlives its toast.
  function setToasts(next: Toast[]) {
    // A countdown toast that leaves the screen (x, evicted by newer toasts) must not leave a
    // shutdown running without its Cancel button. After the countdown there is nothing to cancel.
    for (const x of toasts) {
      if (!next.includes(x) && x.actions.some((a) => a.action === "__cancel_command")) invoke("cancel_pending_command");
    }
    for (const [id, handle] of timers) {
      if (!next.some((x) => x.id === id)) {
        clearTimeout(handle);
        timers.delete(id);
      }
    }
    toasts = next;
    relayout();
  }

  async function relayout() {
    await tick(); // wait until Svelte has updated the DOM
    // The content's own height: the scrolling box around it is capped by the window.
    await invoke("toast_layout", { height: toasts.length ? content.offsetHeight : 0 });
  }

  function remove(id: number) {
    setToasts(toasts.filter((x) => x.id !== id));
  }

  function add(toast: Toast) {
    // Same tag replaces the older notification, like on the phone apps.
    const rest = toast.tag ? toasts.filter((x) => x.tag !== toast.tag) : toasts;
    setToasts([toast, ...rest].slice(0, MAX_VISIBLE));
    // Notifications with buttons wait for the user, others disappear on their own.
    if (toast.actions.length === 0) timers.set(toast.id, setTimeout(() => remove(toast.id), AUTO_HIDE_MS));
  }

  async function press(toast: Toast, action: string, reply: string | null = null) {
    remove(toast.id);
    // The countdown toast of a shutdown/restart: Cancel stays local and is not sent to HA.
    if (action === "__cancel_command") return invoke("cancel_pending_command");
    await invoke("notification_action", { action, tag: toast.tag, reply });
  }

  function submitReply(e: SubmitEvent, toast: Toast, action: string) {
    e.preventDefault(); // a form would reload the page by default
    const text = String(new FormData(e.currentTarget as HTMLFormElement).get("reply") ?? "").trim();
    if (text) press(toast, action, text);
  }

  onMount(() => {
    // Images load after the first measurement and grow the toast: size the window again.
    const resize = new ResizeObserver(() => toasts.length && relayout());
    resize.observe(content);
    const subs = [
      listen<Toast>("toast-show", (e) => add(e.payload)),
      listen<string>("toast-clear", (e) => setToasts(toasts.filter((x) => x.tag !== e.payload))),
    ];
    // The window is created for a toast: fetch what arrived before the listeners existed.
    Promise.all(subs)
      .then(() => invoke<Toast[]>("toast_take_pending"))
      .then((pending) => pending.forEach(add));
    return () => {
      resize.disconnect();
      subs.forEach((s) => s.then((off) => off()));
    };
  });
</script>

<div class="stack">
  <div bind:this={content}>
    {#each toasts as toast (toast.id)}
      <article class="toast" role="alert">
        <button class="close" aria-label={t.dismiss} onclick={() => remove(toast.id)}>×</button>
        {#if toast.title}<h2>{toast.title}</h2>{/if}
        <p>{toast.message}</p>
        {#if toast.image_data}<img src={toast.image_data} alt="" />{/if}
        {#if toast.actions.length}
          <div class="actions">
            {#each toast.actions as a}
              {#if a.reply}
                <form onsubmit={(e) => submitReply(e, toast, a.action)}>
                  <input name="reply" maxlength="1000" autocomplete="off" aria-label={a.title} placeholder={t.replyPlaceholder} />
                  <button>{a.title}</button>
                </form>
              {:else}
                <button onclick={() => press(toast, a.action)}>{a.title}</button>
              {/if}
            {/each}
          </div>
        {/if}
      </article>
    {/each}
  </div>
</div>

<style>
  :root {
    --bg: #ffffff;
    --fg: #1c1f24;
    --muted: #5c6470;
    --border: #c9ced6;
    --accent: #03a9f4;
    font-family: system-ui, sans-serif;
    font-size: 14px;
    color: var(--fg);
  }
  @media (prefers-color-scheme: dark) {
    :root {
      --bg: #26292e;
      --fg: #e8eaed;
      --muted: #9aa0a8;
      --border: #3c4048;
    }
  }
  :global(body) {
    margin: 0;
    background: var(--bg);
    overflow: hidden;
  }
  .stack {
    display: flex;
    flex-direction: column;
    max-height: 100vh;
    overflow-y: auto;
  }
  .toast {
    position: relative;
    padding: 12px 36px 12px 14px;
    border-bottom: 1px solid var(--border);
    border-left: 4px solid var(--accent);
  }
  h2 {
    font-size: 1rem;
    margin: 0 0 4px;
  }
  p {
    margin: 0;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  img {
    display: block;
    max-width: 100%;
    max-height: 200px;
    margin-top: 8px;
    border-radius: 4px;
  }
  .actions {
    display: flex;
    gap: 8px;
    margin-top: 10px;
    flex-wrap: wrap;
  }
  form {
    display: flex;
    flex: 1 0 100%;
    gap: 8px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--bg);
    color: var(--fg);
    font: inherit;
  }
  button {
    font: inherit;
    cursor: pointer;
  }
  .actions button {
    padding: 6px 12px;
    border: 0;
    border-radius: 6px;
    background: var(--accent);
    color: #fff;
    font-weight: 600;
  }
  .close {
    position: absolute;
    top: 6px;
    right: 8px;
    border: 0;
    background: none;
    color: var(--muted);
    font-size: 1.2rem;
    line-height: 1;
  }
  button:focus-visible,
  input:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>
