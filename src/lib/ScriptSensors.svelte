<script lang="ts">
  // Editor for sensors fed by the user's own programs; Rust validates and runs them (no shell).
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { joinArgs, parseArgs } from "./args";
  import Help from "./Help.svelte";
  import { t } from "./i18n";
  import { examplesFor, type ScriptExample } from "./scriptExamples";
  import { sensorText } from "./sensorValue";
  import type { SensorValue } from "./types";
  import { guardUnsaved } from "./unsaved.svelte";

  type Script = { id: string; name: string; program: string; args: string[]; interval_secs: number; unit: string; enabled: boolean };
  type Row = Script & { argLine: string; fresh: boolean };

  let { values, active = $bindable(false) }: { values: Map<string, SensorValue>; active: boolean } = $props();
  let rows = $state<Row[]>([]);
  // Tells the page whether any of them is switched on.
  $effect(() => {
    active = rows.some((r) => r.enabled);
  });
  let error = $state("");
  let saved = $state(false);
  let open = $state(false);
  const guard = guardUnsaved(() => rows, save);

  // Mirrors `TestRun` (sensors/script_runner.rs).
  type TestRun =
    | { result: "ok"; state: SensorValue["state"] }
    | { result: "no_value" | "not_found" | "timeout" }
    | { result: "not_started"; reason: string }
    | { result: "failed"; code: number | null };
  /** Last test; without `text` it is still running. */
  let test = $state<{ row: Row; text?: string; ok?: boolean } | null>(null);

  function testText(r: TestRun, unit: string): string {
    switch (r.result) {
      case "ok": return t.scriptTestOk(`${r.state}${unit ? " " + unit : ""}`);
      case "not_started": return t.scriptTestNotStarted(r.reason);
      case "failed": return t.scriptTestFailed(r.code);
      default: return t.scriptTestErrors[r.result];
    }
  }

  async function runTest(row: Row) {
    test = { row };
    try {
      const r = await invoke<TestRun>("test_script_sensor", { program: row.program, args: parseArgs(row.argLine) });
      test = { row, text: testText(r, row.unit), ok: r.result === "ok" };
    } catch (e) {
      test = { row, text: String(e), ok: false };
    }
  }

  onMount(async () => {
    const list = await invoke<Script[]>("get_script_sensors");
    rows = list.map((s) => ({ ...s, argLine: joinArgs(s.args), fresh: false }));
    guard.mark();
  });

  const slug = (name: string) => name.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "").slice(0, 32) || "script";

  const examples = examplesFor(navigator.userAgent);

  function add(example?: ScriptExample) {
    const name = example ? t.scriptExamples[example.key] : "";
    const taken = new Set(rows.map((r) => r.id));
    const base = slug(name);
    let id = base;
    for (let n = 2; taken.has(id); n++) id = `${base.slice(0, 28)}_${n}`;
    const { program = "", args = [], interval_secs = 60 } = example ?? {};
    rows.push({ id, name, program, args, argLine: joinArgs(args), fresh: true, interval_secs, unit: "", enabled: true });
  }

  function addExample(e: Event & { currentTarget: HTMLSelectElement }) {
    const example = examples.find((x) => x.key === e.currentTarget.value);
    e.currentTarget.value = "";
    if (example) add(example);
  }

  async function save() {
    error = "";
    saved = false;
    // Only new rows take their id from the name; saved ones keep it (the HA entity must not change).
    const list = rows.map(({ argLine, fresh, ...r }) => ({ ...r, args: parseArgs(argLine) }));
    try {
      await invoke("set_script_sensors", { list });
      for (const r of rows) r.fresh = false;
      guard.mark();
      saved = true;
      return true;
    } catch (e) {
      error = String(e);
      open = true;
      return false;
    }
  }
</script>

<details class="card" bind:open>
  <summary>{t.scriptSensors}</summary>
  {#each rows as r, i}
    <div class="script">
      <label class="check"><input type="checkbox" bind:checked={r.enabled} />{t.scriptEnabled}{#if r.enabled && !r.fresh}<small>{sensorText(values.get(`script_${r.id}`))}</small>{/if}</label>
      <input bind:value={r.name} placeholder={t.scriptName} aria-label={t.scriptName} oninput={() => { if (r.fresh) r.id = slug(r.name) + (rows.some((o, j) => j !== i && o.id === slug(r.name)) ? `_${i + 1}` : ""); }} />
      <input bind:value={r.program} placeholder={t.scriptProgram} aria-label={t.scriptProgram} />
      <input bind:value={r.argLine} placeholder={t.scriptArgs} aria-label={t.scriptArgs} />
      <div class="line">
        <label>{t.scriptInterval}<input type="number" min="10" max="86400" bind:value={r.interval_secs} /></label>
        <label>{t.scriptUnit}<input bind:value={r.unit} maxlength="16" /></label>
        <button type="button" class="secondary" disabled={!r.program || (test !== null && !test.text)} onclick={() => runTest(r)}>{t.scriptTest}</button>
        <button type="button" class="secondary" onclick={() => rows.splice(i, 1)}>{t.scriptRemove}</button>
      </div>
      <p class={test?.ok === false ? "error-text" : "hint"} role="status">{test?.row === r ? (test.text ?? t.scriptTestRunning) : ""}</p>
    </div>
  {/each}
  <div class="line">
    <button type="button" class="secondary" onclick={() => add()}>{t.scriptAdd}</button>
    {#if examples.length}
      <select aria-label={t.scriptExample} onchange={addExample}>
        <option value="">{t.scriptExample}</option>
        {#each examples as x}<option value={x.key}>{t.scriptExamples[x.key]}</option>{/each}
      </select>
    {/if}
    <button type="button" onclick={save}>{t.save}</button>
    <Help text={examples.length ? `${t.scriptSensorsHint} ${t.scriptExampleHint}` : t.scriptSensorsHint} about={t.scriptSensors} />
    {#if saved}<small role="status">{t.saved}</small>{/if}
  </div>
  {#if error}<p class="error-text" role="alert">{error}</p>{/if}
</details>

<style>
  .check small {
    margin-left: auto;
  }
  .script p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .script p:empty {
    display: none;
  }
  .script {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
    padding-bottom: var(--space-3);
    border-bottom: 1px solid var(--border);
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }
</style>
