#!/bin/bash
# Hashes the boards of every finished game, option and ruleset into target/oracle/boards.tsv.
# Usage: tools/oracle/boards.sh                               everything
#        tools/oracle/boards.sh one <game> <choice> <file>    the full text of one board
#        tools/oracle/boards.sh odd [count] [seed]            3000 random boards, into target/oracle/odd-boards.tsv
#        tools/oracle/boards.sh text <equipment> <file>       the full text of a board made up on the spot
# SHARDS (3) run first. Games with a failed choice are then run again alone with more memory.
# Fails if any choice still has no board.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
OUT=${OUT:-$REPO/target/oracle}
DIR=$OUT/boards
# Makes sines and cosines equal StrictMath, and so the same on every machine.
STRICT="-XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_dsin,_dcos,_dtan,_dexp,_dlog,_dlog10,_dpow"
if [ "${1:-}" = one ]; then
  exec "$REPO/tools/oracle/run.sh" $STRICT Boards one "$LUDII/Common/res/lud" "$2" "$3" "$4"
fi
"$REPO/tools/oracle/survey.sh" build
java() { NOBUILD=1 "$REPO/tools/oracle/run.sh" -XX:+UseSerialGC $STRICT Boards "$@"; }
if [ "${1:-}" = text ]; then
  java text "$2" "$3"
  exit
fi
if [ "${1:-}" = odd ]; then
  "$REPO/tools/oracle/odd_boards.py" "${2:-3000}" "${3:-1}" > "$OUT/odd-boards.txt"
  rm -f "$OUT/odd-boards.all" "$OUT/odd-boards.err"
  # Status 3 is a board that took too long. Java starts again after it.
  until java texts "$OUT/odd-boards.txt" "$OUT/odd-boards.all" 2>> "$OUT/odd-boards.err"; do [ $? = 3 ]; done
  grep -v "TooSlow$" "$OUT/odd-boards.all" > "$OUT/odd-boards.tsv"
  echo "boards: $(wc -l < "$OUT/odd-boards.tsv") of $(wc -l < "$OUT/odd-boards.txt"), the others took too long"
  exit
fi
rm -rf "$DIR"
mkdir -p "$DIR/heavy"
run() { NOBUILD=1 HEAP=$1 "$REPO/tools/oracle/run.sh" -XX:+UseSerialGC $STRICT ${4:+-Donly="$4"} Boards all "$LUDII/Common/res/lud" "$2" ${3/\// } 2> "$2/boards-${3%/*}.err"; }
pids=()
SHARDS=${SHARDS:-3}
for ((i = 0; i < SHARDS; i++)); do run 3g "$DIR" $i/$SHARDS & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
cat "$DIR"/boards-*.tsv > "$DIR/first.tsv"

awk -F'\t' '$3 == "FAIL" {print $1}' "$DIR/first.tsv" | uniq > "$DIR/heavy.txt"
if [ -s "$DIR/heavy.txt" ]; then
  echo "second pass with 10g:"; cat "$DIR/heavy.txt"
  run 10g "$DIR/heavy" 0/1 "$DIR/heavy.txt"
  awk -F'\t' 'NR==FNR {h[$0]; next} !($1 in h)' "$DIR/heavy.txt" "$DIR/first.tsv" | cat - "$DIR/heavy/boards-0.tsv" > "$DIR/merged.tsv"
else
  cp "$DIR/first.tsv" "$DIR/merged.tsv"
fi
# Sorted by game; the stable sort keeps each game's choices in order.
LC_ALL=C sort -s -t "$(printf '\t')" -k1,1 "$DIR/merged.tsv" > "$OUT/boards.tsv"
echo "lines: $(wc -l < "$OUT/boards.tsv")"
echo "games: $(cut -f1 "$OUT/boards.tsv" | uniq | wc -l)"
echo "failed: $(awk -F'\t' '$3 == "FAIL"' "$OUT/boards.tsv" | wc -l)"
! awk -F'\t' '$3 == "FAIL"' "$OUT/boards.tsv" | grep .
