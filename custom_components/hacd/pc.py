"""One PC: the mobile_app device, the notify service and the capabilities the app reports."""

from __future__ import annotations

import re
from typing import Any

from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant, State
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.device_registry import DeviceInfo
from homeassistant.util import slugify

from .const import CAPABILITIES_UNIQUE_ID, MOBILE_APP


_MAC = re.compile(r"(?:[0-9a-f]{2}:){5}[0-9a-f]{2}")


class PcDevice:
    def __init__(self, hass: HomeAssistant, mobile: ConfigEntry, known_mac: str | None = None) -> None:
        self.hass = hass
        self._mobile = mobile
        self.webhook_id: str = mobile.data["webhook_id"]
        self.name: str = mobile.data["device_name"]
        self.device_info = DeviceInfo(identifiers={(MOBILE_APP, mobile.data["device_id"])})
        self._seen = self._capabilities(self.state)
        # The sensor loses its attributes while the PC is off, when the address is needed.
        self.mac = self._mac(self.state) or known_mac

    def sensor_id(self, unique_id: str, domain: str = "sensor") -> str | None:
        """Entity id of one of the app's sensors, if HA knows it."""
        return er.async_get(self.hass).async_get_entity_id(
            domain, MOBILE_APP, f"{self.webhook_id}_{unique_id}"
        )

    def volume(self) -> float | None:
        """Volume in percent as the app reports it, None if it does not."""
        entity_id = self.sensor_id("volume_level")
        state = self.hass.states.get(entity_id) if entity_id else None
        known = state and state.state.replace(".", "", 1).isdigit()
        return float(state.state) if known else None

    @property
    def capabilities_entity_id(self) -> str | None:
        return self.sensor_id(CAPABILITIES_UNIQUE_ID)

    @property
    def state(self) -> State | None:
        entity_id = self.capabilities_entity_id
        return self.hass.states.get(entity_id) if entity_id else None

    @staticmethod
    def _capabilities(state: State | None) -> tuple[tuple[str, ...], ...]:
        attrs = state.attributes if state else {}
        # Apps before 0.4.1 do not send every list.
        return tuple(
            tuple(attrs.get(key, ())) for key in ("commands", "audio_outputs", "audio_inputs")
        )

    @staticmethod
    def _mac(state: State | None) -> str | None:
        mac = state.attributes.get("mac") if state else None
        return mac if isinstance(mac, str) and _MAC.fullmatch(mac) else None

    @property
    def commands(self) -> set[str]:
        return set(self._seen[0])

    @property
    def audio_outputs(self) -> list[str]:
        return list(self._seen[1])

    @property
    def audio_inputs(self) -> list[str]:
        return list(self._seen[2])

    def capabilities_differ(self, new_state: State | None) -> bool:
        # A removed or unavailable sensor says nothing about the commands: keep the entities.
        if new_state is None or "commands" not in new_state.attributes:
            return False
        return (
            self._capabilities(new_state) != self._seen
            or (self._mac(new_state) or self.mac) != self.mac
        )

    async def send(self, message: str, data: dict[str, Any] | None = None) -> None:
        payload: dict[str, Any] = {"message": message}
        if data:
            payload["data"] = data
        # Looked up per call: the PC can be renamed at any time.
        name = slugify(self._mobile.data["device_name"])
        service = f"{MOBILE_APP}_{name}"
        if any(
            slugify(other.data.get("device_name", "")) == name
            for other in self.hass.config_entries.async_entries(MOBILE_APP)
            if other.entry_id != self._mobile.entry_id
        ):
            # Devices with the same name share one service, which reaches only one of them.
            service = MOBILE_APP
            payload["target"] = [self.webhook_id]
        await self.hass.services.async_call("notify", service, payload, blocking=True)
