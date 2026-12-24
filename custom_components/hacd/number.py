"""The sliders for volume and screen brightness."""

from __future__ import annotations

from homeassistant.components.number import NumberEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.const import PERCENTAGE
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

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

    async def async_set_native_value(self, value: float) -> None:
        await self.pc.send(self._command, {"level": int(value)})
        self._attr_native_value = value
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    add(Level(pc, key) for key in ("volume", "brightness") if f"command_{key}" in pc.commands)
