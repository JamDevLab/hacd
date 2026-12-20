"""One media player: transport keys and volume as commands, state from the app's sensors."""

from __future__ import annotations

from functools import reduce
from operator import or_

from homeassistant.components.media_player import (
    MediaPlayerEntity,
    MediaPlayerEntityFeature as F,
    MediaPlayerState,
)
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import Event, EventStateChangedData, HomeAssistant, callback
from homeassistant.helpers.entity_platform import AddEntitiesCallback
from homeassistant.helpers.event import async_track_state_change_event

from .const import DOMAIN
from .entity import HacdEntity

# command -> feature it gives
FEATURES = {
    "command_media_play_pause": F.PLAY | F.PAUSE,
    "command_media_next": F.NEXT_TRACK,
    "command_media_previous": F.PREVIOUS_TRACK,
    "command_media_stop": F.STOP,
    "command_volume": F.VOLUME_SET,
    "command_mute": F.VOLUME_MUTE,
}
STATES = {
    "playing": MediaPlayerState.PLAYING,
    "paused": MediaPlayerState.PAUSED,
    "idle": MediaPlayerState.IDLE,
}


class PcMediaPlayer(HacdEntity, MediaPlayerEntity):
    _attr_assumed_state = True

    def __init__(self, pc) -> None:
        super().__init__(pc, "media_player")
        self._attr_supported_features = reduce(
            or_, (f for c, f in FEATURES.items() if c in pc.commands), F(0)
        )

    async def async_added_to_hass(self) -> None:
        ids = [
            i
            for i in (
                self.pc.sensor_id("now_playing"),
                self.pc.sensor_id("volume_level"),
                self.pc.sensor_id("volume_muted", "binary_sensor"),
            )
            if i
        ]

        @callback
        def changed(_: Event[EventStateChangedData]) -> None:
            self.async_schedule_update_ha_state(True)

        if ids:
            self.async_on_remove(async_track_state_change_event(self.hass, ids, changed))
        self._refresh()

    def _state(self, entity_id: str | None):
        return self.hass.states.get(entity_id) if entity_id else None

    def _refresh(self) -> None:
        playing = self._state(self.pc.sensor_id("now_playing"))
        attrs = playing.attributes if playing else {}
        self._attr_state = STATES.get(playing.state) if playing else None
        self._attr_media_title = attrs.get("media_title")
        self._attr_media_artist = attrs.get("media_artist")
        self._attr_media_album_name = attrs.get("media_album")
        self._attr_media_duration = attrs.get("media_duration")
        self._attr_app_name = attrs.get("app")
        level = self._state(self.pc.sensor_id("volume_level"))
        if level and level.state.replace(".", "", 1).isdigit():
            self._attr_volume_level = float(level.state) / 100
        muted = self._state(self.pc.sensor_id("volume_muted", "binary_sensor"))
        if muted and muted.state in ("on", "off"):
            self._attr_is_volume_muted = muted.state == "on"

    async def async_update(self) -> None:
        self._refresh()

    async def async_media_play_pause(self) -> None:
        await self.pc.send("command_media_play_pause")

    # Play and pause are the same key; send it only when the state says it changes something.
    async def async_media_play(self) -> None:
        if self.state != MediaPlayerState.PLAYING:
            await self.async_media_play_pause()

    async def async_media_pause(self) -> None:
        if self.state != MediaPlayerState.PAUSED:
            await self.async_media_play_pause()

    async def async_media_next_track(self) -> None:
        await self.pc.send("command_media_next")

    async def async_media_previous_track(self) -> None:
        await self.pc.send("command_media_previous")

    async def async_media_stop(self) -> None:
        await self.pc.send("command_media_stop")

    async def async_set_volume_level(self, volume: float) -> None:
        await self.pc.send("command_volume", {"level": round(volume * 100)})

    async def async_mute_volume(self, mute: bool) -> None:
        await self.pc.send("command_mute" if mute else "command_unmute")


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    if pc.commands & FEATURES.keys():
        add([PcMediaPlayer(pc)])
