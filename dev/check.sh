#!/usr/bin/env bash
# All quality gates in one go (local replacement for CI until the repo is on GitHub).
# Usage: dev/check.sh            Linux gates + Windows clippy (if cargo-xwin is installed)
#        dev/check.sh --ha       additionally run the integration tests (needs HA_TEST_URL/HA_TEST_TOKEN)
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD

step() { printf '\n== %s\n' "$*"; }

step "svelte-check"
npm run --silent check

cd src-tauri
step "rustfmt"
cargo fmt --check
step "clippy (linux)"
cargo clippy --all-targets --quiet -- -D warnings
step "tests"
cargo test --quiet

if [[ -x "$root/.tools/cargo/bin/cargo-xwin" ]]; then
  step "clippy (windows, cross)"
  PATH="$root/.tools/cargo/bin:$PATH" XWIN_CACHE_DIR="$root/.tools/xwin-cache" \
    cargo xwin clippy --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings
else
  echo "skipping windows clippy: cargo-xwin not installed (see README)"
fi

if [[ "${1:-}" == "--ha" ]]; then
  step "integration tests against test HA"
  cargo test --quiet --test ha_integration -- --ignored
fi

step "all gates passed"
