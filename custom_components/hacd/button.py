"""One button per enabled one-shot command, and one that wakes the PC over the network."""

from __future__ import annotations

import socket

from homeassistant.components.button import ButtonEntity
from homeassistant.config_entries import ConfigEntry
from homeassistant.core import HomeAssistant
from homeassistant.helpers.entity_platform import AddEntitiesCallback

from .const import DOMAIN
from .entity import HacdEntity

BUTTONS = {
    "lock": "command_lock",
    "sleep": "command_sleep",
    "hibernate": "command_hibernate",
    "shutdown": "command_shutdown",
    "restart": "command_restart",
    "logoff": "command_logoff",
    "monitor_off": "command_monitor_off",
    "monitor_on": "command_monitor_on",
    "media_play_pause": "command_media_play_pause",
    "media_next": "command_media_next",
    "media_previous": "command_media_previous",
    "media_stop": "command_media_stop",
    "stop_sound": "command_stop_sound",
}


class CommandButton(HacdEntity, ButtonEntity):
    def __init__(self, pc, key: str, message: str) -> None:
        super().__init__(pc, key)
        self._message = message

    async def async_press(self) -> None:
        await self.pc.send(self._message)


def send_magic_packet(mac: str) -> None:
    """Wake-on-LAN: six 0xFF bytes, then the MAC address 16 times."""
    packet = b"\xff" * 6 + bytes.fromhex(mac.replace(":", "")) * 16
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
        # shortcut: reaches only the network of HA's default interface, add an address option when someone needs another one.
        sock.sendto(packet, ("255.255.255.255", 9))


class WakeButton(HacdEntity, ButtonEntity):
    def __init__(self, pc) -> None:
        super().__init__(pc, "wake")

    async def async_press(self) -> None:
        await self.hass.async_add_executor_job(send_magic_packet, self.pc.mac)


async def async_setup_entry(
    hass: HomeAssistant, entry: ConfigEntry, add: AddEntitiesCallback
) -> None:
    pc = hass.data[DOMAIN][entry.entry_id]
    add(CommandButton(pc, k, m) for k, m in BUTTONS.items() if m in pc.commands)
    if pc.mac:
        add([WakeButton(pc)])
