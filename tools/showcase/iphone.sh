#!/bin/bash
# Takes the pictures of the iPhone app with the UI test ios/UITests/Showcase.swift.
# Usage: tools/showcase/iphone.sh <simulator> build
#        tools/showcase/iphone.sh <simulator> <test> [VARIABLE=value...]
# The pictures go to target/showcase/iphone. The app must have been built once (tools/ios.sh build).
set -euo pipefail
cd "$(dirname "$0")/../.."
device=$1 test=$2
shift 2
out=$PWD/target/showcase/iphone
mkdir -p "$out"
xcrun simctl bootstatus "$device" -b >/dev/null
xcrun simctl status_bar "$device" override --time 9:41 --batteryState charged --batteryLevel 100 \
  --cellularBars 4 --wifiBars 3
args=(-project ios/App.xcodeproj -scheme App -derivedDataPath target/ios -destination "id=$device")
if [ "$test" = build ]; then
  exec nice -n 10 xcodebuild build-for-testing "${args[@]}" -jobs 3 -quiet ARCHS=arm64
fi
variables=(TEST_RUNNER_SHOWCASE="$out")
for pair in "$@"; do variables+=("TEST_RUNNER_$pair"); done
env "${variables[@]}" nice -n 10 xcodebuild test-without-building "${args[@]}" \
  -parallel-testing-enabled NO -only-testing:"UITests/Showcase/$test"
