#!/bin/bash
# Builds the engine and the game pack for the apps. Everything it writes is left out of git.
# Usage: tools/build.sh pack     the games and pictures of their boards, in target/apps, with the
#                                sample for the painting test (docs/TESTING.md)
#        tools/build.sh web      WASM and its bindings, in web/engine
#        tools/build.sh author   the checker for authors of games, in packages/author/engine
#        tools/build.sh ios      a framework for the iPhone, its simulator and the Mac, in ios/Engine
#        tools/build.sh ios-sim  the same without the iPhone
# The web engine is also written to packages/web, a package for other programs. The framework is
# the binary part of the Swift package in Package.swift.
# While working, PROFILE=release makes the engine much quicker to build. The default is ship.
# TESTING=1 adds what the all-games test needs (docs/TESTING.md). Never ship such a build.
# The iPhone framework of such a build goes to ios/Engine/Testing, and no package is written.
set -euo pipefail
cd "$(dirname "$0")/.."
PROFILE=${PROFILE:-ship}
FEATURES=
[ "${TESTING:-0}" = 0 ] || FEATURES=testing

pack() {
  cargo build --quiet --release -p ludii-runner
  target/release/ludii pack target/apps
  target/release/ludii paint write target/apps/paint
}

# Turns a crate into WASM: its name, the folder, the name there and any features.
wasm() {
  local wanted crate=$1 into=$2 name=$3
  wanted=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)
  if [ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $wanted" ]; then
    echo "Run: cargo install wasm-bindgen-cli --version $wanted --locked" >&2
    exit 1
  fi
  cargo build --quiet --profile "$PROFILE" -p "$crate" ${4:+--features "$4"} --target wasm32-unknown-unknown
  wasm-bindgen --target web --out-dir "$into" --out-name "$name" \
    "target/wasm32-unknown-unknown/$PROFILE/${crate//-/_}.wasm"
  if [ "$PROFILE" = ship ] && command -v wasm-opt >/dev/null; then
    # Only features that every browser of the last few years has.
    wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
      --enable-mutable-globals --enable-reference-types --enable-multivalue \
      "$into/${name}_bg.wasm" -o "$into/${name}_bg.wasm"
  fi
  ls -l "$into/${name}_bg.wasm"
}

OUT=web/engine

web() {
  wasm ludii-wasm "$OUT" ludii "$FEATURES"
  [ -n "$FEATURES" ] || web_package
}

# The engine with its types, as a package.
web_package() {
  local version
  version=$(sed -n '/^\[workspace.package\]$/,/^$/s/^version = "\(.*\)"/\1/p' Cargo.toml)
  if ! grep -q "\"version\": \"$version\"" packages/web/package.json; then
    echo "packages/web/package.json has another version than Cargo.toml ($version)" >&2
    exit 1
  fi
  if [ ! -x web/node_modules/.bin/tsc ]; then
    echo "packages/web was not written: it needs npm ci in web/" >&2
    return
  fi
  rm -rf packages/web/engine packages/web/types
  mkdir -p packages/web/engine
  cp web/engine/ludii.js web/engine/ludii.d.ts web/engine/ludii_bg.wasm packages/web/engine/
  web/node_modules/.bin/tsc --declaration --emitDeclarationOnly --rewriteRelativeImportExtensions \
    --strict --exactOptionalPropertyTypes --skipLibCheck --target es2023 --module esnext \
    --moduleResolution bundler --outDir packages/web/types web/src/engine/protocol.ts
  cp LICENSE NOTICE.md THIRD-PARTY.md packages/web/
}

author() {
  local into=packages/author/engine
  wasm ludii-author-wasm "$into" author
  mv "$into/author.js" "$into/author.mjs"
  rm -f "$into"/*.d.ts
  python3 - "$into/definitions.json" <<'PYTHON'
import json, pathlib, sys
games = pathlib.Path("games")
files = {path.relative_to(games).as_posix(): path.read_text() for path in sorted(games.glob("def/**/*.def"))}
pathlib.Path(sys.argv[1]).write_text(json.dumps(files, ensure_ascii=False, indent=0))
PYTHON
}

ios() {
  local targets=("$@") into=ios/Engine libraries=() target
  if [ -n "$FEATURES" ]; then
    # An engine for the all-games test lies apart, where no build for players looks.
    into=ios/Engine/Testing
  else
    # The Swift package also runs on a Mac.
    targets+=(aarch64-apple-darwin)
  fi
  for target in "${targets[@]}"; do
    IPHONEOS_DEPLOYMENT_TARGET=18.0 MACOSX_DEPLOYMENT_TARGET=15.0 cargo build --quiet --profile "$PROFILE" -p ludii-swift --features "$FEATURES" --target "$target"
    libraries+=(-library "target/$target/$PROFILE/libludii_swift.a" -headers crates/ludii-swift/include)
  done
  rm -rf "$into/Ludii.xcframework"
  xcodebuild -create-xcframework "${libraries[@]}" -output "$into/Ludii.xcframework"
}

case "${1:-}" in
  pack) pack ;;
  web) web ;;
  author) author ;;
  web-testing) OUT=target/apps/web-testing FEATURES=testing web ;;
  ios) ios aarch64-apple-ios aarch64-apple-ios-sim ;;
  ios-sim) ios aarch64-apple-ios-sim ;;
  *) sed -n '2,/^[^#]/s/^#//p' "$0" >&2; exit 2 ;;
esac
