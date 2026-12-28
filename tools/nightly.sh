#!/bin/bash
# Runs the long checks, groups what fails and compares it with the run before.
# Usage: tools/nightly.sh [--small] [PART...]
# Parts: score       every recording of every game
#        records     Java's random plays of every game, option and ruleset (target/oracle/traces)
#        choices     every option and ruleset starts
#        boards      the board of every game, option and ruleset
#        properties  undo, saves and refused moves in random plays of every game
#        computer    the computer opponent in every game
#        duels       the computer against random play in the six core games
#        random      small random games about each family of rules against Java, new ones every day
#        plays       one more play of up to 300 turns of every game against Java, until there are 20
#        report      docs/COMPATIBILITY.md from all results
# --small tries every part on a few games, to see that this script works.
# The summary and the logs go to target/nightly/<date and time>. It needs the Ludii checkout and the
# reference (tools/oracle/survey.sh). Every part waits for its turn (tools/dev/heavy.sh), unless
# IN_TURN=1 says that the whole script already has one.
set -uo pipefail
cd "$(dirname "$0")/.."
ALL=(score records choices boards properties computer duels random plays report)
checks=target/checks
ludii=target/release/ludii
small=
[ "${1:-}" != --small ] || { small=1; shift; }
parts=("$@")
[ $# -gt 0 ] || parts=("${ALL[@]}")
for part in "${parts[@]}"; do
  [[ " ${ALL[*]} " == *" $part "* ]] || { sed -n '2,/^[^#]/s/^#//p' "$0" >&2; exit 2; }
done

nights=target/nightly${small:+-small}
# What failed in the last run that came to its end.
before=$(find "$nights" -name failing.txt 2>/dev/null | sort | tail -1)
night=$nights/$(date +%Y-%m-%d-%H%M%S)
mkdir -p "$night"
: >"$night/failures.tsv"
few=()
random_games=40
[ -z "$small" ] || { few=(line/Tic-Tac-Toe two_rows/Oware) random_games=2; }

heavy() {
  if [ -n "${IN_TURN:-}" ]; then "$@"; else tools/dev/heavy.sh "$@"; fi
}

# Adds what the part that runs now has found: lines with a game and a problem.
note() { sed "s/^/$part	/" >>"$night/failures.tsv"; }

# Runs a check of every game, which writes its failures to a file of its own name. A check of a few
# games may write none.
check() {
  heavy $ludii check "$@"
  local status=$? found=$checks/$1.tsv
  [ -n "$small" ] || note <"$found"
  return $status
}

score() {
  [ -z "$small" ] || { heavy $ludii score games "${few[@]}"; return; }
  heavy $ludii score
  local status=$?
  # The first step that a game does not pass.
  awk -F'\t' '!/^#/ {for (i = 2; i <= NF; i++) if ($i != "yes") {print $1 "\t" $i; break}}' \
    $checks/score.tsv | note
  return $status
}

records() { check traces ${small:+fixtures/traces}; }
choices() { check choices ${few[@]+"${few[@]}"}; }
boards() { check boards ${small:+quick}; }
properties() { check properties ${few[@]+"${few[@]}"}; }

computer() {
  heavy $ludii check computer ${few[@]+"${few[@]}"}
  local status=$?
  [ -n "$small" ] || awk -F'\t' '!/^#/ && $2 != "passes" && $2 !~ /^people only/ {print $1 "\t" $2}' \
    $checks/computer.tsv | note
  return $status
}

duels() {
  if [ -n "$small" ]; then heavy $ludii duel Tic-Tac-Toe 20; else heavy $ludii duel core; fi
}

# Every kind of random game: its family and its style. A small run takes one style of each family.
kinds() {
  python3 - <<'PYTHON' | awk -v small="$small" '!small || !seen[$1]++'
import importlib, pathlib, sys
sys.path.insert(0, "tools/oracle/random_games")
names = {file.stem for file in pathlib.Path(sys.path[0]).glob("*.py")}
for name in sorted(names - {"__main__", "words"}):
    for style in getattr(importlib.import_module(name), "STYLES", ()):
        print(name, style)
PYTHON
}

random() {
  local family style status=0
  while read -r family style; do
    # The date is the seed, so that another day brings other games and a day can be repeated.
    heavy python3 tools/oracle/random_games --games $random_games --style "$style" \
      --seed "$(date +%Y%m%d)" "$family" </dev/null ||
      { status=1; printf '%s %s\tdiffers from Java\n' "$family" "$style" | note; }
  done < <(kinds)
  return $status
}

plays() {
  local plays=$checks/plays.tsv seeds=1 status
  if [ -z "$small" ] && [ -f $plays ]; then
    seeds=$(awk -F'\t' '!/^#/ && $3 > last {last = $3} END {print (last < 20 ? last + 1 : 20)}' $plays)
  fi
  heavy python3 tools/oracle/traces.py check --seeds "1-$seeds" --game-turns 300 ${small:+--only "${few[@]}"}
  status=$?
  awk -F'\t' '!/^#/ && $7 != "agrees" {print $1 "\t" $7}' $plays | note
  return $status
}

report() { $ludii report; }

# The failures that come up most, without the numbers that differ from game to game.
groups() {
  cut -f1,3- "$night/failures.tsv" | sed -E 's/-?[0-9]+(\.[0-9]+)?/N/g' | cut -c1-160 |
    sort | uniq -c | sort -rn | head -40
}

# The games that fail now and did not in the run before, and the other way round, in the parts of
# this run.
changes() {
  [ -n "$before" ] || { echo "There is no run before this one."; return; }
  local now=$night/failing.txt last ran
  last=$(basename "$(dirname "$before")")
  ran=$(IFS='|'; echo "${parts[*]}")
  printf 'New since %s:\n' "$last"
  comm -13 "$before" "$now" | sed 's/^/  /'
  printf 'Gone since %s:\n' "$last"
  comm -23 "$before" "$now" | awk -F'\t' -v ran="^($ran)$" '$1 ~ ran {print "  " $0}'
}

heavy cargo build --release --locked --quiet -p ludii-runner || exit 1
# The tools that ask Java, as they are now.
export ORACLE=${ORACLE:-$PWD/target/oracle}
OUT=$ORACLE heavy tools/oracle/survey.sh build || exit 1
summary=$night/summary.txt failed=0
echo "Engine $(git describe --always --dirty), $(date '+%d %B %Y, %H:%M')${small:+, a few games only}" |
  tee "$summary"
for part in "${parts[@]}"; do
  start=$SECONDS
  if "$part" >"$night/$part.log" 2>&1; then result=passed; else result=FAILED failed=1; fi
  printf '%-11s%s after %d s: %s\n' "$part" "$result" $((SECONDS - start)) "$(tail -1 "$night/$part.log")" |
    tee -a "$summary"
done
cut -f1,2 "$night/failures.tsv" | sort -u >"$night/failing.txt"
{
  printf '\nFailures by kind:\n'
  groups
  changes
} | tee -a "$summary"
echo "Everything is in $night"
exit $failed
