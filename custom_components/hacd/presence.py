"""Whether the app is connected; takes its last values out of HA when it is not.

mobile_app has no timeout and no event for a lost push channel, so this looks at it regularly.
"""

from __future__ import annotations

from collections.abc import Callable, Iterator
from datetime import datetime, timedelta

from homeassistant.const import STATE_UNAVAILABLE
from homeassistant.core import HomeAssistant, State, callback
from homeassistant.helpers import entity_registry as er
from homeassistant.helpers.dispatcher import async_dispatcher_send
from homeassistant.util import dt as dt_util

from .const import CAPABILITIES_UNIQUE_ID, MOBILE_APP

CHECK_EVERY = timedelta(seconds=15)
# Longer than an app restart or a short network drop.
GRACE = timedelta(seconds=60)


class Presence:
    def __init__(self, hass: HomeAssistant, webhook_id: str) -> None:
        self.hass = hass
        self.webhook_id = webhook_id
        self.online: bool | None = None
        self.on_change: Callable[[], None] | None = None
        self._lost_at: datetime | None = None

    @property
    def _has_channel(self) -> bool | None:
        """None if mobile_app does not tell (its internal data may change with HA)."""
        channels = self.hass.data.get(MOBILE_APP, {}).get("push_channel")
        return None if channels is None else self.webhook_id in channels

    def _live_sensors(self) -> Iterator[tuple[er.RegistryEntry, State]]:
        # Not the capabilities: without their attributes the integration loses its entities.
        skip = f"{self.webhook_id}_{CAPABILITIES_UNIQUE_ID}"
        for entry in er.async_get(self.hass).entities.values():
            if (
                entry.platform == MOBILE_APP
                and entry.domain in ("sensor", "binary_sensor")
                and entry.unique_id.startswith(f"{self.webhook_id}_")
                and entry.unique_id != skip
                and (state := self.hass.states.get(entry.entity_id))
                and state.state != STATE_UNAVAILABLE
            ):
                yield entry, state

    @callback
    def check(self, _now: datetime | None = None) -> None:
        has_channel = self._has_channel
        if has_channel is None:
            return
        if has_channel:
            self._lost_at = None
            self._set(True)
            return
        if self.online is False:
            return
        now = dt_util.utcnow()
        self._lost_at = self._lost_at or now
        live = list(self._live_sensors())
        if live:
            if now - self._lost_at < GRACE:
                return
            if any(state.last_reported > self._lost_at for _, state in live):
                # Still sending, only the channel is gone.
                self._lost_at = now
                return
        for entry, _ in live:
            self._mark_unavailable(entry)
        self._set(False)

    def _mark_unavailable(self, entry: er.RegistryEntry) -> None:
        """The same way mobile_app applies an update from the app."""
        pending = self.hass.data[MOBILE_APP].get("pending_updates", {}).get(entry.domain)
        if pending is None:
            return
        pending[entry.unique_id] = {"state": STATE_UNAVAILABLE}
        async_dispatcher_send(
            self.hass, f"{MOBILE_APP}_sensor_update-{entry.domain}-{entry.unique_id}"
        )

    def _set(self, online: bool) -> None:
        if online != self.online:
            self.online = online
            if self.on_change:
                self.on_change()
