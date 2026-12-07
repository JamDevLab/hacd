---
name: rust-tdd-workflow
description: Test-first workflow and quality gates for the Rust code (unit tests, fixtures, mock HA server, integration tests against the docker test HA, clippy, fmt). Use when writing or changing any Rust logic, parsers, state machines or payload builders, and before reporting work as done.
---

# Rust TDD workflow

## Loop
1. Write one failing test that states the behaviour (red). Run it and see it fail for the right reason.
2. Minimal code to pass (green).
3. Clean up, keep tests green. Then the next test.
Tests for: every parser, payload builder, state machine (connection, registration), allowlist lookup, change detection. Not needed for: thin Tauri glue, trivial getters.

## Where tests live
- Unit tests in `#[cfg(test)] mod tests` at the bottom of the file.
- JSON fixtures in `src-tauri/tests/fixtures/<area>/<name>.json`, loaded with `include_str!`. Prefer real payloads captured from the test HA.
- Mock HA: an in-process tokio server (axum or a plain `tokio-tungstenite` listener) on `127.0.0.1:0` in `src-tauri/tests/support/`. Tests get its URL; nothing global.
- Integration tests against the docker test HA: `#[ignore]`, read `HA_TEST_URL` / `HA_TEST_TOKEN` from env, skip with a message if unset. Run with `cargo test -- --ignored`. Only localhost URLs.

## Style
- Test names describe behaviour: `update_payload_skips_unchanged_sensors`.
- Assert on parsed structs or `serde_json::Value`, not on formatted strings.
- No `sleep` in tests; use `tokio::time::pause()` / `advance()` for backoff and polling.
- Errors: `thiserror` enums per module; tests check the variant, not the message.

## Gates (all must pass before "done" and before every commit)
```bash
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run check
```
Report failing output honestly; do not mark work done with red gates.
