<script lang="ts">
  // Assist: type or speak a sentence, Home Assistant answers. The window forgets everything when it closes.
  import { Channel, invoke } from "@tauri-apps/api/core";
  import { mdiMicrophone, mdiStop, mdiVolumeHigh, mdiVolumeOff } from "@mdi/js";
  import { onMount, tick, untrack } from "svelte";
  import { listen } from "./events";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";

  let { voice }: { voice: number } = $props();

  type Line = { mine: boolean; text: string; failed?: boolean };
  // Mirrors `Answer` (ha/assist.rs).
  type Answer = { text: string; failed: boolean; conversation_id: string | null };

  let lines = $state<Line[]>([]);
  let text = $state("");
  let busy = $state(false);
  /** The microphone is open. */
  let listening = $state(false);
  /** A spoken question runs, from the first word to the answer. */
  let talking = $state(false);
  let speak = $state(false);
  invoke<boolean>("get_assist_speak").then((on) => (speak = on));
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

  /** Rust records and streams; the channel delivers the recognized sentence before the answer is there. */
  async function talk() {
    if (talking) return;
    talking = listening = true;
    const onHeard = new Channel<string>();
    onHeard.onmessage = (sentence) => {
      listening = false;
      add({ mine: true, text: sentence });
    };
    try {
      const a = await invoke<Answer>("ask_by_voice", { conversationId, onHeard });
      conversationId = a.conversation_id;
      add({ mine: false, text: a.text || t.assistDone, failed: a.failed });
    } catch (e) {
      const [code] = String(e).split(":");
      add({ mine: false, text: t.voiceErrors[code] ?? String(e), failed: true });
    }
    talking = listening = false;
  }

  function mic() {
    if (!listening) return talk();
    listening = false;
    invoke("stop_listening");
  }

  // Runs again whenever the voice hotkey raised the counter.
  $effect(() => {
    if (voice > 0) untrack(talk);
  });

  // The answer itself is on screen already, only reading it aloud failed.
  onMount(() => {
    const unlisten = listen<string>("speech-failed", (e) => add({ mine: false, text: t.voiceSpeechFailed + e.payload, failed: true }));
    return () => void unlisten.then((f) => f());
  });

  const toggleSpeak = () => {
    speak = !speak;
    invoke("set_assist_speak", { enabled: speak }).catch((e) => add({ mine: false, text: String(e), failed: true }));
  };

  const keydown = (ev: KeyboardEvent) => ev.key === "Escape" && invoke("close_popup");
</script>

<svelte:window onkeydown={keydown} />

<main>
  <form onsubmit={ask}>
    <!-- svelte-ignore a11y_autofocus -->
    <input autofocus bind:value={text} maxlength="1000" aria-label={t.assist} placeholder={t.assistPlaceholder} autocomplete="off" />
    <button type="button" class:listening aria-pressed={listening} aria-label={listening ? t.voiceStop : t.voiceStart} title={listening ? t.voiceStop : t.voiceStart} disabled={talking && !listening} onclick={mic}>
      <Icon path={listening ? mdiStop : mdiMicrophone} />
    </button>
    <button type="button" class="secondary" aria-pressed={speak} aria-label={t.voiceSpeak} title={speak ? t.voiceSpeakOn : t.voiceSpeakOff} onclick={toggleSpeak}>
      <Icon path={speak ? mdiVolumeHigh : mdiVolumeOff} />
    </button>
  </form>
  <div class="log" bind:this={log} role="log" aria-label={t.assist}>
    {#each lines as line}
      <p class:mine={line.mine} class:failed={line.failed}>{line.text}</p>
    {/each}
    {#if listening}<p class="wait" role="status">{t.voiceListening}</p>{:else if busy || talking}<p class="wait">…</p>{/if}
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
  form {
    display: flex;
    gap: var(--space-2);
  }
  form button {
    display: grid;
    place-items: center;
    flex: none;
    width: 44px;
    height: 44px;
    padding: 0;
  }
  [aria-pressed="true"].secondary {
    color: var(--accent);
    border-color: var(--accent);
  }
  .listening {
    background: var(--err);
  }
  form input {
    width: 100%;
    height: 44px;
    font-size: var(--font-lg);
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
