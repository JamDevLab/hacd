---
name: ha-protocol-expert
description: Rules for talking to Home Assistant (mobile_app registration, webhooks, sensors, WebSocket API, push notification channel, notification actions). Use when editing src-tauri/src/ha/ or src-tauri/src/sensors/, adding a sensor, or handling messages from HA.
---

# HA protocol expert

## Source of truth
1. `docs/research/ha-protocol.md` (facts with file:line from HA core).
2. HA core source in `.tools/inspiration/ha-core/homeassistant/components/mobile_app/` and `websocket_api/` (re-clone shallow/sparse if missing).
3. Real payloads captured from the local test HA (`dev/ha/`), saved as fixtures.
Never invent field names. If a fact is not in 1-3, check the HA source and add it to ha-protocol.md.

## mobile_app (REST + webhook)
- Register once: `POST /api/mobile_app/registrations` with the long-lived token. Persist `webhook_id` (and `secret` if given) via the secret store, never in the settings file.
- All later sensor traffic goes to `POST /api/webhook/<webhook_id>` with `{"type": ..., "data": ...}`. No bearer token needed there.
- Register each sensor once (`register_sensor`), then send only changes with `update_sensor_states` (batched array).
- `unique_id` is stable and prefixed, e.g. `cpu_usage`. Changing it orphans entities (see CLAUDE.md "Must not break").
- Handle "registration gone" (webhook answers 410 / device deleted in HA): stop sending, tell the user, offer re-registration. Do not silently re-register in a loop.
- Use proper `device_class`, `state_class`, `unit_of_measurement`, `entity_category` (diagnostic for technical sensors).

## WebSocket
- Flow: `auth_required` → send `auth` → `auth_ok` | `auth_invalid`. On `auth_invalid` stop and report, no retry loop.
- Every command has a unique, increasing `id` per connection. Match results by `id`.
- Reconnect with exponential backoff (1s → max 60s, with jitter). Re-subscribe everything after reconnect.
- Push channel: `mobile_app/push_notification_channel` with the `webhook_id`; confirm messages as described in ha-protocol.md.
- Model every incoming/outgoing message as a serde type (`#[serde(tag = "type")]` enums). Unknown types → logged and ignored, never a panic.

## Testing
- Every payload builder and parser has a fixture-based test (JSON in `src-tauri/tests/fixtures/`).
- Client logic is tested against a mock WebSocket/HTTP server in-process (tokio), not the real HA.
- Integration tests against the docker HA are `#[ignore]` (see rust-tdd-workflow).
