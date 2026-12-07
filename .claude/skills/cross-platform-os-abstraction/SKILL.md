---
name: cross-platform-os-abstraction
description: How OS-specific code is structured (traits, cfg-gated implementations, mocks). Use when adding or changing anything that reads system state or acts on the OS: sensors (CPU, RAM, battery, idle, camera, mic, audio, media), secret storage, autostart, running commands, locking the screen.
---

# Cross-platform OS abstraction

## Structure
- `src-tauri/src/os/mod.rs` declares one trait per capability, e.g. `SystemInfo`, `IdleTime`, `SecretStore`, `MediaDevices`, `PowerControl`.
- Implementations in `os/<capability>/{windows,linux,macos}.rs`, selected with `#[cfg(target_os = "...")]` **only inside `os/`**. Code outside `os/` never uses `cfg(target_os)`.
- Every trait has a `Mock` implementation (`os/<capability>/mock.rs`, `#[cfg(test)]` or behind a `mock` feature) with settable values for tests.
- Prefer a cross-platform crate (e.g. `sysinfo`, `keyring`) in one shared impl over three hand-written ones.

## Rules
- Traits are small and return plain data (`Option<f32>`, own structs), not crate types. This keeps `sensors/` testable with mocks.
- Unsupported on this OS → return `Ok(None)` or `Err(OsError::Unsupported)`. Never `panic!`, never `unimplemented!()` in shipped code.
- Readings must be cheap or cached; sensors poll them every few seconds.
- Blocking OS calls run in `tokio::task::spawn_blocking`.
- Windows APIs via the `windows` crate (official), not raw FFI. Linux via `/proc`, `/sys`, D-Bus (`zbus`), or PipeWire/Pulse tools where needed.
- Each impl gets a short doc comment with the mechanism and its source (registry key, D-Bus interface, file path), so humans can verify it.

## Testing
- Logic around the trait (thresholds, formatting, change detection) is tested with the Mock.
- Real impls get a smoke test that only asserts "does not error" and is `#[ignore]` when it needs hardware (camera, battery).
- macOS impls may be stubs returning `Unsupported` until macOS is in scope; mark them `// shortcut: macOS not implemented, upgrade when macOS CI exists`.
