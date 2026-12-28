#!/bin/bash
# Builds and tests the iPhone app for the simulator.
# Usage: tools/ios.sh build       the games, the engine and the app
#        tools/ios.sh test        the same, then the unit and UI tests
#        tools/ios.sh paint [part of a name...]
#                                 paints the openings of all games, or of some, and compares them
#                                 with what the engine meant (docs/TESTING.md)
#        tools/ios.sh test-games  the tests of the build that tests all games, with a very small pack
#        tools/ios.sh check       builds the app for players and looks for anything of the test in it
#        tools/ios.sh games [--break digest|touch|drawing] [part of a name...]
#                                 runs the all-games test (docs/TESTING.md) in simulators
# DEVICE names the simulator to test on (an identifier from "xcrun simctl list devices"). Without it
# a simulator is made for the run and deleted afterwards. ONLY limits the tests, as in
# ONLY=Tests/PaintingTests. PHONE is the kind of iPhone to simulate ("iPhone 17").
# For the all-games test: JOBS is how many simulators share it (4), TEST_PACK a test pack that is
# already there, and TEXT a size for all text, as in TEXT=accessibility-extra-extra-extra-large.
# Everything built goes to target/.
set -euo pipefail
cd "$(dirname "$0")/.."
PROFILE=${PROFILE:-release}
export PROFILE
derived=$PWD/target/ios
apps=$PWD/target/apps
products=$derived/Build/Products
phone=${PHONE:-iPhone 17}
arguments=("$@")

# Stops here while the owner uses the Mac: the apps in a simulator start too slowly then, and macOS
# shows a message for each (tools/dev/light.py).
no_simulator_in_light_mode() {
  local until=0 file=${TMPDIR:-/tmp}/ludii-heavy/light-until
  [ -r "$file" ] && read -r until <"$file"
  [ "$(date +%s)" -lt "$until" ] || return 0
  echo "The owner is using the Mac, so no simulator may run now. Do the rest of the work and" \
    "report what still has to run in a simulator." >&2
  exit 3
}

# Runs a command when it is its turn, unless the whole script already has one.
heavy() {
  if [ -n "${IN_TURN:-}" ]; then "$@"; else tools/dev/heavy.sh "$@"; fi
}

# Waits for one turn for everything that follows.
turn() {
  [ -n "${IN_TURN:-}" ] || exec env IN_TURN=1 tools/dev/heavy.sh tools/ios.sh "${arguments[@]}"
}

# The app talks to nobody: fails if the built program uses anything of Apple's that opens a
# connection, or the engine uses the network of Rust. The build keeps the unused sockets of Rust's
# library, so those are not looked for.
offline() {
  local app=$derived/Build/Products/Debug-iphonesimulator/App.app
  [ -f "$app/App" ] || { echo "There is no app at $app to look into" >&2; return 1; }
  local found
  found=$(for file in "$app"/App "$app"/App.debug.dylib; do
    [ -f "$file" ] || continue
    otool -L "$file" | grep -E '/(WebKit|JavaScriptCore|Network|CFNetwork)\.framework' || true
    nm -u "$file" | grep -E 'NSURLSession|NSURLConnection|CFSocket|CFStream|_nw_connection' || true
  done
  grep -rn 'std::net' crates/*/src || true)
  if [ -n "$found" ]; then
    echo "The app can reach the network:" >&2
    echo "$found" >&2
    return 1
  fi
  echo "The app has nothing that opens a connection"
}

xcode() {
  local scheme=$1
  shift
  heavy xcodebuild "$@" -project ios/App.xcodeproj -scheme "$scheme" \
    -derivedDataPath "$derived" -jobs 3 -quiet
}

prepare() {
  heavy tools/build.sh pack
  heavy tools/build.sh ios-sim
}

# The same with the engine that only the test build links.
prepare_games() {
  heavy tools/build.sh pack
  heavy env TESTING=1 tools/build.sh ios-sim
}

# The simulator to test on, made for the run unless DEVICE names one.
simulator() {
  device=${DEVICE:-}
  if [ -z "$device" ]; then
    device=$(xcrun simctl create "ludii-test-$$" "$phone")
    trap 'xcrun simctl shutdown "$device" 2>/dev/null; xcrun simctl delete "$device"' EXIT
  fi
}

# Compares what the app has painted with what the engine meant. The images that were painted with a
# fault have to be told apart from it.
compare_painted() {
  target/release/ludii paint check "$apps/$1" "$apps/$1-ios" || return 1
  if target/release/ludii paint check "$apps/$1" "$apps/$1-ios-ends" >/dev/null; then
    echo "Lines without round ends were not noticed." >&2
    return 1
  fi
  echo "The app paints what the engine means, and lines without round ends would be noticed."
}

test_engine_words="chance results are numbers of 16 hexadecimal digits each"

# Fails if a built app holds anything of the all-games test.
check_app() {
  local app=$1 found=()
  local program=$app/App
  [ -f "$program" ] || { echo "There is no app at $app" >&2; return 1; }
  [ -z "$(find "$app" -name 'tests-*.jsonl' -o -name index.json -o -name tests -type d)" ] ||
    found+=("a test pack")
  ! LC_ALL=C grep -qa -e AllGamesModel -e AllGamesScreen -e RecordingPlayer "$app"/App* ||
    found+=("the code of the test screen")
  # What only that engine says. The linker leaves out names that nobody calls.
  grep -rq "$test_engine_words" crates/ludii-app/src || { echo "The engine no longer says: $test_engine_words" >&2; return 1; }
  ! LC_ALL=C grep -qa "$test_engine_words" "$app"/App* || found+=("the engine of the test")
  [[ $(/usr/libexec/PlistBuddy -c "Print CFBundleIdentifier" "$app/Info.plist") != *.test ]] ||
    found+=("the identifier of the test build")
  if [ ${#found[@]} -gt 0 ]; then
    printf '%s holds %s\n' "$app" "$(IFS=,; echo "${found[*]}")" >&2
    return 1
  fi
}

check() {
  prepare
  xcode App build -configuration Release -destination 'generic/platform=iOS Simulator' ARCHS=arm64
  check_app "$products/Release-iphonesimulator/App.app"
  ! nm -g ios/Engine/Ludii.xcframework/*/libludii_swift.a 2>/dev/null |
    grep -q ludii_engine_for_testing || { echo "ios/Engine holds an engine of the test" >&2; return 1; }
  echo "The app for players holds nothing of the all-games test."
}

# Runs the test pack in simulators made for the run, and collects one report.
games() {
  # What passes on one iPhone has not been tried on another.
  local variant=${PHONE:+-$PHONE}${TEXT:+-$TEXT}.jsonl
  variant=${variant//[^A-Za-z0-9.-]/-}
  local fault=() report=$apps/report-ios$variant jobs=${JOBS:-4} tests=$apps/tests
  [ -z "${TEST_PACK:-}" ] || tests=$(cd "$TEST_PACK" && pwd)
  [ "$jobs" -ge 1 ] || { echo "JOBS has to be 1 or more" >&2; return 2; }
  if [ "${1:-}" = --break ]; then
    fault=(-games.break "${2:?which fault: digest, touch or drawing}")
    report=$apps/report-ios-broken-$2$variant
    rm -f "$report"
    shift 2
  fi
  prepare_games
  [ -n "${TEST_PACK:-}" ] || heavy target/release/ludii tests "$tests" "$@"
  xcode AllGames build -configuration Testing -destination 'generic/platform=iOS Simulator' \
    ARCHS=arm64 TEST_PACK="$tests"
  local app=$products/Testing-iphonesimulator/App.app
  local bundle
  bundle=$(/usr/libexec/PlistBuddy -c "Print CFBundleIdentifier" "$app/Info.plist")

  work=$(mktemp -d "${TMPDIR:-/tmp}/ludii-games.XXXXXX")
  devices=()
  runners=()
  # Whatever ends the run, what has been tested is kept and the simulators go.
  trap 'finish_games' EXIT
  trap 'exit 130' INT TERM HUP

  target=$report

  local part
  for ((part = 0; part < jobs; part++)); do
    devices+=("$(xcrun simctl create "games-iphone-$$-$part" "$phone")")
  done
  local began=$SECONDS
  for ((part = 0; part < jobs; part++)); do
    run_part "$part" "$jobs" "$app" "$bundle" ${fault[@]+"${fault[@]}"} &
    runners+=($!)
  done
  local failed=0 runner
  for runner in "${runners[@]}"; do wait "$runner" || failed=1; done
  echo "The simulators ran for $((SECONDS - began)) seconds."
  collect || return 1
  [ "$failed" = 0 ] || echo "A simulator could not run its part to the end." >&2
  target/release/ludii tests count "$tests" "$report" && [ "$failed" = 0 ]
}

# Runs the share of one simulator, starting the app again if it ends before it is done.
run_part() {
  local part=$1 jobs=$2 app=$3 bundle=$4
  shift 4
  local device=${devices[$part]} name=report.jsonl
  [ $# = 0 ] || name=report-broken-$2.jsonl
  xcrun simctl boot "$device"
  xcrun simctl bootstatus "$device" >/dev/null
  [ -z "${TEXT:-}" ] || xcrun simctl ui "$device" content_size "$TEXT"
  xcrun simctl install "$device" "$app"
  local folder
  folder=$(xcrun simctl get_app_container "$device" "$bundle" data)/Documents/AllGames
  mkdir -p "$folder"
  [ ! -f "$target" ] || cp "$target" "$folder/$name"
  echo "$folder/$name" >"$work/where-$part"
  local stuck=0 size=0 now
  until [ -f "$folder/done-$part" ]; do
    SIMCTL_CHILD_NSUnbufferedIO=YES xcrun simctl launch --console --terminate-running-process "$device" "$bundle" \
      -games.run -games.exit -games.part "$part" -games.parts "$jobs" "$@" \
      >>"$work/log-$part" 2>&1 || true
    [ -f "$folder/done-$part" ] && break
    # A recording that ends the app adds to the report. Without that, nothing will change.
    now=$(wc -c <"$folder/$name" 2>/dev/null || echo 0)
    if [ "$now" -gt "$size" ]; then stuck=0; else stuck=$((stuck + 1)); fi
    size=$now
    if [ "$stuck" -ge 3 ]; then
      echo "Simulator $part makes no progress. The last of its log:" >&2
      tail -20 "$work/log-$part" >&2
      return 1
    fi
  done
}

# Puts what the simulators have added into the one report. With --stopped, the run was stopped from
# outside, and the recordings that were running are not held against them.
collect() {
  local where parts=()
  for where in "$work"/where-*; do
    [ ! -f "$where" ] || [ ! -f "$(cat "$where")" ] || parts+=("$(cat "$where")")
  done
  mkdir -p "$(dirname "$target")"
  target/release/ludii tests join "$target" "$@" ${parts[@]+"${parts[@]}"}
  [ ! -f "$target" ] || echo "Report: $target"
}

finish_games() {
  local status=$? runner device
  trap - EXIT
  for runner in ${runners[@]+"${runners[@]}"}; do kill "$runner" 2>/dev/null || true; done
  if [ -n "$(jobs -p)" ]; then
    for device in ${devices[@]+"${devices[@]}"}; do xcrun simctl shutdown "$device" 2>/dev/null || true; done
  fi
  # A run that was interrupted has not collected yet.
  [ "$status" != 130 ] || collect --stopped || true
  for device in ${devices[@]+"${devices[@]}"}; do
    xcrun simctl shutdown "$device" 2>/dev/null || true
    xcrun simctl delete "$device" 2>/dev/null || true
  done
  cat "$work"/log-* >"${target%.jsonl}.log" 2>/dev/null || true
  rm -rf "$work"
  exit "$status"
}

case "${1:-}" in test | paint | test-games | games) no_simulator_in_light_mode ;; esac
case "${1:-}" in
  build)
    prepare
    xcode App build -destination 'generic/platform=iOS Simulator' ARCHS=arm64
    offline
    ;;
  test)
    prepare
    simulator
    only=()
    [ -n "${ONLY:-}" ] && only=("-only-testing:$ONLY")
    rm -rf "$apps"/paint-ios "$apps"/paint-ios-ends
    xcode App test -destination "id=$device" -parallel-testing-enabled NO ${only[@]+"${only[@]}"}
    # A run of some of the tests may have painted nothing.
    [ -n "${ONLY:-}" ] && [ ! -d "$apps/paint-ios" ] || compare_painted paint
    ;;
  paint)
    turn
    shift
    prepare
    [ $# -gt 0 ] || set -- all
    target/release/ludii paint write "$apps/paint-all" "$@"
    simulator
    rm -rf "$apps"/paint-all-ios "$apps"/paint-all-ios-ends
    TEST_RUNNER_PAINT=paint-all xcode App test -destination "id=$device" \
      -parallel-testing-enabled NO -only-testing:Tests/BoardsTests
    compare_painted paint-all
    ;;
  test-games)
    turn
    prepare_games
    # The last two run long enough to be interrupted.
    heavy target/release/ludii tests "$apps/tiny" line/Tic-Tac-Toe escape/Tavli "shogi/Yonin Seireigi"
    simulator
    # Only this build can make its engine fail, for one of the EngineTests.
    only=(-only-testing:Tests/AllGamesTests -only-testing:Tests/EngineTests
      -only-testing:UITests/AllGamesUITests)
    [ -z "${ONLY:-}" ] || only=("-only-testing:$ONLY")
    xcode AllGames test -destination "id=$device" -parallel-testing-enabled NO \
      TEST_PACK="$apps/tiny" "${only[@]}"
    ;;
  check)
    turn
    check
    ;;
  games)
    turn
    shift
    games "$@"
    ;;
  *)
    sed -n '2,/^[^#]/s/^#//p' "$0" >&2
    exit 2
    ;;
esac
