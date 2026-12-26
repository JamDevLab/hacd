"""The integration against a fake mobile_app device and a recorded notify service."""

from __future__ import annotations

from unittest.mock import patch

import pytest
from homeassistant.components.media_source import PlayMedia
from homeassistant.config_entries import ConfigEntryState
from homeassistant.core import HomeAssistant, ServiceCall
from homeassistant.exceptions import ServiceValidationError
from homeassistant.helpers import device_registry as dr
from homeassistant.helpers import entity_registry as er
from pytest_homeassistant_custom_component.common import MockConfigEntry

DOMAIN = "hacd"
WEBHOOK = "abc123"
COMMANDS = [
    "command_lock",
    "command_volume",
    "command_mute",
    "command_unmute",
    "command_audio_output",
    "command_audio_input",
]


@pytest.fixture(autouse=True)
def _dependencies(hass: HomeAssistant) -> None:
    # Pretend the dependencies are up: the real mobile_app needs libraries the tests do not.
    hass.config.components.update({"mobile_app", "notify"})


@pytest.fixture
def sent(hass: HomeAssistant) -> list[ServiceCall]:
    calls: list[ServiceCall] = []
    hass.services.async_register("notify", "mobile_app_desk_pc", calls.append)
    return calls


def _mobile(hass: HomeAssistant, app_id: str = "de.jamdevlab.hacompanion") -> MockConfigEntry:
    entry = MockConfigEntry(
        domain="mobile_app",
        data={"app_id": app_id, "device_name": "Desk PC", "device_id": "dev1", "webhook_id": WEBHOOK},
    )
    entry.add_to_hass(hass)
    dr.async_get(hass).async_get_or_create(
        config_entry_id=entry.entry_id, identifiers={("mobile_app", "dev1")}, name="Desk PC"
    )
    return entry


def _capabilities(hass: HomeAssistant, commands=COMMANDS, outputs=("Speakers", "Headphones"), inputs=("Headset",), **extra):
    reg = er.async_get(hass)
    entity = reg.async_get_or_create(
        "sensor", "mobile_app", f"{WEBHOOK}_hacd_capabilities", suggested_object_id="desk_pc_hacd_commands"
    )
    hass.states.async_set(
        entity.entity_id,
        str(len(commands)),
        {"commands": commands, "audio_outputs": list(outputs), "audio_inputs": list(inputs), **extra},
    )
    return entity.entity_id


async def _setup(hass: HomeAssistant, mobile: MockConfigEntry) -> MockConfigEntry:
    entry = MockConfigEntry(domain=DOMAIN, title="Desk PC", data={"mobile_app_entry": mobile.entry_id})
    entry.add_to_hass(hass)
    assert await hass.config_entries.async_setup(entry.entry_id)
    await hass.async_block_till_done()
    return entry


def _ids(hass: HomeAssistant, domain: str) -> set[str]:
    return {e.entity_id for e in hass.states.async_all(domain) if e.entity_id.startswith(f"{domain}.desk_pc")}


async def test_brightness_slider_only_when_the_pc_allows_it(hass: HomeAssistant, sent: list[ServiceCall]) -> None:
    mobile = _mobile(hass)
    _capabilities(hass, commands=["command_volume"])
    entry = await _setup(hass, mobile)
    assert _ids(hass, "number") == {"number.desk_pc_volume"}
    _capabilities(hass, commands=["command_volume", "command_brightness"])
    assert await hass.config_entries.async_reload(entry.entry_id)
    await hass.async_block_till_done()
    data = {"entity_id": "number.desk_pc_screen_brightness", "value": 60}
    await hass.services.async_call("number", "set_value", data, blocking=True)
    assert sent[-1].data == {"message": "command_brightness", "data": {"level": 60}}


async def test_flow_lists_only_hacd_pcs(hass: HomeAssistant) -> None:
    mine = _mobile(hass)
    _mobile(hass, app_id="io.homeassistant.companion.android")
    result = await hass.config_entries.flow.async_init(DOMAIN, context={"source": "user"})
    assert result["type"] == "form"
    assert list(result["data_schema"].schema["mobile_app_entry"].container) == [mine.entry_id]
    done = await hass.config_entries.flow.async_configure(
        result["flow_id"], {"mobile_app_entry": mine.entry_id}
    )
    assert done["type"] == "create_entry" and done["title"] == "Desk PC"


async def test_volume_slider_follows_the_sensor(hass: HomeAssistant, sent) -> None:
    mobile = _mobile(hass)
    er.async_get(hass).async_get_or_create(
        "sensor", "mobile_app", f"{WEBHOOK}_volume_level", suggested_object_id="desk_pc_level"
    )
    hass.states.async_set("sensor.desk_pc_level", "40")
    _capabilities(hass, commands=["command_volume", "command_brightness"])
    await _setup(hass, mobile)

    state = hass.states.get("number.desk_pc_volume")
    assert float(state.state) == 40
    assert "assumed_state" not in state.attributes
    hass.states.async_set("sensor.desk_pc_level", "15")
    await hass.async_block_till_done()
    assert float(hass.states.get("number.desk_pc_volume").state) == 15
    hass.states.async_set("sensor.desk_pc_level", "unavailable")
    await hass.async_block_till_done()
    assert hass.states.get("number.desk_pc_volume").state == "unknown"
    assert hass.states.get("number.desk_pc_screen_brightness").attributes["assumed_state"]


async def test_flow_shows_who_registered_a_pc(hass: HomeAssistant, hass_admin_user) -> None:
    hass_admin_user.name = "Anna"
    mine, other = _mobile(hass), _mobile(hass)
    hass.config_entries.async_update_entry(mine, data={**mine.data, "user_id": hass_admin_user.id})
    result = await hass.config_entries.flow.async_init(DOMAIN, context={"source": "user"})
    labels = result["data_schema"].schema["mobile_app_entry"].container
    assert labels == {mine.entry_id: "Desk PC (Anna)", other.entry_id: "Desk PC (?)"}


async def test_flow_aborts_without_a_pc(hass: HomeAssistant) -> None:
    result = await hass.config_entries.flow.async_init(DOMAIN, context={"source": "user"})
    assert result["type"] == "abort" and result["reason"] == "no_pc"


async def test_only_enabled_commands_get_entities(hass: HomeAssistant, sent) -> None:
    _capabilities(hass)
    await _setup(hass, _mobile(hass))
    assert len(_ids(hass, "button")) == 1  # lock only
    assert len(_ids(hass, "number")) == 1
    assert len(_ids(hass, "select")) == 2
    assert len(_ids(hass, "switch")) == 1  # mute (keep awake is off)


async def test_buttons_and_controls_call_notify(hass: HomeAssistant, sent) -> None:
    _capabilities(hass)
    await _setup(hass, _mobile(hass))
    await hass.services.async_call("button", "press", {"entity_id": next(iter(_ids(hass, "button")))}, blocking=True)
    await hass.services.async_call(
        "number", "set_value", {"entity_id": next(iter(_ids(hass, "number"))), "value": 30}, blocking=True
    )
    await hass.services.async_call(
        "select", "select_option",
        {"entity_id": "select.desk_pc_audio_output", "option": "Headphones"}, blocking=True,
    )
    await hass.services.async_call(
        "select", "select_option", {"entity_id": "select.desk_pc_microphone", "option": "Headset"}, blocking=True
    )
    await hass.services.async_call("switch", "turn_on", {"entity_id": next(iter(_ids(hass, "switch")))}, blocking=True)
    assert [c.data for c in sent] == [
        {"message": "command_lock"},
        {"message": "command_volume", "data": {"level": 30}},
        {"message": "command_audio_output", "data": {"name": "Headphones"}},
        {"message": "command_audio_input", "data": {"name": "Headset"}},
        {"message": "command_mute"},
    ]


async def _press_lock(hass: HomeAssistant) -> None:
    (button,) = _ids(hass, "button")
    await hass.services.async_call("button", "press", {"entity_id": button}, blocking=True)


async def test_commands_follow_a_renamed_pc(hass: HomeAssistant, sent) -> None:
    _capabilities(hass)
    mobile = _mobile(hass)
    await _setup(hass, mobile)
    renamed: list[ServiceCall] = []
    hass.services.async_register("notify", "mobile_app_office", renamed.append)
    hass.config_entries.async_update_entry(mobile, data={**mobile.data, "device_name": "Office"})
    await _press_lock(hass)
    assert not sent and [c.data for c in renamed] == [{"message": "command_lock"}]


async def test_commands_reach_the_right_one_of_two_pcs_with_the_same_name(hass: HomeAssistant, sent) -> None:
    _capabilities(hass)
    await _setup(hass, _mobile(hass))
    MockConfigEntry(
        domain="mobile_app", data={"device_name": "desk-pc", "device_id": "dev2", "webhook_id": "other"}
    ).add_to_hass(hass)
    direct: list[ServiceCall] = []
    hass.services.async_register("notify", "mobile_app", direct.append)
    await _press_lock(hass)
    assert not sent and [c.data for c in direct] == [{"message": "command_lock", "target": [WEBHOOK]}]


async def test_wake_button_survives_a_restart_while_the_pc_is_off(hass: HomeAssistant, sent) -> None:
    entity_id = _capabilities(hass, commands=[], mac="ab:cd:ef:01:02:03")
    entry = await _setup(hass, _mobile(hass))
    hass.states.async_set(entity_id, "unavailable")
    assert await hass.config_entries.async_reload(entry.entry_id)
    await hass.async_block_till_done()
    (button,) = _ids(hass, "button")
    with patch("custom_components.hacd.button.socket.socket") as sock:
        await hass.services.async_call("button", "press", {"entity_id": button}, blocking=True)
    packet, target = sock.return_value.__enter__.return_value.sendto.call_args.args
    assert packet == b"\xff" * 6 + bytes.fromhex("abcdef010203") * 16
    assert target == ("255.255.255.255", 9)
    assert not sent


async def test_wake_button_follows_the_address(hass: HomeAssistant, sent) -> None:
    entity_id = _capabilities(hass, commands=[], mac="not a mac")
    entry = await _setup(hass, _mobile(hass))
    assert not _ids(hass, "button")
    attrs = {"commands": [], "audio_outputs": ["Speakers", "Headphones"], "audio_inputs": ["Headset"]}
    hass.states.async_set(entity_id, "0", {**attrs, "mac": "ab:cd:ef:01:02:03"})
    await hass.async_block_till_done()
    assert len(_ids(hass, "button")) == 1
    hass.states.async_set(entity_id, "0", {**attrs, "mac": None})  # e.g. a VPN is up
    await hass.async_block_till_done()
    assert entry.data["mac"] == "ab:cd:ef:01:02:03" and len(_ids(hass, "button")) == 1


async def test_entities_follow_the_app_settings(hass: HomeAssistant, sent) -> None:
    entity_id = _capabilities(hass, commands=["command_lock"])
    await _setup(hass, _mobile(hass))
    assert not _ids(hass, "number")
    hass.states.async_set(entity_id, "2", {"commands": ["command_lock", "command_volume"], "audio_outputs": []})
    await hass.async_block_till_done()
    assert len(_ids(hass, "number")) == 1


async def test_setup_waits_for_the_capabilities_sensor(hass: HomeAssistant, sent) -> None:
    entry = MockConfigEntry(domain=DOMAIN, title="Desk PC", data={"mobile_app_entry": _mobile(hass).entry_id})
    entry.add_to_hass(hass)
    await hass.config_entries.async_setup(entry.entry_id)
    assert entry.state is ConfigEntryState.SETUP_RETRY
    _capabilities(hass)
    await hass.config_entries.async_reload(entry.entry_id)
    await hass.async_block_till_done()
    assert len(_ids(hass, "button")) == 1


async def test_unavailable_capabilities_keep_the_entities(hass: HomeAssistant, sent) -> None:
    entity_id = _capabilities(hass)
    await _setup(hass, _mobile(hass))
    hass.states.async_set(entity_id, "unavailable")
    await hass.async_block_till_done()
    hass.states.async_remove(entity_id)
    await hass.async_block_till_done()
    (button,) = _ids(hass, "button")
    assert hass.states.get(button).state != "unavailable"


async def test_media_player_follows_the_sensors_and_sends_keys(hass: HomeAssistant, sent) -> None:
    reg = er.async_get(hass)
    for uid, domain, oid in (
        ("now_playing", "sensor", "desk_pc_now_playing"),
        ("volume_level", "sensor", "desk_pc_volume"),
    ):
        reg.async_get_or_create(domain, "mobile_app", f"{WEBHOOK}_{uid}", suggested_object_id=oid)
    hass.states.async_set("sensor.desk_pc_now_playing", "playing", {"media_title": "Song", "app": "spotify"})
    hass.states.async_set("sensor.desk_pc_volume", "40")
    _capabilities(hass, commands=["command_media_play_pause", "command_media_next", "command_volume"])
    await _setup(hass, _mobile(hass))
    (entity_id,) = _ids(hass, "media_player")
    state = hass.states.get(entity_id)
    assert state.state == "playing"
    assert state.attributes["media_title"] == "Song"
    assert state.attributes["volume_level"] == 0.4

    hass.states.async_set("sensor.desk_pc_now_playing", "paused", {"media_title": "Song"})
    await hass.async_block_till_done()
    assert hass.states.get(entity_id).state == "paused"

    await hass.services.async_call("media_player", "media_play", {"entity_id": entity_id}, blocking=True)
    await hass.services.async_call("media_player", "media_next_track", {"entity_id": entity_id}, blocking=True)
    await hass.services.async_call(
        "media_player", "volume_set", {"entity_id": entity_id, "volume_level": 0.25}, blocking=True
    )
    assert [c.data for c in sent] == [
        {"message": "command_media_play_pause"},
        {"message": "command_media_next"},
        {"message": "command_volume", "data": {"level": 25}},
    ]


async def test_media_player_plays_files_and_speech_from_ha(hass: HomeAssistant, sent) -> None:
    hass.config.internal_url = "http://192.168.1.2:8123"
    _capabilities(hass, commands=["command_play_sound", "command_stop_sound"])
    await _setup(hass, _mobile(hass))
    (entity_id,) = _ids(hass, "media_player")

    async def play(media_id: str) -> None:
        await hass.services.async_call(
            "media_player", "play_media",
            {"entity_id": entity_id, "media_content_type": "music", "media_content_id": media_id},
            blocking=True,
        )

    await play("/local/chime.wav")
    await play("http://192.168.1.2:8123/local/a%20b.mp3?v=1")
    speech = PlayMedia("/api/tts_proxy/abc.mp3", "audio/mpeg")
    with patch("homeassistant.components.media_source.async_resolve_media", return_value=speech):
        await play("media-source://tts/demo?message=Hello")
    with pytest.raises(ServiceValidationError):
        await play("https://example.com/song.mp3")
    await hass.services.async_call("media_player", "media_stop", {"entity_id": entity_id}, blocking=True)
    assert [c.data for c in sent] == [
        {"message": "command_play_sound", "data": {"url": "/local/chime.wav"}},
        {"message": "command_play_sound", "data": {"url": "/local/a%20b.mp3?v=1"}},
        {"message": "command_play_sound", "data": {"url": "/api/tts_proxy/abc.mp3"}},
        {"message": "command_stop_sound"},
    ]
