#!/bin/bash
# Plays games in Java and compares every turn with the traces in fixtures/traces: recorded games of
# Ludii, and random play of the games written for this project, in fixtures/games.
# Each game is played twice, in two separate programs, and both have to give the same trace. Java's own
# playouts have to go the same way. Then a trace with one altered result has to be noticed. The traces in
# fixtures/traces/puzzles are written by tools/oracle/puzzles.py instead.
# Usage: tools/oracle/golden.sh           with the reference in target/oracle, built if it is missing
#        tools/oracle/golden.sh clean     with a reference built from nothing in a temporary folder
#        tools/oracle/golden.sh linux     the same as clean, in a Linux container without a screen
#        tools/oracle/golden.sh accept    writes the traces
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
TRACES=$REPO/fixtures/traces
RECORDED=("board/space/line/Tic-Tac-Toe" "board/space/blocking/Tron" "puzzle/planning/Monty Hall Problem")
OWN=("Four Stones" "Four Stones to Avoid" "Ferry" "Ferry to Avoid" "Two Rounds" "Three Runners" "Still Life")
if [ "${1:-}" = linux ]; then
  exec docker run --rm -v "$REPO:/repo:ro" -v "$LUDII:/ludii:ro" -e LUDII=/ludii -e JDK=/opt/java/openjdk \
    eclipse-temurin:25-jdk bash -c 'set -e; (apt-get update && apt-get install -y git perl) > /dev/null 2>&1
      git config --global --add safe.directory /ludii && exec /repo/tools/oracle/golden.sh clean'
fi
WORK=$(mktemp -d "${TMPDIR:-/tmp}/ludii-golden.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
MODE=${1:-check}
[ "$MODE" != clean ] || export OUT="$WORK/oracle"

"$REPO/tools/oracle/survey.sh" build
play() { # folder
  mkdir "$1/own"
  for game in "${OWN[@]}"; do
    for seed in 1 2; do
      printf 'play\t%s\t%s\tdefault\t%s\t200\trandom\t%s\n' "$REPO/fixtures/games" "$game" $seed "$1/own/$game $seed.jsonl"
    done
  done > "$1/jobs.tsv"
  # These ask many questions on every move, so a few turns are enough: name, seed, turns.
  while IFS=: read -r game seed turns; do
    printf 'play\t%s\t%s\tdefault\t%s\t%s\trandom\t%s\n' "$REPO/fixtures/games" "$game" "$seed" "$turns" "$1/own/$game $seed.jsonl"
  done >> "$1/jobs.tsv" <<< "Lines:4:20
Line Stacks:1:20
Line Layers:15:28
Held Sites:3:12
Ferry:20:200
Falling Balls:1:60
Threats:2:20
Far Values:1:12
Far Values on Stacks:1:12
Quiet Stacks:1:14
Votes in Phases:3:40
Whose Hands:2:12
Weather Vanes:1:200
Left Behind:1:20"
  for game in "${RECORDED[@]}"; do
    mkdir -p "$1/$(dirname "$game")"
    printf 'replay\t%s\t%s\tdefault\t%s\t%s\n' "$LUDII/Common/res/lud" "$game" \
      "$LUDII/Player/res/random_trials/$game/RandomTrial_0.txt" "$1/$game.jsonl"
  done >> "$1/jobs.tsv"
  NOBUILD=1 HEAP=2g "$REPO/tools/oracle/run.sh" Traces batch "$1/jobs.tsv" 0 1
  rm "$1/jobs.tsv"
}
mkdir "$WORK/first" "$WORK/second"
play "$WORK/first" & play "$WORK/second" & wait %1 && wait %2
diff -r "$WORK/first" "$WORK/second" > /dev/null || { echo "Java gave two different traces"; exit 1; }

audit() { # games traces...
  printf '%s\n' "${@:2}" > "$WORK/audit.txt"
  NOBUILD=1 HEAP=2g "$REPO/tools/oracle/run.sh" Audit "$1" "$WORK/audit.txt" 0 1 || { echo "Java's own playouts differ"; exit 1; }
}
audit "$REPO/fixtures/games" "$WORK/first/own/"*.jsonl
RECORDED=("${RECORDED[@]/#/$WORK/first/}")
audit "$LUDII/Common/res/lud" "${RECORDED[@]/%/.jsonl}"

if [ "$MODE" = accept ]; then
  mkdir -p "$TRACES" && cp -R "$WORK/first/." "$TRACES/"
  exit
fi
diff -r -x puzzles "$TRACES" "$WORK/first" || { echo "The traces differ from those in fixtures/traces"; exit 1; }
cp -R "$TRACES" "$WORK/altered"
sed '$s/"winner":2/"winner":1/' "$TRACES/board/space/blocking/Tron.jsonl" > "$WORK/altered/board/space/blocking/Tron.jsonl"
if diff -r -x puzzles "$WORK/altered" "$WORK/first" > /dev/null; then
  echo "An altered winner went unnoticed"
  exit 1
fi
echo "$(find "$WORK/first" -name "*.jsonl" | wc -l | tr -d " ") traces are the same as in fixtures/traces, and an altered one is noticed"
