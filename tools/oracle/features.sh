#!/bin/bash
# Lists Java's flags and limits for every finished game, option and ruleset in target/oracle/features.tsv.
# Usage: tools/oracle/features.sh
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
OUT=$REPO/target/oracle
"$REPO/tools/oracle/survey.sh" build
pids=()
for i in 0 1 2; do
  NOBUILD=1 HEAP=5g nice "$REPO/tools/oracle/run.sh" Features "$LUDII/Common/res/lud" "$OUT/features" $i 3 2> "$OUT/features-$i.err" & pids+=($!)
done
for p in "${pids[@]}"; do wait "$p"; done
LC_ALL=C sort -s -t "$(printf '\t')" -k1,1 "$OUT"/features/features-?.tsv > "$OUT/features.tsv"
echo "lines: $(wc -l < "$OUT/features.tsv")"
echo "failed: $(awk -F'\t' '$3 == "FAIL"' "$OUT/features.tsv" | wc -l)"
