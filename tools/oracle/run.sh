#!/bin/bash
# Runs one Java reference tool. Builds the reference first if needed.
# Usage: [HEAP=4g] tools/oracle/run.sh Class [arguments...]
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
JDK=${JDK:-/opt/homebrew/opt/openjdk@25}
OUT=${OUT:-$REPO/target/oracle}
[ "${NOBUILD:-}" = 1 ] || "$REPO/tools/oracle/survey.sh" build
LIBS=$(ls "$LUDII"/Common/lib/*.jar "$LUDII"/Player/lib/*.jar | tr '\n' ':')
export LUDII
exec "$JDK/bin/java" -Xmx"${HEAP:-4g}" -Xss512m -Djava.awt.headless=true -cp "$OUT/tools:$OUT/ludii-ref.jar:$LIBS" "$@"
