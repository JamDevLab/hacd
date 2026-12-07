---
name: security-and-allowlist-guard
description: Security rules for secrets, PC commands triggered by Home Assistant, URLs, logging and the webview. Use when handling tokens/webhook ids, executing anything on the PC, opening URLs or apps, changing capabilities/CSP, or adding logging.
---

# Security and allowlist guard

## Secrets
- Long-lived token, `webhook_id`, `secret`: only via the `SecretStore` trait (OS keyring). Never in the settings file, logs, error messages, events to the UI, or test fixtures.
- Redact in `Debug` impls (`token: "***"`). Use a `Secret<String>` newtype without `Display`.
- If the keyring is unavailable (e.g. no Secret Service on Linux), show a clear error. No silent fallback to plaintext.

## Commands from HA to the PC
- HA can only send an **action id**. The id is looked up in the local allowlist (settings file, edited by the user in the UI). Not found → reject and log.
- Each allowlist entry is a fixed program + fixed args (`std::process::Command::new(prog).args([...])`). Never `sh -c` / `cmd /C` / `powershell -Command` with text from HA.
- If an action accepts a parameter (e.g. volume level), validate type and range in Rust before use. Free-text parameters are not allowed.
- Built-in actions (lock, sleep, shutdown) are off by default and enabled per action by the user.
- Destructive actions (shutdown, restart) show a cancelable desktop countdown first.

## URLs and webview
- Open URLs from HA only if scheme is `http`/`https` (via opener plugin). No `file:`, `javascript:` or custom schemes.
- The dashboard window has no Tauri capabilities. Local windows use a strict CSP in tauri.conf.json.
- TLS: verify certificates by default. "Allow self-signed" is an explicit, visible per-server option.

## Logging
- Log levels: info for state changes, debug for payloads with secrets redacted. No full HTTP headers.

## Review checklist (before commit)
- grep the diff for `token`, `webhook_id`, `secret`: none in plain logs/files?
- Any new `Command::new`? Only reachable via the allowlist?
- Any new capability permission? Justified and minimal?
