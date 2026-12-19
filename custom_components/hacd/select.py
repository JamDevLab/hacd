"""Pick the default audio output."""

from __future__ import annotations

from homeassistant.components.select import SelectEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .const import DOMAIN
from .entity import HacdEntity


class AudioOutput(HacdEntity, SelectEntity):
    _attr_assumed_state = True

    def __init__(self, pc) -> None:
        super().__init__(pc, "audio_output")
        self._attr_options = pc.audio_outputs
        self._attr_current_option = None

    async def async_select_option(self, option: str) -> None:
        await self.pc.send("command_audio_output", {"name": option})
        self._attr_current_option = option
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    if "command_audio_output" in pc.commands and pc.audio_outputs:
        add([AudioOutput(pc)])
