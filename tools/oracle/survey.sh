#!/bin/bash
# Builds the Java reference and surveys all finished games. Output goes to target/oracle.
# Usage: [TRIAL=0|1] tools/oracle/survey.sh [build|fast|all|options]   (default: first recording, all)
# "options" compiles every option choice and ruleset, then marks which language rules the games use. Run it after "all".
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
JDK=${JDK:-/opt/homebrew/opt/openjdk@25}
OUT=${OUT:-$REPO/target/oracle}
PIN=8ba67089dd65129c9256031f00c5a32b4618da76
MODE=${1:-all}
TRIAL=${TRIAL:-0}
GAMES=$OUT/games.tsv
[ "$TRIAL" = 0 ] || GAMES=$OUT/games-$TRIAL.tsv

[ -d "$LUDII" ] || { echo "No Ludii checkout at $LUDII. Set LUDII."; exit 1; }
[ "$(git -C "$LUDII" rev-parse HEAD)" = "$PIN" ] || { echo "Ludii checkout is not at $PIN"; exit 1; }
(cd "$LUDII" && shasum -a 256 --check --quiet "$REPO/tools/oracle/libraries.sha256") || { echo "Ludii's libraries are not the expected ones"; exit 1; }
mkdir -p "$OUT/classes" "$OUT/tools"
LIBS=$(ls "$LUDII"/Common/lib/*.jar "$LUDII"/Player/lib/*.jar | tr '\n' ':')

if [ ! -f "$OUT/ludii-ref.jar" ]; then
  for m in Common Language Core Features AI Manager; do find "$LUDII/$m/src" -name '*.java'; done | sed 's/.*/"&"/' > "$OUT/sources.txt"
  "$JDK/bin/javac" -parameters -nowarn -proc:none -encoding UTF-8 -cp "$LIBS" -d "$OUT/classes" "@$OUT/sources.txt" 2>&1 | grep -v '^Note:' || true
  "$JDK/bin/jar" --create --file "$OUT/ludii-ref.jar" -C "$OUT/classes" . -C "$LUDII/Common/res" def -C "$LUDII/Common/res" def_ai -C "$LUDII/Common/res" lud
fi
CP="$OUT/tools:$OUT/ludii-ref.jar:$LIBS"
"$JDK/bin/javac" -nowarn -proc:none -cp "$CP" -d "$OUT/tools" "$REPO"/tools/oracle/*.java
printf 'Premain-Class: Recorder\nCan-Retransform-Classes: true\n' > "$OUT/agent.mf"
"$JDK/bin/jar" --create --file "$OUT/recorder.jar" --manifest "$OUT/agent.mf" -C "$OUT/tools" Recorder.class
AGENT=-javaagent:$OUT/recorder.jar=$OUT/ludii-ref.jar
[ "$MODE" = build ] && exit 0

"$JDK/bin/java" -cp "$CP" LanguageList "$OUT/classes" > "$OUT/language.tsv" 2> "$OUT/language.err" &
run() { # name shard shards heap cap_ms deadline_s [only-file]
  "$JDK/bin/java" "$AGENT" -Xmx"$4" -Dcap="$5" -Dtrial="$TRIAL" ${7:+-Donly="$7"} -Djava.awt.headless=true -cp "$CP" Survey \
    "$LUDII/Common/res/lud" "$LUDII/Player/res/random_trials" "$2" "$3" "$6" "$OUT/$1$2.tsv" 2> "$OUT/$1$2.err"
}
if [ "$MODE" = options ]; then
  rm -f "$OUT"/opt?.tsv
  for i in 0 1 2 3 4 5 6 7; do
    "$JDK/bin/java" "$AGENT" -Xmx2g -Djava.awt.headless=true -cp "$CP" OptionRules "$LUDII/Common/res/lud" $i 8 900 "$OUT/opt$i.tsv" 2> "$OUT/opt$i.err" &
  done
  wait
  cat "$OUT"/opt?.tsv > "$OUT/options.tsv"
  python3 -I "$REPO/tools/oracle/scope.py"
  exit 0
fi
rm -f "$OUT"/fast?.tsv "$OUT"/slow?.tsv
for i in 0 1 2 3 4 5 6 7; do run fast $i 8 2g 3000 170 & done
wait
cat "$OUT"/fast?.tsv > "$GAMES"

if [ "$MODE" = all ]; then
  # Heavy games get a second pass with more time and memory.
  awk -F'\t' '$2 != "OK" || $7 ~ /^(CAPPED|ERROR)/ {print $1}' "$GAMES" > "$OUT/heavy.txt"
  if [ -s "$OUT/heavy.txt" ]; then
    for i in 0 1 2 3; do run slow $i 4 5g 600000 1500 "$OUT/heavy.txt" & done
    wait
    awk -F'\t' 'NR==FNR {h[$1]; next} !($1 in h)' "$OUT/heavy.txt" "$GAMES" | cat - "$OUT"/slow?.tsv > "$OUT/games.new"
    mv "$OUT/games.new" "$GAMES"
  fi
fi
echo "games: $(wc -l < "$GAMES")"
cut -f2 "$GAMES" | cut -d' ' -f1 | sort | uniq -c
awk -F'\t' '$2 == "OK" {split($7, r, /[:@]/); print "replay " r[1]}' "$GAMES" | sort | uniq -c
