# Development

**English** · [Deutsch](DEVELOPMENT.de.md)

Requirements: Rust (stable), Node 20+, on Linux the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and a running Secret Service (e.g. gnome-keyring).

```bash
npm ci
npm run tauri dev                                   # run the app
cd src-tauri && cargo test                          # unit tests
docker compose -f dev/ha/docker-compose.yml up -d   # local test Home Assistant on 127.0.0.1:8123
HA_TEST_URL=http://127.0.0.1:8123 HA_TEST_TOKEN=... cargo test -- --ignored   # integration test
```

## Windows installer from Linux (cross-compile)

Needs `clang`, `lld`, `llvm` and `nsis` (apt), `rustup target add x86_64-pc-windows-msvc` and
`cargo install --root .tools/cargo cargo-xwin`. The first build downloads the Windows SDK into `.tools/xwin-cache`.

```bash
npm run build:windows   # -> src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe
```

## Linux: keyring setup

Minimal and headless Linux setups (for example containers) have no unlocked keyring by default. Once per session:

```bash
sudo apt install gnome-keyring          # once
gnome-keyring-daemon --start --components=secrets
python3 dev/create-keyring.py       # only if no default keyring exists yet (shows a password dialog)
```

## Checks before a pull request

```bash
cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
cd .. && npm run check
```

For Windows-only code, check the Windows target from Linux: `cd src-tauri && cargo xwin clippy --target x86_64-pc-windows-msvc -- -D warnings` (cargo-xwin installed as above).

## Project structure

- `src-tauri/src/ha/`: HA protocol (registration, webhook payloads, WebSocket). No Tauri imports; tested against fixtures and a mock server.
- `src-tauri/src/os/`: one trait per OS capability, `cfg`-gated implementations plus a mock.
- `src-tauri/src/panel/`: quick panel layout (cards, validation, migration) and the card actions that become service calls. Pure.
- `src-tauri/src/sensors/`: turns `os` readings into HA sensor payloads.
- `src-tauri/src/actions/`: allowlisted PC commands that HA may trigger.
- `src-tauri/src/app/`: Tauri glue (tray, windows, IPC commands, settings, connection).
- `src/`: Svelte UI. It only displays; the logic is in Rust.
- `dev/ha/`: docker compose for a test Home Assistant on `127.0.0.1`.
- `docs/research/`: notes on the HA protocol and on similar projects.

## Releasing

1. Raise the version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `custom_components/hacd/manifest.json`, and move `[Unreleased]` in both changelogs to the new version.
2. Commit `Release X.Y.Z` and tag `vX.Y.Z`. Pushing the tag starts `.github/workflows/release.yml`. It checks that the tag matches all three versions, runs the tests, builds the installers, signs them for the updater, and publishes the release with `SHA256SUMS.txt` and `latest.json`.

One-time setup for the update signature:

1. `npm run tauri signer generate -- -w ~/.tauri/hacd.key`. Keep the private key outside the repository.
2. Paste the printed public key into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` (replacing the placeholder). The release workflow refuses to run while the placeholder is there.
3. Add the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

The release workflow turns on `bundle.createUpdaterArtifacts` itself, so local builds need no key.

### winget

winget installs from the public list [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). Each version is added there with a pull request that contains three small YAML files: the download address, its checksum and a description. The installer itself stays on GitHub Releases.

1. After the release, download its `SHA256SUMS.txt` and run `node tools/winget-manifest.mjs X.Y.Z SHA256SUMS.txt .tools/winget`. It prints the folder with the three files.
2. On Windows, check them with `winget validate <folder>`. For a test install, run `winget settings --enable LocalManifestFiles` once as administrator, then `winget install --manifest <folder>`.
3. Fork `microsoft/winget-pkgs`, copy the `manifests` folder into it and open a pull request, one per version. The first time, Microsoft's bot asks you to accept its contributor agreement (CLA). Automatic checks scan and install the package. The installer is not code-signed, so an antivirus false positive can hold it up.
4. Once it is merged, `winget install JamDevLab.HACompanionDesktop` works.

## Screenshots and social preview

`node tools/make-screenshots.mjs` renders the README screenshots with demo data (vite dev server, headless Chrome, a mocked Tauri API) into `docs/screenshots/{en,de}/` (settings, quick panel, Quick panel settings page, search overlay, dashboard, toast). `light-panel.png` is a capture of the light panel's window (`hacd-light-panel --demo`) and is not made by the script. Edit the `DEMO` data at the top of the script when pages call new commands. `node tools/make-social.mjs` builds `docs/social-preview.png` from them. Set `CHROME` if Chrome is not in a standard place.

`node tools/third-party-notices.mjs` renews the crate table in `THIRD-PARTY-NOTICES.md`. Run it after changing dependencies of the app or the light panel.
