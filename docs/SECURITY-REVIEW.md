# Security review

Date: 2026-12-08 · Branch: `fix/security-hardening` · Reviewed commit: `main` before the branch

This document records a static security review of hacd and the hardening that followed. It is
meant as input for a later re-review: each finding lists where it was, what changed, and what is
still open.

## Scope and method

- Read-only review of the Rust backend (~8.8k LOC), the Svelte UI, Tauri config and capabilities,
  CI/release workflows and docs.
- No dynamic testing against a real Home Assistant and no network access.
- Threat model: a Home Assistant user with `notify` access to this PC, a malicious page inside the
  dashboard webview, manipulated push payloads, other local users, and supply-chain attacks.
  Full local account compromise and a stolen HA token are out of scope, matching `SECURITY.md`.

## Summary

| # | Severity | Finding | Status |
|---|----------|---------|--------|
| 1 | Medium | TLS trusted only bundled Mozilla roots, so a local/self-signed HA CA failed | Fixed |
| 2 | Low–Medium | `allow_external_images` fetched any http(s) URL (SSRF/CSRF against the LAN) | Open |
| 3 | Low | `command_open_url` opened any http(s) URL from HA (phishing) | Open (accepted) |
| 4 | Low | `settings.json` was world-readable; `ha_url` accepted embedded credentials | Fixed |
| 5 | Low | HA-supplied `webhook_id` was interpolated into a URL path unchecked | Fixed |
| 6 | Low | Sensitive IPC commands were callable from every window | Fixed |
| 7 | Low | One blocking thread per notification with buttons, no cap | Open |
| 8 | Low | `panic = "abort"` plus `Mutex::lock().unwrap()` in several places | Fixed |
| 9 | Process | No `cargo audit` / `npm audit` in CI | Fixed |
| 10 | Info | Media keys and volume bypass the action rate limit | Open (accepted) |
| 11 | Info | CSP allows inline styles | Open (accepted) |

## Fixed on this branch

### 1. TLS uses the system trust store

`reqwest` used the `rustls-tls` feature (bundled Mozilla roots) and `tokio-tungstenite` used
`rustls-tls-webpki-roots`. A Home Assistant instance with a certificate from a local CA therefore
failed in the API and WebSocket client while the dashboard webview (which uses WebView2/WebKitGTK
and the system store) worked. Users were pushed towards plain `http://`.

Changed in `src-tauri/Cargo.toml` to `rustls-tls-native-roots` for both crates. Certificate
verification stays on; this only widens which roots are trusted to the ones the OS trusts.

### 2. Settings file is private

`Settings::save` wrote `settings.json` with `std::fs::write`, which creates it as `0644` on Linux.
It holds no secrets, but the HA URL, dashboard URL, custom command paths, hotkeys and favorites are
not for other local users.

`src-tauri/src/app/settings.rs` now writes through `write_private`, which opens the file with mode
`0600` and also tightens an existing file. The atomic temp-file + rename behaviour is unchanged.
Covered by `settings_file_is_not_readable_by_other_users` (Unix only).

### 3. No credentials in `ha_url`

`parse_base_url` accepted `https://user:pass@host`. Those credentials would be stored in
`settings.json` and shown in the UI status. It now rejects a non-empty user name or password
(`src-tauri/src/ha/client.rs`, test `refuses_credentials_in_the_base_url`). The token is the only
credential hacd uses.

### 4. Webhook id is validated

`HaClient::webhook` builds `api/webhook/{webhook_id}`. A manipulated HA response (or a MITM on
`http://`) could have injected `../`, `?` or `#` into that path. `ha::registration::valid_webhook_id`
now requires 32–64 ASCII alphanumerics, checked in `app/connect.rs` right after registration.
Tests: `webhook_id_must_be_plain_alphanumeric`.

### 5. Sensitive commands only from the settings window

Tauri v2 does not gate application commands per window by default. The toast, flyout and overlay
windows could therefore call `connect`, `set_commands_config`, `install_update`, `set_hotkeys`,
`set_autostart` and `set_allow_external_images`. There is no XSS today, but one bug in a small
popup would have allowed adding a program to the allowlist.

`app/util.rs::require_main` checks the window label. All six commands now take a
`WebviewWindow` and return an error from any other window. The frontend calls are unchanged; Tauri
injects the window.

### 6. Mutex poisoning

`panic = "abort"` makes a panic fatal anyway, but `Mutex::lock().unwrap()` in the app glue would
turn one panic into a permanently unusable app if the panic strategy ever changes. The existing
`lock()` helper (ignores poisoning) moved to `src-tauri/src/sync.rs` so `ha` and `os` can use it
too, and the remaining non-test call sites in `app`, `ha/link.rs`, `ha/ws_client.rs` and
`os/notify.rs` were switched over.

### 7. Dependency audit in CI

`.github/workflows/ci.yml` has a new `audit` job: `cargo audit` for RustSec advisories and
`npm audit --omit=dev` for production npm dependencies. Dependabot already updates dependencies,
but a known advisory between releases now fails CI.

## Still open

### External notification images (SSRF)

With `allow_external_images` enabled, any HA user who can send a notification makes the PC issue
GET requests to arbitrary http(s) URLs (`ha/client.rs`). The response is only displayed for allowed
image MIME types and capped at 5 MiB, but the request itself can hit routers, NAS boxes or cloud
metadata endpoints. The fetch also runs inside the push loop and can delay later notifications.

Options: drop the feature (HA-origin images cover cameras), or add a host allowlist, and load
images off the push task.

### `command_open_url`

Opt-in and documented, but a compromised HA account can open arbitrary pages in the user's browser.
Acceptable for a personal tool; an optional domain allowlist or a confirmation for non-HA URLs would
reduce phishing risk.

### Notification threads on Linux

`os/notify.rs` blocks one thread per notification that has action buttons until it is closed. A
malicious HA user can send many. Set `expire_timeout` and/or cap concurrent native notifications.

### Rate limit for media keys and volume

`actions/mod.rs` exempts media keys and volume from the rate limiter. On Linux each media key spawns
a `playerctl` process, so a burst is possible. A token bucket would be more robust than "unlimited".

### CSP

`style-src 'unsafe-inline'` is common with Svelte. If nonces or hashes become practical, tighten it.

## Already solid

- Secrets only in the OS keyring, no plaintext fallback (`os/mod.rs`, `app/connect.rs`).
- `without_url()` on errors keeps the webhook id out of logs (`ha/client.rs`).
- Commands from HA are allowlist ids mapped to fixed programs, no shell, per-command rate limit,
  and a 30 s cancelable countdown for shutdown/restart (`actions/`, `os/command.rs`).
- Dashboard webview has no capabilities, is origin-locked and sends external links to the system
  browser (`app/dashboard.rs`, `ha/dashboard.rs`).
- No `{@html}` or dynamic HTML in the frontend; Svelte escaping is intact.
- Push payloads are length-capped and stripped of control characters (`ha/push.rs`).
- WebSocket frames/messages are capped at 16 MiB (`ha/ws_client.rs`).
- Updater verifies minisign signatures; CI actions are pinned by SHA with least-privilege
  permissions and build attestations.
- No tokens or keys in the repository; fixtures use dummy values.

## How to verify

```bash
cd src-tauri
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo audit

cd ..
npm run check
npm audit --omit=dev
```

The TLS change is the only one that alters runtime behaviour. Test it against an HA instance with a
certificate from a local CA (should now connect) and against one with an untrusted certificate
(must still fail).

## Notes for the next review

- Re-check the TLS change on all three platforms; `rustls-tls-native-roots` uses `schannel` on
  Windows and OpenSSL's probe on Linux.
- Confirm that no window besides `main` needs one of the gated commands.
- Consider whether `set_dashboard_config` and `set_sensor_enabled` should be gated as well; they
  are lower risk but still settings changes.
