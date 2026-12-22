"""Pick the default audio output and microphone."""

from __future__ import annotations

from homeassistant.components.select import SelectEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .const import DOMAIN
from .entity import HacdEntity


class AudioDevice(HacdEntity, SelectEntity):
    _attr_assumed_state = True

    def __init__(self, pc, key: str, options: list[str]) -> None:
        super().__init__(pc, key)
        self._command = f"command_{key}"
        self._attr_options = options
        self._attr_current_option = None

    async def async_select_option(self, option: str) -> None:
        await self.pc.send(self._command, {"name": option})
        self._attr_current_option = option
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    devices = {"audio_output": pc.audio_outputs, "audio_input": pc.audio_inputs}
    add(
        AudioDevice(pc, key, options)
        for key, options in devices.items()
        if f"command_{key}" in pc.commands and options
    )
