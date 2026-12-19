"""Mute and keep-awake as switches (the state is what HA last sent)."""

from __future__ import annotations

from typing import Any

from homeassistant.components.switch import SwitchEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.helpers.restore_state import RestoreEntity

from .const import DOMAIN
from .entity import HacdEntity

# key: (message for on, message for off)
SWITCHES = {
    "mute": ("command_mute", "command_unmute"),
    "keep_awake": ("command_keep_awake", "command_allow_sleep"),
}


class CommandSwitch(HacdEntity, SwitchEntity, RestoreEntity):
    _attr_assumed_state = True

    def __init__(self, pc, key: str, on: str, off: str) -> None:
        super().__init__(pc, key)
        self._on, self._off = on, off
        self._attr_is_on = False

    async def async_added_to_hass(self) -> None:
        if (last := await self.async_get_last_state()) is not None:
            self._attr_is_on = last.state == "on"

    async def async_turn_on(self, **kwargs: Any) -> None:
        await self.pc.send(self._on)
        self._attr_is_on = True
        self.async_write_ha_state()

    async def async_turn_off(self, **kwargs: Any) -> None:
        await self.pc.send(self._off)
        self._attr_is_on = False
        self.async_write_ha_state()


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    add(
        CommandSwitch(pc, key, on, off)
        for key, (on, off) in SWITCHES.items()
        if on in pc.commands and off in pc.commands
    )
