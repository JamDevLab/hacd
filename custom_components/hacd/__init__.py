"""HA Companion Desktop: the commands a PC accepts as entities, and whether it is online."""

from __future__ import annotations

from homeassistant.config_entries import ConfigEntry
from homeassistant.const import Platform
from homeassistant.core import Event, EventStateChangedData, HomeAssistant, callback
from homeassistant.exceptions import ConfigEntryNotReady
from homeassistant.helpers.event import async_track_state_change_event

from .const import CONF_MAC, CONF_MOBILE_APP_ENTRY, DOMAIN
from .pc import PcDevice

PLATFORMS = [
    Platform.BINARY_SENSOR,
    Platform.BUTTON,
    Platform.MEDIA_PLAYER,
    Platform.NUMBER,
    Platform.SELECT,
    Platform.SWITCH,
]


async def async_setup_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
    mobile = hass.config_entries.async_get_entry(entry.data[CONF_MOBILE_APP_ENTRY])
    if mobile is None:
        return False
    pc = PcDevice(hass, mobile, entry.data.get(CONF_MAC))
    watched = pc.capabilities_entity_id
    if watched is None:
        raise ConfigEntryNotReady("The app has not reported its commands yet")
    if pc.mac != entry.data.get(CONF_MAC):
        hass.config_entries.async_update_entry(entry, data={**entry.data, CONF_MAC: pc.mac})
    hass.data.setdefault(DOMAIN, {})[entry.entry_id] = pc

    @callback
    def changed(event: Event[EventStateChangedData]) -> None:
        # The user switched a command on or off in the app: rebuild the entities.
        if pc.capabilities_differ(event.data["new_state"]):
            hass.config_entries.async_schedule_reload(entry.entry_id)

    entry.async_on_unload(async_track_state_change_event(hass, [watched], changed))
    await hass.config_entries.async_forward_entry_setups(entry, PLATFORMS)
    return True


async def async_unload_entry(hass: HomeAssistant, entry: ConfigEntry) -> bool:
    ok = await hass.config_entries.async_unload_platforms(entry, PLATFORMS)
    if ok:
        hass.data[DOMAIN].pop(entry.entry_id)
    return ok
