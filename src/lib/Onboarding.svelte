<script lang="ts">
  // First start: four steps with a live example of the quick panel next to them.
  import { invoke } from "@tauri-apps/api/core";
  import icon from "../../docs/icon.svg";
  import trayWhite from "../../docs/tray-icon.svg";
  import ConnectionPage from "./ConnectionPage.svelte";
  import { t } from "./i18n";
  import OnboardingFeatures from "./OnboardingFeatures.svelte";
  import OnboardingPreview from "./OnboardingPreview.svelte";
  import type { Info, PageId, TrayIconStyle } from "./types";

  let { info, onconnected, onfinish }: { info: Info; onconnected: () => void; onfinish: (page: PageId) => void } = $props();

  let step = $state(0);
  /* svelte-ignore state_referenced_locally */
  let autostart = $state(info.autostart);
  /* svelte-ignore state_referenced_locally */
  let trayIcon = $state<TrayIconStyle>(info.tray_icon);
  let error = $state("");

  const save = (command: string, args: Record<string, unknown>) => {
    error = "";
    invoke(command, args).catch((e) => (error = String(e)));
  };
  function connected() {
    onconnected();
    step = 2;
  }
</script>

<div class="onboarding">
  <main>
    <header>
      <img src={icon} alt="" width="40" height="40" />
      <small>{t.onboardingStep(step + 1, 4)}</small>
      {#if step < 3}<button type="button" class="secondary" onclick={() => onfinish(step < 2 && !info.configured ? "connection" : "overview")}>{t.onboardingSkip}</button>{/if}
    </header>

    {#if step === 0}
      <h1>{t.onboardingWelcome}</h1>
      <p>{t.onboardingIntro}</p>
      <ul>
        {#each t.onboardingPoints as point}<li>{point}</li>{/each}
      </ul>
      <button type="button" onclick={() => (step = info.configured ? 2 : 1)}>{t.onboardingStart}</button>
    {:else if step === 1}
      <ConnectionPage {info} onconnected={connected} />
      <button type="button" class="secondary" onclick={() => (step = 0)}>{t.onboardingBack}</button>
    {:else if step === 2}
      <p role="status">{t.connectedOk}</p>
      <OnboardingFeatures {info} ondone={() => (step = 3)} />
    {:else}
      <h1>{t.onboardingReady}</h1>
      <section class="card">
        <label class="check"><input type="checkbox" bind:checked={autostart} onchange={() => save("set_autostart", { enabled: autostart })} />{t.startWithSystem}</label>
        <label>
          {t.trayIcon}
          <select bind:value={trayIcon} onchange={() => save("set_tray_icon", { style: trayIcon })}>
            <option value="color">{t.trayIconColor}</option>
            <option value="white">{t.trayIconWhite}</option>
          </select>
        </label>
        {#if error}<p class="error-text" role="alert">{error}</p>{/if}
      </section>
      <p>{t.onboardingNext}</p>
      <div class="next">
        <button type="button" onclick={() => onfinish("quickpanel")}>{t.onboardingCards}</button>
        <button type="button" class="secondary" onclick={() => onfinish("commands")}>{t.navCommands}</button>
        <button type="button" class="secondary" onclick={() => onfinish("overview")}>{t.navOverview}</button>
      </div>
    {/if}
  </main>
  <OnboardingPreview trayIcon={trayIcon === "white" ? trayWhite : icon} />
</div>

<style>
  .onboarding {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(300px, 400px);
    height: 100vh;
  }
  main {
    overflow-y: auto;
    padding: var(--space-6);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-6);
  }
  header small {
    flex: 1;
  }
  ul {
    margin: 0 0 var(--space-6);
    padding-left: var(--space-5);
    line-height: 1.8;
  }
  .next {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
