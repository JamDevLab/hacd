<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { t } from "./i18n";
  import { slug } from "./slug";
  import CommandExample from "./CommandExample.svelte";
  import Icon from "./Icon.svelte";
  import { mdiDeleteOutline, mdiPlus } from "@mdi/js";

  let { deviceName }: { deviceName: string } = $props();
  const service = $derived("notify.mobile_app_" + slug(deviceName));

  // Mirrors `EnabledCommands` / `CustomAction` in src-tauri/src/actions/mod.rs.
  type Enabled = Record<string, boolean>;
  const builtins: { key: string; label: string; message: string; data?: Record<string, string | number> }[] = [
    { key: "lock", label: t.builtins.lock, message: "command_lock" },
    { key: "sleep", label: t.builtins.sleep, message: "command_sleep" },
    { key: "shutdown", label: t.builtins.shutdown, message: "command_shutdown" },
    { key: "restart", label: t.builtins.restart, message: "command_restart" },
    { key: "volume", label: t.builtins.volume, message: "command_volume", data: { level: 30 } },
    { key: "mute", label: t.builtins.mute, message: "command_mute" },
    { key: "unmute", label: t.builtins.unmute, message: "command_unmute" },
    { key: "media", label: t.builtins.media, message: "command_media_play_pause" },
    { key: "monitor_off", label: t.builtins.monitorOff, message: "command_monitor_off" },
    { key: "hibernate", label: t.builtins.hibernate, message: "command_hibernate" },
    { key: "logoff", label: t.builtins.logoff, message: "command_logoff" },
    { key: "resend_sensors", label: t.builtins.resendSensors, message: "command_resend_sensors" },
    { key: "sound", label: t.builtins.sound, message: "command_play_sound", data: { url: "/local/chime.wav" } },
    { key: "open_url", label: t.builtins.openUrl, message: "command_open_url", data: { url: "https://www.home-assistant.io" } },
  ];
  // Args are edited as one line; the rows hold the text, Rust gets the split list.
  type CustomRow = { id: string; program: string; args: string };
  let enabled = $state<Enabled>({});
  let custom = $state<CustomRow[]>([]);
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

  async function saveCommands() {
    commandsError = "";
    commandsSaved = false;
    try {
      await invoke("set_commands_config", {
        config: {
          enabled,
          // shortcut: args are split on spaces, so one argument cannot contain a space; upgrade to one input per argument if needed.
          custom: custom.map((c) => ({
            id: c.id.trim(),
            program: c.program.trim(),
            args: c.args.split(" ").filter(Boolean),
          })),
        },
      });
      commandsSaved = true;
    } catch (e) {
      commandsError = String(e);
    }
  }

  onMount(() => {
    invoke<{ enabled: Enabled; custom: { id: string; program: string; args: string[] }[] }>(
      "get_commands_config",
    ).then((c) => {
      enabled = c.enabled;
      custom = c.custom.map((x) => ({ ...x, args: x.args.join(" ") }));
    });
  });
</script>

<h1>{t.pcCommands}</h1>
<section class="card">
  <p class="hint">
    {t.pcCommandsHintBefore} <code>notify.mobile_app_&lt;device&gt;</code>
    {t.pcCommandsHintAfter}
  </p>
  <ul class="list">
    {#each builtins as b}
      <li>
        <label class="check">
          <input type="checkbox" bind:checked={enabled[b.key]} onchange={() => saveEnabled(b.key)} />
          <span class="name">{b.label}</span>
        </label>
        <code class="msg">{b.message}</code>
        <CommandExample {service} message={b.message} data={b.data} />
      </li>
    {/each}
  </ul>
</section>

<section class="card">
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
        <CommandExample {service} message="command_run" data={{ id: c.id.trim() || "my_id" }} />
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
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .list li {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: var(--space-3);
    align-items: center;
    padding: var(--space-2) 0;
    border-top: 1px solid var(--border);
  }
  .list li:first-child {
    border-top: none;
  }
  .msg {
    color: var(--muted);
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
