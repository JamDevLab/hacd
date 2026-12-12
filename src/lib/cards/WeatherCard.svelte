<script lang="ts">
  // Display only: condition icon, temperature, humidity and wind from the weather entity.
  import {
    mdiWeatherCloudy, mdiWeatherFog, mdiWeatherHail, mdiWeatherLightning, mdiWeatherLightningRainy, mdiWeatherNight, mdiWeatherPartlyCloudy,
    mdiWeatherPouring, mdiWeatherRainy, mdiWeatherSnowy, mdiWeatherSnowyRainy, mdiWeatherSunny, mdiWeatherWindy,
  } from "@mdi/js";
  import Icon from "../Icon.svelte";
  import { stateLabel, t } from "../i18n";
  import { cardName, iconOf } from "./cards";
  import type { Card, Entity } from "../types";

  let { card, entity }: { card: Card; entity: Entity } = $props();

  // Condition names from HA core `weather/const.py`.
  const icons: Record<string, string> = {
    sunny: mdiWeatherSunny, "clear-night": mdiWeatherNight, partlycloudy: mdiWeatherPartlyCloudy, cloudy: mdiWeatherCloudy,
    rainy: mdiWeatherRainy, pouring: mdiWeatherPouring, snowy: mdiWeatherSnowy, "snowy-rainy": mdiWeatherSnowyRainy, fog: mdiWeatherFog,
    lightning: mdiWeatherLightning, "lightning-rainy": mdiWeatherLightningRainy, windy: mdiWeatherWindy, "windy-variant": mdiWeatherWindy, hail: mdiWeatherHail,
  };
  const num = (v: unknown) => (typeof v === "number" ? v : null);
  const temp = $derived(num(entity.attrs.temperature));
  const unit = $derived(typeof entity.attrs.temperature_unit === "string" ? entity.attrs.temperature_unit : "°");
  const humidity = $derived(num(entity.attrs.humidity));
  const wind = $derived(num(entity.attrs.wind_speed));
</script>

<div class="pcard">
  <span class="top">
    <Icon path={iconOf(card, icons[entity.state] ?? mdiWeatherPartlyCloudy)} size={24} />
    <strong class="temp">{temp === null ? "–" : `${Math.round(temp * 10) / 10}${unit}`}</strong>
  </span>
  <span class="name">{cardName(card, entity)}</span>
  <small>{stateLabel(entity.state)}{humidity === null ? "" : ` · ${humidity}%`}{wind === null ? "" : ` · ${t.windSpeed} ${Math.round(wind)}`}</small>
</div>

<style>
  .top {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  .temp {
    font-size: var(--font-xl);
  }
</style>
