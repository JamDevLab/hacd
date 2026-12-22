"""Online: whether the app on the PC is connected to Home Assistant."""

from __future__ import annotations

from homeassistant.components.binary_sensor import BinarySensorDeviceClass, BinarySensorEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.helpers.event import async_track_time_interval

from .const import DOMAIN
from .entity import HacdEntity
from .pc import PcDevice
from .presence import CHECK_EVERY, Presence


class Online(HacdEntity, BinarySensorEntity):
    _attr_device_class = BinarySensorDeviceClass.CONNECTIVITY
    _attr_should_poll = False

    def __init__(self, pc: PcDevice, presence: Presence) -> None:
        super().__init__(pc, "online")
        self._presence = presence

    @property
    def is_on(self) -> bool | None:
        return self._presence.online

    async def async_added_to_hass(self) -> None:
        self._presence.on_change = self.async_write_ha_state
        self.async_on_remove(lambda: setattr(self._presence, "on_change", None))


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    presence = Presence(hass, pc.webhook_id)
    presence.check()
    add([Online(pc, presence)])
    # Not tied to the entity: the values are also cleared when the user disabled "Online".
    entry.async_on_unload(async_track_time_interval(hass, presence.check, CHECK_EVERY))
