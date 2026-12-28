#!/bin/bash
# Builds the website from a fresh clone of the last commit.
set -euo pipefail
S=$(mktemp -d)
git clone -q "$(git rev-parse --show-toplevel)" $S/clone
cd $S/clone

export CARGO_BUILD_JOBS=3
git log -1 --format='commit %H'
rustc --version; node --version; npm --version; wasm-bindgen --version; wasm-opt --version
PROFILE=ship tools/build.sh pack
tools/build.sh web
cd web
npm ci --offline --no-audit --no-fund
npm run build
shasum -a 256 dist/index.html dist/sw.js dist/assets/*
git -C .. status --short
