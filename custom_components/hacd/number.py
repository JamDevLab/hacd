"""The sliders for volume and screen brightness."""

from __future__ import annotations

from homeassistant.components.number import NumberEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.const import PERCENTAGE
from homeassistant.core import Event, EventStateChangedData, HomeAssistant, callback
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.helpers.event import async_track_state_change_event

from .const import DOMAIN
from .entity import HacdEntity


class Level(HacdEntity, NumberEntity):
    _attr_assumed_state = True
    _attr_native_min_value = 0
    _attr_native_max_value = 100
    _attr_native_step = 1
    _attr_native_unit_of_measurement = PERCENTAGE

    def __init__(self, pc, key: str) -> None:
        super().__init__(pc, key)
        self._command = f"command_{key}"
        self._attr_native_value = None

    async def async_added_to_hass(self) -> None:
        # The app has no sensor for the brightness, so that slider keeps the last value sent.
        sensor = self.pc.sensor_id("volume_level") if self._command == "command_volume" else None
        if not sensor:
            return

        @callback
        def changed(_: Event[EventStateChangedData]) -> None:
            self._attr_native_value = self.pc.volume()
            self.async_write_ha_state()

        self._attr_assumed_state = False
        self._attr_native_value = self.pc.volume()
        self.async_on_remove(async_track_state_change_event(self.hass, sensor, changed))

    async def async_set_native_value(self, value: float) -> None:
        await self.pc.send(self._command, {"level": int(value)})
        self._attr_native_value = value
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    add(Level(pc, key) for key in ("volume", "brightness") if f"command_{key}" in pc.commands)
