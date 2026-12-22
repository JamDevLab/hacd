"""Online and the cleared values, against HA's real mobile_app entities."""

from __future__ import annotations

import sys
from datetime import timedelta
from unittest.mock import MagicMock

import pytest
from homeassistant.core import HomeAssistant
from homeassistant.setup import async_setup_component
from pytest_homeassistant_custom_component.common import MockConfigEntry, async_fire_time_changed

# mobile_app imports these, but does not need them here; the real ones pull in many libraries.
for name in ("turbojpeg", "homeassistant.components.cloud", "homeassistant.components.conversation"):
    sys.modules.setdefault(name, MagicMock())

WEBHOOK = "abc123"
ONLINE = "binary_sensor.desk_pc_online"
CPU = "sensor.desk_pc_cpu"
MUTED = "binary_sensor.desk_pc_muted"
CAPS = "sensor.desk_pc_hacd_commands"


@pytest.fixture
async def client(hass: HomeAssistant, hass_client_no_auth):
    mobile = MockConfigEntry(
        domain="mobile_app",
        data={
            "app_id": "de.jamdevlab.hacompanion", "app_name": "hacd", "app_version": "1", "app_data": {},
            "device_name": "Desk PC", "device_id": "dev1", "webhook_id": WEBHOOK, "manufacturer": "x",
            "model": "x", "os_name": "Linux", "os_version": "1", "supports_encryption": False, "user_id": "u",
        },
    )
    mobile.add_to_hass(hass)
    assert await async_setup_component(hass, "mobile_app", {})
    await hass.async_block_till_done()
    http = await hass_client_no_auth()

    async def post(kind: str, data) -> None:
        resp = await http.post(f"/api/webhook/{WEBHOOK}", json={"type": kind, "data": data})
        assert resp.status < 300
        await hass.async_block_till_done()

    for kind, uid, name, state, attrs in (
        ("sensor", "cpu", "CPU", 12, {}),
        ("binary_sensor", "muted", "Muted", True, {}),
        ("sensor", "hacd_capabilities", "hacd commands", 1, {"commands": ["command_lock"], "audio_outputs": []}),
    ):
        await post("register_sensor", {"type": kind, "unique_id": uid, "name": name, "state": state, "attributes": attrs})
    _channel(hass, True)
    entry = MockConfigEntry(domain="hacd", title="Desk PC", data={"mobile_app_entry": mobile.entry_id})
    entry.add_to_hass(hass)
    assert await hass.config_entries.async_setup(entry.entry_id)
    await hass.async_block_till_done()
    return post


def _channel(hass: HomeAssistant, connected: bool) -> None:
    channels = hass.data["mobile_app"]["push_channel"]
    channels[WEBHOOK] = object()
    if not connected:
        channels.pop(WEBHOOK)


async def _wait(hass: HomeAssistant, freezer, seconds: int) -> None:
    for _ in range(seconds // 15):
        freezer.tick(timedelta(seconds=15.1))
        async_fire_time_changed(hass)
        await hass.async_block_till_done()


def _states(hass: HomeAssistant) -> list[str]:
    return [hass.states.get(e).state for e in (ONLINE, CPU, MUTED)]


def _update(state) -> list[dict]:
    return [{"type": "sensor", "unique_id": "cpu", "state": state}]


async def test_lost_pc_goes_offline_and_comes_back(hass: HomeAssistant, client, freezer) -> None:
    assert _states(hass) == ["on", "12", "on"]
    _channel(hass, False)
    await _wait(hass, freezer, 45)
    assert _states(hass) == ["on", "12", "on"]  # may be a short drop
    await _wait(hass, freezer, 45)
    assert _states(hass) == ["off", "unavailable", "unavailable"]
    assert hass.states.get(CAPS).attributes["commands"] == ["command_lock"]
    _channel(hass, True)
    await client("update_sensor_states", _update(20))
    await _wait(hass, freezer, 15)
    assert _states(hass)[:2] == ["on", "20"]


async def test_signed_off_pc_is_offline_at_the_next_check(hass: HomeAssistant, client, freezer) -> None:
    _channel(hass, False)
    await client("update_sensor_states", [
        *_update("unavailable"), {"type": "binary_sensor", "unique_id": "muted", "state": "unavailable"},
    ])
    await _wait(hass, freezer, 15)
    assert _states(hass) == ["off", "unavailable", "unavailable"]


async def test_values_stay_while_the_app_still_sends(hass: HomeAssistant, client, freezer) -> None:
    _channel(hass, False)
    for value in range(4):
        await _wait(hass, freezer, 45)
        await client("update_sensor_states", _update(value))
    assert _states(hass) == ["on", "3", "on"]


async def test_unknown_mobile_app_internals_change_nothing(hass: HomeAssistant, client, freezer) -> None:
    hass.data["mobile_app"].pop("push_channel")
    await _wait(hass, freezer, 120)
    assert _states(hass) == ["on", "12", "on"]
