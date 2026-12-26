"""Pick the mobile_app device of a PC that runs HA Companion Desktop."""

from __future__ import annotations

from typing import Any

import voluptuous as vol
from homeassistant.config_entries import ConfigFlow, ConfigFlowResult

from .const import APP_ID, CONF_MOBILE_APP_ENTRY, DOMAIN, MOBILE_APP


class HacdConfigFlow(ConfigFlow, domain=DOMAIN):
    VERSION = 1

    async def async_step_user(self, user_input: dict[str, Any] | None = None) -> ConfigFlowResult:
        used = {e.data[CONF_MOBILE_APP_ENTRY] for e in self._async_current_entries()}
        pcs = {
            e.entry_id: e
            for e in self.hass.config_entries.async_entries(MOBILE_APP)
            if e.data.get("app_id") == APP_ID and e.entry_id not in used
        }
        if not pcs:
            return self.async_abort(reason="no_pc")
        if user_input is not None:
            chosen = user_input[CONF_MOBILE_APP_ENTRY]
            await self.async_set_unique_id(chosen)
            return self.async_create_entry(title=pcs[chosen].data["device_name"], data={CONF_MOBILE_APP_ENTRY: chosen})
        labels = {}
        for entry_id, entry in pcs.items():
            # Any user can register a device under any name, so the label names the user too.
            user = await self.hass.auth.async_get_user(entry.data.get("user_id") or "")
            labels[entry_id] = f"{entry.data['device_name']} ({user.name if user and user.name else '?'})"
        return self.async_show_form(
            step_id="user", data_schema=vol.Schema({vol.Required(CONF_MOBILE_APP_ENTRY): vol.In(labels)})
        )
