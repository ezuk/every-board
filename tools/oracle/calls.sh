#!/bin/bash
# Records the call trees of every finished game and choice. Output: calls/, expanded/ and calls.tsv.
# Usage: [HEAP=4g] tools/oracle/calls.sh [out-dir]   (default: target/oracle)
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
export LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
OUT=${1:-$REPO/target/oracle}
mkdir -p "$OUT"
"$REPO/tools/oracle/survey.sh" build
rm -rf "$OUT/calls" "$OUT/expanded"
rm -f "$OUT"/calls-?.tsv "$OUT/calls.tsv"
pids=()
for i in 0 1 2; do
  NOBUILD=1 "$REPO/tools/oracle/run.sh" CallTrees all "$LUDII/Common/res/lud" "$OUT" $i 3 2> "$OUT/calls-$i.err" &
  pids+=($!)
done
for p in "${pids[@]}"; do wait "$p" || { echo "A shard failed, see $OUT/calls-?.err"; exit 1; }; done
# Stable sort by game keeps each game's choices in their own order.
cat "$OUT"/calls-?.tsv | LC_ALL=C sort -s -t "$(printf '\t')" -k1,1 > "$OUT/calls.tsv"
echo "rows: $(wc -l < "$OUT/calls.tsv")"
echo "failures: $(awk -F'\t' '$3 == "FAIL"' "$OUT/calls.tsv" | wc -l)"
echo "error lines: $(cat "$OUT"/calls-?.err | wc -l)"
