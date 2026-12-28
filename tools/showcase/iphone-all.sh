#!/bin/bash
# Makes all the iPhone pictures of the showcase again, in a simulator that exists for this run.
# Usage: tools/showcase/iphone-all.sh [simulator to clone]
# The computer chooses the moves, so the positions differ from run to run.
set -uo pipefail
cd "$(dirname "$0")/../.."
device=$(xcrun simctl clone "${1:-ludii-ios-17}" ludii-test-showcase) || exit 1
trap 'xcrun simctl shutdown "$device" 2>/dev/null; xcrun simctl delete "$device"' EXIT
out=$PWD/target/showcase/iphone
failed=0

run() {
  tools/showcase/iphone.sh "$device" "$@" >"$out/last.log" 2>&1 || {
    echo "failed: $*" >&2
    failed=1
  }
}
scene() {
  local what=$1
  shift
  run testScene "SCENE=$what" "$@"
}

mkdir -p "$out"
tools/showcase/iphone.sh "$device" build || exit 1
run testLibrarySearchPage SCREENS=1
run testSettings SCREENS=1
run testLargestText SCREENS=1
scene "Chess|chess|20,20" THINK=1
run testResumed RESUMED=chess-dark "LOOK=-appearance dark" LIBRARY=1
run testPicked "PICK=Chess|picked|16"
scene "Backgammon|backgammon|22,16" THINK=0.5
scene "Go|go|40" THINK=0.7 "TOUR=-showTargets NO"
scene "Oware|oware|12,12" THINK=0.5
scene "Royal Game of Ur|ur|14" THINK=0.5
scene "Hex|hex|20,200" THINK=0.5
scene "Trax|trax|18" THINK=0.7
scene "Nine Men's Morris|morris|14" THINK=0.5
scene "Shogi|shogi|35,30" THINK=1
scene "Pachisi|pachisi|50" THINK=0.3
scene "Block|block|1" THINK=1
scene "Surakarta|surakarta|16" THINK=0.7
scene "Xiangqi|xiangqi|20" THINK=0.7 WIDE=1
# The picture of a phone on its side is stored upright.
[ ! -f "$out/xiangqi-wide.png" ] || sips -r 270 "$out/xiangqi-wide.png" >/dev/null
run testSudoku SUDOKU=24
run testSecrets SECRETS=55 THINK=0.3
run testLargestBoard LARGEST=30
# The names the showcase uses.
while read -r from to; do
  [ ! -f "$out/$from.png" ] || mv "$out/$from.png" "$out/$to.png"
done <<'NAMES'
page game-page-hex
page-options game-page-hex-options
large-library largest-text-library
chess-2 chess
chess-dark dark-table-chess
chess-dark-library dark-library
picked-picked chess-knight-picked
backgammon-2 backgammon
go-1 go
oware-2 oware
ur-1 royal-game-of-ur
hex-1 hex
hex-2 hex-won
trax-1 trax-won
morris-1 nine-mens-morris
shogi-2 shogi
pachisi-1 pachisi
block-1 block
surakarta-1 surakarta
xiangqi-wide xiangqi-sideways
sudoku-choosing sudoku-choosing-a-digit
pass lattaque-pass
secret-picked lattaque-secrets
taikyoku-zoomed-1 taikyoku-zoomed
NAMES
rm -f "$out/last.log"
exit $failed
