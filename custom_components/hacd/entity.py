"""Base entity: attached to the PC's mobile_app device, sends one command."""

from __future__ import annotations

from homeassistant.helpers.entity import Entity

from .pc import PcDevice


class HacdEntity(Entity):
    _attr_has_entity_name = True

    def __init__(self, pc: PcDevice, key: str) -> None:
        self.pc = pc
        self._attr_translation_key = key
        self._attr_unique_id = f"{pc.webhook_id}_hacd_{key}"
        self._attr_device_info = pc.device_info
