<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { joinArgs, parseArgs } from "./args";
  import { t } from "./i18n";
  import { guardUnsaved } from "./unsaved.svelte";
  import { slug } from "./slug";
  import YamlExample from "./YamlExample.svelte";
  import { commandYaml } from "./commandYaml";
  import FilterBox from "./FilterBox.svelte";
  import { matches } from "./filter";
  import Icon from "./Icon.svelte";
  import { mdiDeleteOutline, mdiPlus } from "@mdi/js";

  let { deviceName }: { deviceName: string } = $props();
  const service = $derived("notify.mobile_app_" + slug(deviceName));

  // Mirrors `EnabledCommands` / `CustomAction` in src-tauri/src/actions/mod.rs.
  type Enabled = Record<string, boolean>;
  const builtins: { key: string; label: string; message: string; more?: string }[] = [
    { key: "lock", label: t.builtins.lock, message: "command_lock" },
    { key: "sleep", label: t.builtins.sleep, message: "command_sleep" },
    { key: "shutdown", label: t.builtins.shutdown, message: "command_shutdown" },
    { key: "restart", label: t.builtins.restart, message: "command_restart" },
    { key: "volume", label: t.builtins.volume, message: "command_volume" },
    { key: "mute", label: t.builtins.mute, message: "command_mute" },
    { key: "unmute", label: t.builtins.unmute, message: "command_unmute" },
    { key: "media", label: t.builtins.media, message: "command_media_play_pause", more: "_next, _previous, _stop" },
    { key: "monitor_off", label: t.builtins.monitorOff, message: "command_monitor_off" },
    { key: "hibernate", label: t.builtins.hibernate, message: "command_hibernate" },
    { key: "logoff", label: t.builtins.logoff, message: "command_logoff" },
    { key: "resend_sensors", label: t.builtins.resendSensors, message: "command_resend_sensors" },
    { key: "sound", label: t.builtins.sound, message: "command_play_sound", more: "command_stop_sound, command_tts" },
    { key: "audio_output", label: t.builtins.audioOutput, message: "command_audio_output" },
    { key: "audio_input", label: t.builtins.audioInput, message: "command_audio_input" },
    { key: "app_volume", label: t.builtins.appVolume, message: "command_app_volume" },
    { key: "brightness", label: t.builtins.brightness, message: "command_brightness" },
    { key: "keep_awake", label: t.builtins.keepAwake, message: "command_keep_awake", more: "_allow_sleep" },
    { key: "open_url", label: t.builtins.openUrl, message: "command_open_url" },
  ];
  // Args are edited as one line; the rows hold the text, Rust gets the parsed list (double quotes group words).
  type CustomRow = { id: string; program: string; args: string };
  let enabled = $state<Enabled>({});
  let custom = $state<CustomRow[]>([]);
  let query = $state("");
  let onlyOn = $state(false);
  const shown = $derived(builtins.filter((b) => (!onlyOn || enabled[b.key]) && matches(query, b.label, b.message, b.more ?? "")));
  const customShown = $derived((!onlyOn || custom.length > 0) && matches(query, t.customProgramsTitle, "command_run", ...custom.flatMap((c) => [c.id, c.program])));
  let commandsError = $state("");
  let commandsSaved = $state(false);

  // Built-ins save alone, so an unfinished custom row cannot block them; a failed save undoes the click.
  async function saveEnabled(key: string) {
    commandsError = "";
    commandsSaved = false;
    try {
      await invoke("set_enabled_commands", { enabled });
    } catch (e) {
      enabled[key] = !enabled[key];
      commandsError = String(e);
    }
  }

  const guard = guardUnsaved(() => custom, saveCommands);

  async function saveCommands() {
    commandsError = "";
    commandsSaved = false;
    try {
      await invoke("set_commands_config", {
        config: {
          enabled,
          custom: custom.map((c) => ({
            id: c.id.trim(),
            program: c.program.trim(),
            args: parseArgs(c.args),
          })),
        },
      });
      guard.mark();
      commandsSaved = true;
      return true;
    } catch (e) {
      commandsError = String(e);
      return false;
    }
  }

  onMount(() => {
    invoke<{ enabled: Enabled; custom: { id: string; program: string; args: string[] }[] }>(
      "get_commands_config",
    ).then((c) => {
      enabled = c.enabled;
      custom = c.custom.map((x) => ({ ...x, args: joinArgs(x.args) }));
      guard.mark();
    });
  });
</script>

<h1>{t.pcCommands}</h1>
<FilterBox bind:value={query} bind:onlyOn label={t.filterCommands} empty={!shown.length && !customShown} />
<section class="card wide" hidden={!shown.length}>
  <p class="hint">
    {t.pcCommandsHintBefore} <code>notify.mobile_app_&lt;device&gt;</code>
    {t.pcCommandsHintAfter}
  </p>
  <ul class="list">
    {#each shown as b (b.key)}
      <li>
        <label class="check">
          <input type="checkbox" bind:checked={enabled[b.key]} onchange={() => saveEnabled(b.key)} />
          <span class="name">{b.label}</span>
        </label>
        <small class="msg"><code>{b.message}</code>{#if b.more}, <code>{b.more}</code>{/if}</small>
        <YamlExample hint={t.exampleHint} examples={commandYaml(service, b.message, "")} note={t.exampleNotes[b.message]} />
      </li>
    {/each}
  </ul>
</section>

<!-- Hidden, not removed: unsaved rows must survive a search. -->
<section class="card wide" hidden={!customShown && !commandsError}>
  <h2>{t.customProgramsTitle}</h2>
  <p class="hint">
    {t.customProgramsHintBefore} <code>command_run</code> {t.customProgramsHintMiddle} <code>data.id</code>.
    {t.customProgramsHintAfter}
  </p>
  {#each custom as c, i}
    <div class="custom" role="group" aria-label={t.customCommand(i + 1)}>
      <label>{t.id} <input bind:value={c.id} placeholder="backup" /></label>
      <label>{t.program} <input bind:value={c.program} placeholder="C:\Tools\backup.exe" /></label>
      <label>{t.arguments} <input bind:value={c.args} /></label>
      <div class="tools">
        <YamlExample hint={t.exampleHint} examples={commandYaml(service, "command_run", c.id.trim() || "backup")} note={t.exampleNotes.command_run} />
        <button
          type="button"
          class="secondary"
          title={t.removeCustomCommand(i + 1)}
          aria-label={t.removeCustomCommand(i + 1)}
          onclick={() => (custom = custom.filter((_, j) => j !== i))}
        >
          <Icon path={mdiDeleteOutline} />
        </button>
      </div>
    </div>
  {/each}
  <div class="actions">
    <button type="button" class="secondary add" onclick={() => (custom = [...custom, { id: "", program: "", args: "" }])}>
      <Icon path={mdiPlus} />{t.addCustomCommand}
    </button>
    <button type="button" onclick={saveCommands}>{t.saveCustomCommands}</button>
  </div>
  {#if commandsError}<p class="error-text" role="alert">{commandsError}</p>{/if}
  {#if commandsSaved}<p class="hint" role="status">{t.saved}</p>{/if}
</section>

<style>
  .list {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 380px), 1fr));
    column-gap: calc(2 * var(--space-6));
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .list li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    column-gap: var(--space-3);
    align-items: center;
    padding: var(--space-2) 0;
    border-top: 1px solid var(--border);
  }
  .list li > :global(button) {
    grid-column: 2;
    grid-row: 1 / span 2;
  }
  .msg {
    grid-column: 1;
    margin-left: calc(var(--space-2) + 16px);
    overflow-wrap: anywhere;
  }
  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .custom {
    display: grid;
    grid-template-columns: 1fr 2fr 2fr auto;
    gap: var(--space-2);
    align-items: end;
    padding: var(--space-3) 0;
    border-top: 1px solid var(--border);
  }
  .custom label {
    font-weight: 400;
    font-size: var(--font-sm);
    color: var(--muted);
  }
  .custom input {
    width: 100%;
  }
  .tools {
    display: flex;
    gap: var(--space-1);
  }
  .actions {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
  .add {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  @media (max-width: 640px) {
    .custom {
      grid-template-columns: 1fr;
    }
  }
</style>
