#!/bin/bash
# Gets a fresh checkout ready to build. It changes this folder only, except that cargo installs
# wasm-bindgen if the right version is missing, and rustup the pinned version of Rust.
# Usage: tools/bootstrap.sh [--browsers]    also fetches the browsers of the website's tests
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-}" in
  "" | --browsers) ;;
  *) sed -n '2,4p' "$0" >&2; exit 2 ;;
esac

need() {
  command -v "$1" >/dev/null || { echo "Missing: $1. $2" >&2; exit 1; }
}

need python3 "Install Python 3."
need rustup "Install it from https://rustup.rs."
need node "Install Node 22.18 or newer."
need npm "It comes with Node."
node -e 'const [major, minor] = process.versions.node.split(".").map(Number)
process.exit(major > 22 || (major === 22 && minor >= 18) ? 0 : 1)' ||
  { echo "Node $(node --version) is too old: 22.18 or newer is needed." >&2; exit 1; }

# Installs the version and targets of rust-toolchain.toml.
rustup toolchain install
cargo fetch --locked

wanted=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $wanted" ]; then
  cargo install wasm-bindgen-cli --version "$wanted" --locked
fi

(cd web && npm ci --no-audit --no-fund)
if [ "${1:-}" = --browsers ]; then
  if [ "$(uname)" = Linux ]; then
    (cd web && npx playwright install --with-deps)
  else
    (cd web && npx playwright install)
  fi
fi

command -v wasm-opt >/dev/null || echo "Optional: wasm-opt (binaryen) makes the engine smaller."
if [ "$(uname)" = Darwin ] && ! xcodebuild -version >/dev/null 2>&1; then
  echo "Optional: Xcode 27, for the iPhone app and the Swift package."
fi
echo "Ready. README.md has the next commands."
