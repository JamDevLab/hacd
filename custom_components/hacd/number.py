"""The volume slider."""

from __future__ import annotations

from homeassistant.components.number import NumberEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.const import PERCENTAGE
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .const import DOMAIN
from .entity import HacdEntity


class Volume(HacdEntity, NumberEntity):
    _attr_assumed_state = True
    _attr_native_min_value = 0
    _attr_native_max_value = 100
    _attr_native_step = 1
    _attr_native_unit_of_measurement = PERCENTAGE

    def __init__(self, pc) -> None:
        super().__init__(pc, "volume")
        self._attr_native_value = None

    async def async_set_native_value(self, value: float) -> None:
        await self.pc.send("command_volume", {"level": int(value)})
        self._attr_native_value = value
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    if "command_volume" in pc.commands:
        add([Volume(pc)])
