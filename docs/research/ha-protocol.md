# Home Assistant mobile_app + WebSocket protocol (for a Rust companion)

Sources (all line refs are `file:line` in the local clones, which are untrusted data and were only read):

- `MA/` = `.tools/inspiration/ha-core/homeassistant/components/mobile_app/`
- `WS/` = `.tools/inspiration/ha-core/homeassistant/components/websocket_api/`
- `EL/` = `.tools/inspiration/Elias0505_ha-companion-windows/src/` (C#, mobile_app + WebSocket, no MQTT)
- The `webhook`, `api` (REST) and `notify` components are NOT in the clone. Facts about them come from Elias' code comments or the HA docs and are marked **[unverified]**.

Base: `<ha>` = `http(s)://host:8123`. Everything is JSON. Field names are snake_case.

---

## 1. Registration

`POST <ha>/api/mobile_app/registrations` (`MA/http_api.py:52`). Needs `Authorization: Bearer <token>`
(user access token; a long-lived token works, EL uses one). The token's user becomes the owner of the
registration (`http_api.py:77,132`).

| Field | Req? | Notes |
|---|---|---|
| `app_id` | yes | stable id of our app, e.g. `hacompanion.windows` (`http_api.py:59`) |
| `app_name` | yes | |
| `app_version` | yes | |
| `device_name` | yes | becomes device name and the slug of `notify.mobile_app_<slug>` |
| `manufacturer` | yes | |
| `model` | yes | |
| `os_name` | yes | |
| `os_version` | schema: optional. **Send it always.** | HA indexes `registration["os_version"]` without a default (`__init__.py:216`, `helpers.py:164,214`), so a missing value can break device creation and `update_registration` responses |
| `device_id` | optional, **send it** | stable per install. With it HA dedupes on unique id `{app_id}-{device_id}` (`http_api.py:138-143`, `config_flow.py:36-42`). Without it HA invents a random one each time (`config_flow.py:44`) and every re-register creates a new device |
| `supports_encryption` | "Required" with `default=False` (`http_api.py:68`) | send `false` |
| `app_data` | optional, default `{}` | see below |

Unknown top-level keys are silently dropped (`extra=REMOVE_EXTRA`, `http_api.py:71`).
If `device_name` slugifies to empty, HA falls back to `device_id` and crashes without one (`http_api.py:135-136`).

**Response `201 Created`** (`http_api.py:98-106`):
`{"cloudhook_url": null|str, "remote_ui_url": null|str, "secret": null|str, "webhook_id": "<64 hex>"}`.
`cloudhook_url`/`remote_ui_url` are only set with an active Nabu Casa subscription and a non-local-only user
(`http_api.py:93-96,120-125`). `secret` exists only if `supports_encryption` was true (`http_api.py:129-130`).
Failure: `500 {"message": "Failed to register the app"}` (`http_api.py:88-91`). Schema errors give `400`.

**Re-registration with the same `app_id`+`device_id`** (`util.py:150-218`): HA mints a NEW `webhook_id`,
moves the existing sensors to it (`_async_move_sensors`, `util.py:124-147`) and **retires the old id**,
which then answers 410 (`util.py:103-112`). So after re-registering, the app must store the new id. Do not
register again on every start; register once and keep `webhook_id`.

**`app_data`** (`MA/const.py:110-121`, extra keys allowed):
- `push_token` + `push_url` (inclusive: both or none): cloud push (FCM/APNs relay). Not relevant for a desktop app.
- `push_websocket_channel: true`: marks the device as push-capable via the WebSocket channel. This is what makes
  HA create `notify.mobile_app_<device>` (service) and the notify entity (`util.py:59-66`, `notify.py:72`,
  `notify.py:150-156`). It does not open any channel by itself. The app still has to subscribe over WebSocket (section 3).
- `start_live_activity_token`: iOS only.
- HA does not check that `push_websocket_channel` is actually connected when creating the service.

**Encryption** (`supports_encryption`). Recommend `false` for the MVP.
If enabled: `secret` = 64 hex chars (32 bytes, `http_api.py:130`, `SecretBox.KEY_SIZE`). Requires libsodium
`crypto_secretbox` (XSalsa20-Poly1305). Every webhook body becomes
`{"type": <type>, "encrypted": true, "encrypted_data": base64(nonce24 || ciphertext)}` where the plaintext is
the JSON `data` (`webhook.py:137-143,229-233`, `helpers.py:39-70,96-98`). The key is the hex string decoded
to 32 bytes (`HexEncoder`; the non-"legacy" mode, `helpers.py:98`). Responses are encrypted the same way
(`helpers.py:179-204`). **Once enabled, unencrypted requests are refused** with 400
`{"success":false,"error":{"code":"encryption_required",...}}` (`webhook.py:206-214`). Plaintext over HTTP is
the only protection for the webhook id otherwise (the id is the credential), so use HTTPS when possible.
`enable_encryption` can also switch it on later (section 2).

---

## 2. Webhooks

`POST <ha>/api/webhook/<webhook_id>`, **no Authorization header** (the id is the credential, EL
`HaRestClient.cs:34-37`). Do not follow redirects (EL `HaRestClient.cs:52-59`).

Envelope (`webhook.py:130-144`): `{"type": "<type>", "data": <dict|list>}` (`data` optional; encrypted variant above).

### Status codes and failure behaviour (important)

| Situation | Result | Ref |
|---|---|---|
| Retired/deleted `webhook_id` (registration removed in HA, or re-registered) | **`410 Gone`**, empty body | `webhook.py:188-189,201-204`; deleted ids stay registered as handlers, `__init__.py:102-106`, `util.py:103-112` |
| `webhook_id` HA never knew (e.g. after HA wipe) | `200` with **empty body** (webhook component, **[unverified]**, per EL `HaRestClient.cs:60-68`) | |
| Body is not JSON | `400 {}` | `webhook.py:196-199` |
| Envelope fails schema | `200 {}` (logged only) | `webhook.py:216-223` |
| Unknown `type` | `200 {}` | `webhook.py:258-262` |
| Payload fails per-type schema | `200 {}` (logged only, nothing applied) | `webhook.py:168-175` |
| Encrypted but undecryptable | `200 {}` | `webhook.py:236-256` |
| `call_service` raises (bad service, validation error, handler error) | `400` | `webhook.py:303-312` |
| `register_sensor` | `201 {"success": true}` | `webhook.py:620-624` |
| most others | `200` with JSON (`{}` for no result) | `helpers.py:130-136` |

So: **HTTP 200 does not mean "applied"**. Schema errors are silent. Detect a dead registration by `410` or by an
empty 200 body (every real response has a JSON body, `{}` at least). Client must treat both as "re-register".

### `register_sensor` (`webhook.py:525-624`)
Data (one sensor per call):
```
{ "type": "sensor"|"binary_sensor",   // required, SENSOR_TYPES (const.py:123)
  "unique_id": str,                   // required, unique within this device
  "name": str,                        // required
  "state": null|bool|int|float|str,   // default null
  "icon": "mdi:xxx"|null,             // default "mdi:cellphone"
  "device_class": str|null,           // lowercased, must be a BinarySensorDeviceClass OR SensorDeviceClass value
  "unit_of_measurement": str|null,    // sensors only meaningful
  "state_class": "measurement"|"total"|"total_increasing"|null,  // only for type=="sensor" (webhook.py:504-512)
  "entity_category": "config"|"diagnostic"|null,
  "disabled": bool,                   // creates the entity disabled by default
  "attributes": {}                    // extra state attributes
}
```
- Entity unique id is `f"{webhook_id}_{unique_id}"`; entity name `f"{device_name} {name}"` (`webhook.py:515-517,613-615`).
  `entity_id` is generated once from that name; later renames change the friendly name, not the entity_id.
- **Only `sensor` and `binary_sensor`** can be created (`const.py:99-100,123`, platform list `__init__.py:65-70`).
  Per registration HA additionally auto-creates one `device_tracker` (updated via `update_location`,
  `config_flow.py:47-56`) and a `notify` entity when push-capable (`notify.py:66-76`). No switches, buttons,
  numbers, media players etc. (this is why EL models HA->PC control as notify commands, section 5).
- Re-registering an existing sensor updates name, `disabled`, `device_class`, `unit_of_measurement`,
  `entity_category`, `icon` only (`webhook.py:572-610`). **`state_class` and `attributes` are not changed on
  re-register of an existing entity registry entry**. `disabled` is applied only if present; absent means untouched
  (`webhook.py:587-594`); `true` sets `disabled_by=integration`, `false` lifts only an integration disable.
- `binary_sensor`: state is used as-is as `is_on` (`binary_sensor.py:89`); send real JSON `true`/`false`.
- Sensor states `"unavailable"` make the entity unavailable (`entity.py:63`). `device_class` `date`/`timestamp`
  expect an ISO 8601 string (`sensor.py:118-127`).

### `update_sensor_states` (`webhook.py:627-711`)
Data: JSON **list**; each item needs only `type` and `unique_id` to pass the outer check, then is validated
per item against (`webhook.py:146-156`): `{"type","unique_id","state"(required),"icon"(default "mdi:cellphone"),"attributes"(default {})}`.
Response is always `200` and is a map keyed by `unique_id`:
`{"<uid>": {"success": true, "is_disabled"?: true}}` or
`{"<uid>": {"success": false, "error": {"code": "not_registered"|"invalid_format", "message": str}}}`
(`webhook.py:660-709`; codes `const.py:86-87`). One bad item does not fail the others.
Unregistered sensors are never auto-created: `not_registered` means call `register_sensor` first.
**Gotcha:** `icon` and `attributes` default when omitted and the default is then merged into the entity config
(`entity.py:120-128`), so an update without `icon` resets the icon to `mdi:cellphone` and wipes attributes.
Official-style clients resend `icon`/`attributes` on every update. EL's `SensorState` has only
`unique_id,type,state` (`EL/.../MobileAppModels.cs:69-72`), so by this code its icons would revert after the first
update (derived from the HA source, not observed at runtime).
Updates sent for a disabled entity are kept as pending and applied on enable (`webhook.py:714-726`).
State `"unavailable"` makes the entity unavailable (`entity.py:63`), and HA then drops its attributes from the state. An update is applied
from `hass.data["mobile_app"]["pending_updates"][<type>][<webhook_id>_<unique_id>]` on the dispatcher signal
`mobile_app_sensor_update-<type>-<webhook_id>_<unique_id>`; keys missing in it keep their value. The integration uses this for a lost PC.

### `update_registration` (`webhook.py:439-474`)
Data (strict, extra keys fail the whole call silently, EL `MobileAppModels.cs:30-35`):
`app_version`, `device_name`, `manufacturer`, `model` (all required), `os_version`, `app_data` (optional).
`app_id`, `app_name`, `device_id`, `os_name`, `supports_encryption` are **not** allowed here.
Merge is shallow (`{**old, **data}`, `webhook.py:454`), so `app_data` is replaced as a whole: resend
`{"push_websocket_channel": true}` every time or push support is lost. It also reloads the notify service
(`webhook.py:469`). Response: `safe_registration` (`app_data, app_id, app_name, app_version, device_name,
manufacturer, model, os_version, supports_encryption`, `helpers.py:153-166`); `webhook_id`, `secret`,
`cloudhook_url` are never returned here.

### `get_config` (`webhook.py:741-791`), no data
Response: `latitude, longitude, elevation, hass_device_id, instance_id, unit_system, location_name, time_zone,
components[], version, theme_color`, optional `cloudhook_url`/`remote_ui_url`, and
`entities: {"<unique_id without webhook prefix>": {"disabled": bool}}`. Useful to learn which of our sensors the
user disabled (skip sending them) and the HA version.

### `call_service` (`webhook.py:283-314`)
`{"domain": str, "service": str, "service_data": {}}` (service_data optional, default `{}`). Runs blocking with the
registration user's context (permissions of that user). Success: `200 {}`; any error: `400` without a useful body.
No `target` field and no return_response here (use the WebSocket `call_service` for those, section 3).

### `fire_event` (`webhook.py:317-335`)
`{"event_type": str, "event_data": {}}`. Fired with `EventOrigin.remote` and the registration user's context.
`200 {}`. No event-type restriction here (unlike the WebSocket `fire_event`, which is admin-only, `WS/commands.py:1384-1391`).

### `render_template` (`webhook.py:403-424`)
`{"<key>": {"template": str, "variables": {}}, ...}` (every top-level value must be such an object).
Response `{"<key>": <rendered value> | {"error": str}}`.

### `get_zones` (`webhook.py:729-738`), no data
Response: list of zone state objects (`entity_id`, `state`, `attributes` incl. `latitude, longitude, radius,
passive, friendly_name`, plus `last_changed` etc.), sorted by entity_id.

### `enable_encryption` (`webhook.py:477-501`), no data
`200 {"secret": "<64 hex>"}` (response itself is plaintext), or `400 {"success":false,"error":{"code":"encryption_already_enabled",...}}`.
After this, every request and response must be encrypted (section 1).

### Others present
**Person:** the config flow adds this tracker to the person of the registering user (`mobile_app/config_flow.py:44-54`). It counts as a GPS tracker, and `person/__init__.py::_update_state` takes the GPS tracker that was updated last, home or away. So a tracker without coordinates can hide the phone's position. Remedy: remove the PC from the person in HA.

`update_location` (`webhook.py:427-436`, schema `device_tracker.py:53-72`): optional `location_name` ("home"/"not_home"/zone slug),
`gps` `[lat, lon]` (requires `gps_accuracy`), `gps_accuracy`, `battery`, `speed`, `altitude`, `course`,
`vertical_accuracy`, `in_zones`, `raw_gps`, `raw_gps_accuracy`. `conversation_process`
(`text`, `language?`, `conversation_id?`; answer `{response: {response_type: action_done|query_answer|error, speech: {plain: {speech}}}, conversation_id, continue_conversation}`), `stream_camera` (`camera_entity_id`), `scan_tag` (`tag_id`).

---

## 3. WebSocket API

URL `ws(s)://host:8123/api/websocket` (`WS/const.py:20`). Text frames, one JSON object per frame.

**Auth handshake** (`WS/auth.py:25-46,85-133`, `WS/http.py:411-440`):
1. server -> `{"type":"auth_required","ha_version":"2026.x"}`
2. client -> `{"type":"auth","access_token":"<token>"}` (**must arrive within 10 s**, `WS/http.py:48,415`; max size limited before auth)
3. server -> `{"type":"auth_ok","ha_version":...}` or `{"type":"auth_invalid","message":"Invalid access token or password"}` then close.
Repeated bad tokens trigger IP bans (`process_wrong_login`, `auth.py:104,131`).
Server pings with `heartbeat=55` (`WS/http.py:105`); the client should also send its own keep-alive, since half-open
connections otherwise stay "connected" (EL `HaWebSocketClient.cs:407-411`: ping 30 s, timeout 20 s).

**Message ids**: every command after auth carries `"id": <int>` and ids **must strictly increase** per connection,
otherwise `{"id":N,"type":"result","success":false,"error":{"code":"id_reuse","message":"Identifier values have to increase."}}`
(`WS/connection.py:298-306`). Allocate ids under the same lock that writes to the socket (EL fixed exactly this bug,
`HaWebSocketClient.cs:448-455`).

Result: `{"id":N,"type":"result","success":true,"result":...}` or
`{"id":N,"type":"result","success":false,"error":{"code":"...","message":"..."}}` (`WS/messages.py:63-65,40-60`).
Error codes: `id_reuse, invalid_format, not_allowed, not_found, not_supported, home_assistant_error,
service_validation_error, unknown_command, unknown_error, unauthorized, timeout, template_error` (`WS/const.py:35-46`).
Events: `{"id":<subscription id>,"type":"event","event":{...}}` (`messages.py:107-109`).

**Commands** (`WS/commands.py`):
- `{"id","type":"subscribe_events","event_type":"state_changed"}` (`:195-232`; `event_type` default = all). Non-admin users
  may only subscribe to `SUBSCRIBE_ALLOWLIST` events and get `unauthorized` otherwise (`:205-211`, allowlist file not in the clone, so
  check with a non-admin token). Result is `null`; then events `{"event_type","data":{"entity_id","old_state","new_state"},"origin","time_fired","context"}`.
- `unsubscribe_events` with `"subscription": <id>` (`:304-305`).
- `get_states` (`:439-458`): result is a list of full state dicts (`as_dict_json`: `entity_id, state, attributes, last_changed, last_updated, context`), the REST shape.
- `call_service` (`:323-436`): `{"type":"call_service","domain","service","service_data"?,"target"?:{"entity_id":..., "device_id", "area_id"},"return_response"?:false}`.
  Result `{"context":{id,parent_id,user_id},"response"?:...}`. Errors: `not_found` (service missing), `service_validation_error`,
  `home_assistant_error`, `invalid_format`.
- `subscribe_entities` (`:511-582`): optional `entity_ids: [..]`, include/exclude filters. Result first (`null`), then an event
  `{"a":{"<entity_id>":{"s":state,"a":{attrs},"c":ctx_id|{...},"lc":ts,"lu"?:ts}}}` with ALL current states (`:585-598`;
  keys `s,a,c,lc,lu` = `core.py const.py:933-937`; `lu` omitted if equal to `lc`, `core.py:2142`). Later events carry
  `{"a":{...adds}, "c":{"<entity_id>":{"+":{s,a,c,lc,lu partial},"-":{"a":[removed attr names]}}}, "r":["<entity_id>",...]}`
  (`WS/messages.py:196-259`: `a`=added/new entity, `c`=change diff, `r`=removed). Timestamps are float epoch seconds. Attribute diff in
  `+.a` carries only changed/added attributes, merge into the stored attributes. Much cheaper than `state_changed`.
- `ping` -> `{"id":N,"type":"pong"}` (`:800,159`). `supported_features` `{"features":{"coalesce_messages":1}}` enables batched frames (`:1440`, `const.py:58`); skip in MVP.
- `fire_event` (admin only), `render_template`, `get_config`, `get_services` exist (`:1384,827,728,668`).

### Push channel (HA -> app)

Command (`MA/websocket_api.py:88-128`):
```
-> {"id": N, "type": "mobile_app/push_notification_channel", "webhook_id": "<id>", "support_confirm": true}
<- {"id": N, "type": "result", "success": true, "result": null}
<- {"id": N, "type": "event", "event": { ...notification... }}   // one per push, same id N
```
- Errors: `not_found` "Webhook ID not found"; `unauthorized` "User not linked to this webhook ID" if the token's user is not the
  one that registered (`websocket_api.py:23-49`). **The websocket token must belong to the same user as the registration.**
- Subscribing again for the same `webhook_id` tears down the previous channel (`websocket_api.py:106-107`), so only one
  live channel per device; the last subscriber wins. Closing the socket or `unsubscribe_events` with `subscription: N` removes it
  (`:125-126`).
- `support_confirm` defaults to `false`. With `true`, each pushed event gets `"hass_confirm_id": "<uuid hex>"` and HA waits
  `PUSH_CONFIRM_TIMEOUT = 10` s (`push_notification.py:10,35-62`).
- Confirm: `{"id": M, "type": "mobile_app/push_notification_confirm", "webhook_id": "<id>", "confirm_id": "<hass_confirm_id>"}`
  -> `result` ok, or `not_found` if unknown/late (`websocket_api.py:52-85`, `push_notification.py:64-74`).
- If no confirm arrives in 10 s: HA drops the channel and **resends via cloud push** (`push_url` from `app_data`) if present
  (`push_notification.py:42-54`, `notify.py:233-238`). Without `push_url` the notification is lost (the fallback call then raises/logs). The
  channel stays gone until the app subscribes again, so a reconnecting client must always re-subscribe.
- Duplicate deliveries are possible (confirm lost). Dedupe by `hass_confirm_id`; EL keeps a bounded id set (`EL/.../PushNotification.cs`, `PushNotificationReceiver.cs:130-148`) and confirms only after the work is done.

- Internal data the `hacd` integration reads (not a public API): `hass.data["mobile_app"]["push_channel"]` is keyed by `webhook_id` and
  holds the live channels. HA has no timeout or event for a lost app.

**Pushed event shape.** HA forwards what `notify.mobile_app_<name>` received (`notify.py:205-216`):
```
{ "message": str,                 // always present; "command_*" strings are commands, see below
  "title": str,                   // only if provided and != default title (notify.py:208-211)
  "data": { ... },                // the automation's `data:` map, passed through verbatim
  "hass_confirm_id": "..."        // only with support_confirm
}
```
Nothing in `mobile_app` validates `data`; it is app-defined. Conventions from the Android/iOS docs (**[unverified]**, not in the clone):
`data.tag`, `data.group`, `data.image`, `data.actions: [{"action": "ID", "title": "Label", "uri"?: ..}]`, `data.url`/`clickAction`,
`data.actions[].behavior`, `data.sticky`, `data.channel`, `data.importance`, `data.ttl`, `data.priority`, `data.push`
(iOS). `message: "clear_notification"` with `data.tag` clears a notification (`const.py:69` only defines the constant, handled by apps).
`message: "command_*"` (e.g. `command_screen_on`, `command_activity`) are app-side commands in the official apps (**[unverified]**). The only
HA-core-originated push is the timer-finished one: message `"<name> finished"` plus `data: {group:"timers", channel:"Timers", importance:"high",
ttl:0, priority:"high", push:{...}}` (`timers.py:25-50`).

**How HA picks websocket vs `push_url`** (`notify.py:218-248`): per target, (1) if a live push channel exists for the `webhook_id` -> send over it
(with confirm fallback to cloud when `support_confirm`), (2) else if `app_data` has `push_url` -> POST to cloud, (3) else the target is
reported failed: `HomeAssistantError "Device(s) with webhook id(s) ... not connected to local push notifications"` (`notify.py:250-255`).
The notify **entity** variant (`notify.send_message`, `notify.py:94-127`) sends only `message` + `title`, no `data`, so automations must use
the `notify.mobile_app_<device>` action to carry `data`. The target list only contains devices where `supports_push` is true
(`notify.py:146-156`).
When an app has only the websocket channel (no `push_url`) and is disconnected, notifications are not queued, they fail immediately.

---

## 4. Notification actions: reporting a button press

Core does not define the event; it is an app convention. Official apps fire event type **`mobile_app_notification_action`** with data
`{"action": "<the action id from data.actions[].action>", "tag"?: ..., "reply_text"?: ..., "action_data"?: ...}` **[unverified]**
(logbook only knows the iOS zone events, `MA/logbook.py:24-27`; no `notification_action` string exists in the mobile_app package).
The automation trigger is `platform: event, event_type: mobile_app_notification_action, event_data: {action: ...}`.

Transport options, both validated:
1. **Webhook `fire_event`** (`webhook.py:317-335`): `{"type":"fire_event","data":{"event_type":"mobile_app_notification_action","event_data":{...}}}`.
   No token needed, works for non-admin users, the event carries the registration user's context. This is what the official apps use. **Recommended.**
2. **REST `POST /api/events/<type>` with the token** (what EL does, `EL/.../HaRestClient.cs:165-178`, event data `{action, tag, device_id}` from
   `PushNotificationReceiver.cs:271-280`). Requires a token that is allowed to fire events (REST events API normally needs admin, **[unverified]**).

Add `device_id` (our stable id) so automations can tell devices apart; EL does that. Window toasts must preserve `data.tag`
to echo it back.

---

## 5. How Elias0505_ha-companion-windows does it (C#, WinUI 3)

- **Auth/token**: long-lived access token entered by the user; stored DPAPI-encrypted (`TokenProtected`, `WebhookIdProtected` in
  `settings.json`, `EL/HaCompanion.App/Services/SettingsStore.cs:110-121,290-301`). Webhook id and `MobileAppDeviceId` (GUID "N" hex) are persisted. The REST client
  drops the Authorization header for webhooks.
- **Registration** (`SensorPublisher.cs:439-450`): `app_id="hacompanion.windows"`, `manufacturer="HA Companion"`, `model="Windows PC"`, `os_name="Windows"`,
  `os_version=Environment.OSVersion`, `supports_encryption=false`, `app_data={"push_websocket_channel":true}`. Two-attempt loop: if `register_sensor` yields
  410/empty-200, clear webhook id and register again (`SensorPublisher.cs:205-330`). Registration is opt-in ("PC as HA device").
- **Webhooks used**: `register_sensor` (one POST per sensor, stop on gone), `update_sensor_states` (all sensors, every 60 s heartbeat, `SensorPublisher.cs:44,94-99`
  plus on change), `update_registration` (to add `app_data` on older registrations), `update_location` with `location_name:"home"` (feeds the device_tracker).
  `fire_event` goes over REST instead. No `get_config`, `call_service`, `render_template`, encryption.
- **Sensors** (`WindowsSensorCatalog.cs`): `is_locked, is_idle, fullscreen, microphone_in_use, camera_in_use, display_on, audio_playing` (binary_sensor);
  `session_state, idle_minutes (duration/min/measurement), active_program, last_start (timestamp)` (sensor). Diagnostic ones use `entity_category:"diagnostic"`.
  `disabled` is always sent explicitly, and turning the feature off re-registers everything with `disabled:true`.
- **HA -> PC without MQTT**: no switches or buttons exist in mobile_app, so commands are `notify.mobile_app_<pc>` calls with a magic `message`:
  `command_lock, command_sleep, command_shutdown, command_monitor_off, command_volume (data.level), command_mute, command_launch (data.app),
  command_close_app (data.app)` plus alias `command_volume_level` (`PushNotification.cs:199-245`). Each command is opt-in; shutdown/sleep/launch/close
  are off by default; launch and close use a local allowlist; rate limits per command (`PushNotificationReceiver.cs:60-80`); params are sanitized and size-capped
  (4096 message / 512 field, 512 KB payload).
- **Push channel**: `mobile_app/push_notification_channel` with `support_confirm:true` on every (re)connect after `auth_ok`
  (`HaWebSocketClient.cs:208-240`); pushed events are recognized by subscription id (`:560-570`); confirm sent after handling
  (`PushNotificationReceiver.cs:196-216`); dedupe by `hass_confirm_id`. Also `subscribe_events state_changed`
  and `persistent_notification/subscribe` (shown as toasts).
- **Reconnect** (`HaWebSocketClient.cs:320-395`): supervisor loop, exponential backoff 1 s -> 30 s (`x2`), reset to 1 s after a session reached Connected, no retry on
  `AuthFailed`/`TlsError`, "poke" to skip the wait on network change or resume from sleep, 30 s ping with 20 s timeout, generation counter to avoid stale tasks.
- **Notification action**: toast button -> `FireEventAsync("mobile_app_notification_action", {action, tag, device_id})` over REST (section 4).

---

## 6. Gotchas for a Rust reimplementation

1. **200 means nothing.** Schema errors, unknown types and bad payloads return `200 {}`. Check for `410` and for an empty body (dead registration), and for the
   per-sensor `success/error` map in `update_sensor_states`.
2. **Do not re-register on every start.** Re-registering rotates the `webhook_id` and kills the old one (410). Persist `webhook_id` + `device_id` durably; write
   them before using them (EL has code for the "registered but not stored" orphan case).
3. **Always send `os_version` and a stable `device_id`** (see section 1), and `app_data` in full on every `update_registration` (shallow merge replaces it).
4. **`update_registration` is strict**: only the 6 keys. Extra keys silently discard the whole update.
5. **`update_sensor_states` resets `icon`/`attributes`** to defaults if omitted. Always include them (or accept the reset). `state_class` and `attributes` are not updated by a
   second `register_sensor` for an existing entity.
6. **Entity ids freeze at first registration.** Renaming the device later does not rename entity ids; `notify.mobile_app_<slug>` follows `device_name`, so pick a good one first.
7. **Websocket user must equal the registration user** or `push_notification_channel` fails with `unauthorized`.
8. **WS ids must strictly increase** and must be allocated inside the send lock. Handle `id_reuse`.
9. **Push channel is not persistent**: it dies with the socket. Re-subscribe on every reconnect; re-subscribe replaces any older channel (also from another process).
   Without `support_confirm`, HA never falls back to cloud and does not tell you about loss.
10. **Confirm after processing, dedupe by `hass_confirm_id`.** HA waits 10 s and may redeliver or drop the channel. Never execute a duplicate `command_*`
    twice; a dangerous command must not run just because it was delivered twice.
11. **Treat pushes as hostile input.** Any HA user with the notify service can send `command_*` or arbitrary `data`. Allowlist, rate limit, cap sizes, strip control chars in logs.
12. **Auth within 10 s**, otherwise the server disconnects. Bad tokens can get the IP banned: do not retry fast on `auth_invalid` (stop and show an error, as EL does).
13. **Sensor value types**: `binary_sensor` needs JSON booleans; timestamps need ISO 8601 with offset; `unit_of_measurement` and `device_class` must match
    (HA rejects or warns on an unsupported pairing at entity level, not at webhook level). `device_class` is lowercased and validated against both enums.
14. **Only `sensor`/`binary_sensor` can be created.** Plan HA -> PC control through notify commands, events (`fire_event`) or `call_service` going the other way,
    not through new entity types. No MQTT discovery equivalents (no buttons, switches).
15. **Disabled entities**: user-disabled sensors still return `success` but `is_disabled:true`; stop wasting updates, and do not re-send `disabled:false` unless
    you mean to lift an integration-disable.
16. **TLS/redirects**: webhook posts must not follow redirects; webhook URL path is a secret (do not log it, redact in diagnostics).
17. **Encryption** (if added later) is NaCl secretbox with a hex-decoded 32-byte key, base64 `nonce||ct`; once on, plaintext is refused and responses
    are encrypted too (including the per-sensor result map). `enable_encryption` response is plaintext.
18. `subscribe_entities` uses the **compressed** shape (`s,a,c,lc,lu`, `+`/`-` diffs, `r`); `get_states` and `state_changed` use the full shape. Do not share one struct.
19. `cloudhook_url`/`remote_ui_url` appear only with Nabu Casa. Treat them as optional; do not require them.
20. **Local verification still needed**: webhook component behaviour for unknown ids, REST `/api/events` permission, `SUBSCRIBE_ALLOWLIST` contents, and the official-app contents of `mobile_app_notification_action` were not in the clones. Check against a real instance.

## 6. Browser login (source: HA auth API page, contributors.home-assistant.io/core/internals/auth-api/)

- Send the user to `{base}/auth/authorize?client_id=..&redirect_uri=..&state=..`. `client_id` is a URL; the `redirect_uri` must have the same host and port as the client id. No registration. The page does not mention loopback; the same-host rule is what we rely on (`client_id = http://127.0.0.1:PORT/`, `redirect_uri = http://127.0.0.1:PORT/callback`).
- HA redirects to `redirect_uri?code=..&state=..`. Check `state`.
- `POST {base}/auth/token`, form-encoded: `grant_type=authorization_code`, `code`, `client_id`. Answer JSON: `access_token`, `expires_in` (1800 in the example), `refresh_token`, `token_type`.
- Access tokens are short-lived, so the app turns it into a long-lived token over the WebSocket: `{"id":1,"type":"auth/long_lived_access_token","client_name":"..","lifespan":3650}` (days). The page says the result is the token; our parser expects a string in `result`. Long-lived tokens are valid for 10 years.
- Unverified locally: the exact `result` shape (string assumed), loopback redirects on a real HA.

## 7. Voice through the Assist pipeline

Source: `homeassistant/components/assist_pipeline/{websocket_api,pipeline}.py` (core 2026.10.4). Works without admin rights.

- `{"id","type":"assist_pipeline/run","start_stage":"stt","end_stage":"intent"|"tts","input":{"sample_rate":16000}}`, optional `pipeline` (default: the preferred one), `conversation_id`, `device_id`, `timeout` (300 s). HA converts other sample rates to 16 kHz without a filter.
- What is missing is answered as a failed `result` (`stt-provider-missing`, `tts-not-supported`, `pipeline-not-found`, ...). Otherwise `result` success, then `event`s with `{type, data}`.
- `run-start`: `data.runner_data.stt_binary_handler_id`. Audio goes out as binary messages: this id as one byte, then 16-bit mono PCM. The id alone ends the audio.
- `stt-vad-end` comes only when HA itself hears the end (0.7 s of silence, 15 s at most). `stt-end`: `data.stt_output.text`. `intent-end`: `data.intent_output`, the same shape as a conversation answer. `tts-end`: `data.tts_output.url`, relative (`/api/tts_proxy/...`).
- `error`: `data.{code,message}` (for example `stt-no-text-recognized`), then `run-end`. On a timeout `run-end` comes first. Closing the connection cancels the run.

## Text to speech over REST

Source: `homeassistant/components/tts/__init__.py` (core 2026.10.4).

- `POST /api/tts_get_url` with bearer token (admin not needed), JSON `engine_id` (entity id or legacy provider; required, there is no default), `message`, optional `language`, `options`, `cache`. Answer: `{"url", "path"}`, `path` is `/api/tts_proxy/<token>`. A missing or unknown engine or language gives 400.
- HA's own default engine (`async_default_engine`): the cloud entity, else the first tts entity.

## Media player pictures

From `homeassistant/components/media_player/entity.py` (dev branch, read 2026-12-23): when `media_image_remotely_accessible` is true, `entity_picture` is the external `media_image_url`, and the extra attribute `entity_picture_local` holds the path `/api/media_player_proxy/<entity_id>?token=...&cache=<hash>`. Otherwise `entity_picture` is that path and the extra attribute is missing. The view also accepts the bearer token.

## 8. Entity registry over WebSocket

Source: `homeassistant/components/config/entity_registry.py`, `homeassistant/helpers/entity_registry.py` (core dev branch, read 2026-12-24). The three commands work without admin rights; update and remove need them.

- `config/entity_registry/list`: every entry with `unique_id`, but large (our WebSocket limit is 2 MiB).
- `config/entity_registry/list_for_display`: `{"entity_categories", "entities": [{"ei": entity_id, "pl": platform, "di": device_id, ...}]}`. Compact, without `unique_id`.
- `config/entity_registry/get_entries` with `entity_ids: [...]`: object `entity_id` to entry (`unique_id`, `config_entry_id`, `platform`, `disabled_by`, ...) or `null`.

Moonraker integration (custom component, 1.16.0): platform `moonraker`, `unique_id` is `<config_entry_id>_<key>`. The entity ids depend on the language, the keys do not. Keys in use: see `ha/printer.rs`. `print_time_left` is in hours unless the user chose another unit in HA.

## 9. Is this Home Assistant?

`GET /manifest.json` is public and has `"name": "Home Assistant"`. Used before a switch to the other address, so no token goes to an unknown device.
