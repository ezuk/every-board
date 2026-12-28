#!/bin/bash
# Builds the two packages and plays a game through each.
# Usage: tools/examples.sh        both
#        tools/examples.sh web    packages/web and examples/web, in a browser
#        tools/examples.sh swift  Package.swift, for a Mac with examples/swift and for the iPhone
# It needs what tools/bootstrap.sh --browsers gets ready, and Xcode for the second. Heavy steps wait
# their turn, unless IN_TURN=1 says that the whole script already has one.
set -euo pipefail
cd "$(dirname "$0")/.."
export PROFILE=${PROFILE:-release}

heavy() {
  if [ -n "${IN_TURN:-}" ]; then "$@"; else tools/dev/heavy.sh "$@"; fi
}

web() {
  heavy tools/build.sh web
  heavy node web/tools/examples.ts
}

swift_package() {
  local last
  heavy tools/build.sh ios-sim
  last=$(heavy swift run --package-path examples/swift --scratch-path "$PWD/target/swift" \
    ferry fixtures/games/Ferry.lud | tail -1)
  [[ $last =~ wins|Draw ]] || { echo "examples/swift did not finish its game: $last" >&2; return 1; }
  echo "examples/swift: a whole game was played through the Swift package. $last"
  heavy xcodebuild build -quiet -scheme LudiiEngine -destination 'generic/platform=iOS Simulator' \
    -derivedDataPath "$PWD/target/swift-ios" ARCHS=arm64
  echo "Package.swift: built for the iPhone simulator"
}

case "${1:-}" in
  web) web ;;
  swift) swift_package ;;
  "")
    web
    if [ "$(uname)" = Darwin ]; then
      swift_package
    else
      echo "examples/swift: not run, it needs a Mac"
    fi
    ;;
  *) sed -n '2,/^[^#]/s/^#//p' "$0" >&2; exit 2 ;;
esac
