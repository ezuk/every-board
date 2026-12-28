#!/bin/bash
# Draws positions with Ludii's own drawing code, headless. Builds what it needs first (NOBUILD=1 skips that).
# Usage: [HEAP=4g] tools/oracle/images.sh one <lud dir> <game> <choice> <recording|-> <move|start|middle|end> <pixels> <png>
#        [HEAP=4g] tools/oracle/images.sh batch <job file> <shard> <shards>
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=$(cd "${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}" && pwd)
JDK=${JDK:-/opt/homebrew/opt/openjdk@25}
OUT=${OUT:-$REPO/target/oracle}
OUT=$(mkdir -p "$OUT" && cd "$OUT" && pwd)
export LUDII OUT
LIBS=$(ls "$LUDII"/Common/lib/*.jar "$LUDII"/Player/lib/*.jar | tr '\n' ':')

if [ "${NOBUILD:-}" != 1 ]; then
  "$REPO/tools/oracle/survey.sh" build
  if [ ! -f "$OUT/view.jar" ]; then
    rm -rf "$OUT/view-classes"
    mkdir -p "$OUT/view-classes"
    # Player also holds experiments that need more modules, so only its app package is listed
    find "$LUDII/ViewController/src" "$LUDII/Player/src/app" -name '*.java' | sed 's/.*/"&"/' > "$OUT/view-sources.txt"
    "$JDK/bin/javac" -parameters -nowarn -proc:none -encoding UTF-8 -cp "$OUT/ludii-ref.jar:$LIBS" -sourcepath "$LUDII/ViewController/src:$LUDII/Player/src:$LUDII/Evaluation/src:$LUDII/Mining/src:$LUDII/Generation/src" -d "$OUT/view-classes" "@$OUT/view-sources.txt" > "$OUT/view-javac.log" 2>&1 || { cat "$OUT/view-javac.log"; exit 1; }
    # A jar, because Ludii cannot list the images of a plain directory on the class path
    "$JDK/bin/jar" --create --file "$OUT/view.tmp.jar" -C "$OUT/view-classes" . -C "$LUDII/Common/res/img" .
    mv "$OUT/view.tmp.jar" "$OUT/view.jar"
  fi
  mkdir -p "$OUT/view-tools"
  "$JDK/bin/javac" -nowarn -proc:none -cp "$OUT/tools:$OUT/view.jar:$OUT/ludii-ref.jar:$LIBS" -d "$OUT/view-tools" "$REPO/tools/oracle/images/Images.java"
fi
# Ludii takes piece images from the current folder before its own shapes, so it runs in an empty one
mkdir -p "$OUT/empty"
FROM=$PWD
cd "$OUT/empty"
exec "$JDK/bin/java" -Xmx"${HEAP:-4g}" -Xss512m -Djava.awt.headless=true -Dfrom="$FROM" \
  -cp "$OUT/view-tools:$OUT/tools:$OUT/view.jar:$OUT/ludii-ref.jar:$LIBS" Images "$@"
