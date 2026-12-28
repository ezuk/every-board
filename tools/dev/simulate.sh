#!/bin/bash
# Runs a program that was built for the iPhone simulator, without starting the simulator's screen.
# Usage: tools/dev/simulate.sh program [arguments...]
# The program can read this Mac's files. Cargo runs tests this way:
#   CARGO_TARGET_AARCH64_APPLE_IOS_SIM_RUNNER=tools/dev/simulate.sh \
#     cargo test --target aarch64-apple-ios-sim -p ludii-core
# DEVICE names a simulator (an identifier from "xcrun simctl list devices"). Without it one is made for
# the run and deleted afterwards.
set -euo pipefail
device=${DEVICE:-}
if [ -z "$device" ]; then
  device=$(xcrun simctl create "ludii-run-$$" "${PHONE:-iPhone 17}")
  trap 'xcrun simctl delete "$device"' EXIT
fi
# These are what the tools read. The simulator only passes on names with this prefix.
for name in JOBS LUDII ORACLE; do
  [ -z "${!name:-}" ] || export "SIMCTL_CHILD_$name=${!name}"
done
xcrun simctl spawn --standalone "$device" "$@"
