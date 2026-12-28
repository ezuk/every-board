#!/bin/bash
# Checks a change. Every job can run alone, and jobs do not need each other.
# Usage: tools/ci.sh                  every job, one after the other
#        tools/ci.sh JOB...           only these
#        tools/ci.sh --together JOB...  these side by side, each with its log in target/ci
#        tools/ci.sh linux            the jobs that need no Mac, in a clean Linux container, from
#                                     the last commit
# Jobs:  format      layout and lint of Rust, Python and shell scripts
#        rust        lint, tests and documentation of the workspace
#        release     the same tests in a release build
#        fixtures    the game pack, and what is kept from Java: boards, records, lists
#        recordings  every recording of every game (needs the Ludii checkout)
#        java        live Java against the kept records (needs the checkout and its JDK)
#        web         the website: its engine against Java's records, its tests, that building it
#                    twice gives the same files, and the package and example for browsers
#        skill       the language reference, and the checker and skill for authors of games
#        ios         the engine for the iPhone against Java's records, in the simulator, the tests
#                    of the app, and the package and example for Swift (needs a Mac)
# What a machine cannot do is named at the end as not run. LUDII is the checkout of the Java version.
# Steps that need much memory wait their turn (tools/dev/heavy.sh), unless IN_TURN=1 says that the
# whole script already has one.
set -euo pipefail
cd "$(dirname "$0")/.."
SELF=$PWD/tools/ci.sh
ALL=(format rust release fixtures recordings java web skill ios)
LUDII=${LUDII:-/Users/ezuk/Documents/GitHub/Ludii}
JDK=${JDK:-/opt/homebrew/opt/openjdk@25}
WASM=wasm32-unknown-unknown
export LUDII JDK PROFILE=${PROFILE:-release} IN_TURN=${IN_TURN:-}
ludii=(cargo run --release --locked --quiet -p ludii-runner --)
left_out=()

heavy() {
  if [ -n "$IN_TURN" ]; then "$@"; else tools/dev/heavy.sh "$@"; fi
}
step() {
  printf '\n== %s\n' "$1"
  shift
  "$@"
}
# Notes something that this machine cannot do.
leave_out() {
  printf '\n== %s\nNot run: %s\n' "$1" "$2"
  left_out+=("$1")
}
has() { command -v "$1" >/dev/null; }
on_mac() { [ "$(uname)" = Darwin ]; }

# Reads every script. The Bash of a Mac reads only the first that it is given, and does not always
# fail when it finds an error.
shell_scripts() {
  local script problems
  problems=$(find tools -name '*.sh' | while read -r script; do bash -n "$script" 2>&1 || true; done)
  [ -z "$problems" ] || { echo "$problems"; return 1; }
}

format() {
  step "Layout of Rust" cargo fmt --all --check
  step "Shell scripts" shell_scripts
  if has ruff; then
    step "Python" ruff check tools
  else
    leave_out "Python" "ruff is not installed"
  fi
}

rust() {
  step "Lint" heavy cargo clippy --workspace --all-targets --locked -- -D warnings
  step "Tests" heavy cargo test --workspace --locked --quiet
  # The tests of the whole workspace build the engine with what the all-games test needs.
  step "Tests of the engine as players get it" heavy cargo test -p ludii-app --locked --quiet
  step "Documentation" heavy env RUSTDOCFLAGS="-D warnings" \
    cargo doc --workspace --no-deps --locked --quiet
}

release() {
  step "Tests in a release build" heavy cargo test --workspace --release --locked --quiet
}

fixtures() {
  step "Game pack" python3 tools/pack.py --check
  step "Fixtures" python3 tools/fixtures.py --check
  step "The program" heavy cargo build --release --locked --quiet -p ludii-runner
  step "Inventory" "${ludii[@]}" inventory
  step "Checklist" "${ludii[@]}" checklist
  step "Boards" heavy "${ludii[@]}" check boards quick
  step "Java's records" heavy "${ludii[@]}" check traces fixtures/traces
  step "What holds in every game" heavy "${ludii[@]}" check properties
  step "Games without the computer" "${ludii[@]}" opponents
}

recordings() {
  if [ -d "$LUDII" ]; then
    step "Scoreboard" heavy "${ludii[@]}" score
  else
    leave_out "Scoreboard" "it needs the recordings of the Ludii checkout"
  fi
}

java() {
  if [ -d "$LUDII" ] && [ -x "$JDK/bin/java" ]; then
    step "Live Java" heavy tools/oracle/golden.sh
  else
    leave_out "Live Java" "it needs the Ludii checkout and the JDK in $JDK"
  fi
}

# Writes the small test pack, from the records and recordings that are kept in this repository, and
# plays it on this machine. Other builds have to show the same.
records() {
  heavy cargo build --release --locked --quiet -p ludii-runner
  target/release/ludii tests records "$1"
  rm -f "$1"/report*.jsonl
  heavy target/release/ludii tests check "$1" "$1/report.jsonl"
}

# What the website's engine is built from.
wasm_crates() {
  cargo tree -p ludii-wasm --target $WASM --edges normal --locked --prefix none --format '{p}' |
    sed 's/ (.*//' | sort -u | diff crates/ludii-wasm/crates.txt - ||
    { echo "Put the new list into crates/ludii-wasm/crates.txt if this is meant to be."; return 1; }
}

wasm_records() {
  local records=target/ci/web-records
  records $records
  heavy env TESTING=1 tools/build.sh web
  heavy node tools/dev/wasm-tests.mjs web/engine $records/pack.json $records $records/report-wasm.jsonl
  target/release/ludii tests same $records/report.jsonl $records/report-wasm.jsonl
  heavy node tools/dev/wasm-checks.mjs web/engine $records/pack.json
}

website_packages() {
  # Unchanged packages are kept.
  if [ web/node_modules/.package-lock.json -ot web/package-lock.json ]; then
    npm --prefix web ci --no-audit --no-fund
  fi
}

# Builds the website from its sources, engine and games included, and prints a digest of every file.
website_digests() {
  cargo clean --quiet --profile "$PROFILE" --target $WASM \
    -p ludii-core -p ludii-ai -p ludii-app -p ludii-wasm
  tools/build.sh web >/dev/null
  tools/build.sh pack >/dev/null
  npm --prefix web run --silent build >/dev/null
  (cd web/dist && find . -type f -print0 | sort -z | xargs -0 shasum -a 256)
}

website_twice() {
  mkdir -p target/ci
  heavy "$SELF" website-digests >target/ci/website-1.txt
  heavy "$SELF" website-digests >target/ci/website-2.txt
  diff target/ci/website-1.txt target/ci/website-2.txt
  echo "$(wc -l <target/ci/website-1.txt | tr -d ' ') files, twice the same"
}

web() {
  step "Crates of the engine" wasm_crates
  step "Browser build" heavy cargo build --release --locked --quiet -p ludii-wasm --target $WASM
  if ! has node || ! has wasm-bindgen; then
    leave_out "Website" "it needs node and wasm-bindgen"
    return
  fi
  step "Java's records, boards and what is shown in WASM" wasm_records
  step "Packages of the website" website_packages
  step "List of libraries" python3 tools/notices.py --check
  step "Two builds of the website" website_twice
  step "Every game in WASM" heavy node web/tools/sweep.ts
  step "Types, lint and layout of the website" npm --prefix web run --silent check
  step "Unit tests of the website" npm --prefix web test --silent
  if [ -n "${CHROME:-}" ]; then
    step "Browser tests in Chrome" heavy npm --prefix web run --silent e2e -- --project chromium --trace off
    leave_out "Browser tests in Firefox and WebKit" "CHROME names the only browser to use"
  else
    step "Browser tests" heavy npm --prefix web run --silent e2e
  fi
  step "Package and example for browsers" tools/examples.sh web
}

skill() {
  step "Reference of the language" python3 tools/language/build.py --check
  step "Lists of recipes and pitfalls" python3 tools/language/lists.py --check
  step "Examples of the reference" heavy "${ludii[@]}" check examples
  step "What this version leaves out" python3 tools/language/probe.py --check
  if ! has node || ! has wasm-bindgen; then
    leave_out "Checker and skill for authors" "it needs node and wasm-bindgen"
    return
  fi
  step "Search in the reference" node --test docs/language/find.test.mjs
  step "Checker and skill for authors" heavy tools/skill.sh --build
  step "Its tests in Node" npm --prefix packages/author test --silent
  step "The skill in a folder of its own" node --test tools/skill.test.mjs
}

# Runs what was built for the simulator there.
simulated_records() {
  local records=target/ci/ios-records target=aarch64-apple-ios-sim program
  program=target/$target/release/ludii
  records $records
  heavy cargo build --release --locked --quiet -p ludii-runner --target $target
  heavy tools/dev/simulate.sh "$PWD/$program" tests check "$PWD/$records" "$PWD/$records/report-simulator.jsonl"
  target/release/ludii tests same $records/report.jsonl $records/report-simulator.jsonl
  heavy tools/dev/simulate.sh "$PWD/$program" check boards quick
  heavy tools/dev/simulate.sh "$PWD/$program" check traces "$PWD/fixtures/traces"
}

ios() {
  if ! on_mac; then
    leave_out "iPhone" "it needs a Mac"
    return
  fi
  step "iPhone build" heavy cargo build --release --locked --quiet -p ludii-swift --target aarch64-apple-ios
  step "iPhone simulator build" heavy cargo build --release --locked --quiet -p ludii-swift \
    --target aarch64-apple-ios-sim
  step "Java's records, boards and what is shown in the simulator" simulated_records
  step "Tests of the engine's Swift interface in the simulator" \
    heavy env CARGO_TARGET_AARCH64_APPLE_IOS_SIM_RUNNER="$PWD/tools/dev/simulate.sh" \
    cargo test --release --locked --quiet -p ludii-swift --target aarch64-apple-ios-sim
  step "Tests of the app" tools/ios.sh test
  if [ -d "$LUDII" ]; then
    step "Tests of the build that plays every game" tools/ios.sh test-games
  else
    leave_out "Tests of the build that plays every game" "it needs the recordings of the Ludii checkout"
  fi
  step "Package and example for Swift" tools/examples.sh swift
}

# Runs jobs side by side and says how each went.
together() {
  local names=("$@") running=() failed=0 at log
  mkdir -p target/ci
  for at in "${!names[@]}"; do
    "$SELF" "${names[$at]}" >"target/ci/${names[$at]}.log" 2>&1 &
    running+=($!)
  done
  for at in "${!names[@]}"; do
    log=target/ci/${names[$at]}.log
    if wait "${running[$at]}"; then
      echo "${names[$at]}: $(tail -1 "$log")"
    else
      failed=1
      echo "${names[$at]}: FAILED, see $log"
    fi
  done
  return $failed
}

# Runs the jobs that need no Mac in a container. Only committed files go in, so nothing local can
# hide a missing one.
linux() {
  local version
  version=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
  git archive HEAD | docker run --rm -i -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" -e IN_TURN=1 "rust:$version" \
    bash -c 'mkdir /work && tar -x -C /work && if command -v java; then exit 1; fi &&
      exec /work/tools/ci.sh format rust release fixtures recordings java web skill'
}

case "${1:-}" in
  linux) linux; exit ;;
  website-digests) website_digests; exit ;;
  --together) shift; together "$@"; exit ;;
esac
jobs=("$@")
[ $# -gt 0 ] || jobs=("${ALL[@]}")
for job in "${jobs[@]}"; do
  [[ " ${ALL[*]} " == *" $job "* ]] || { sed -n '2,/^[^#]/s/^#//p' "$SELF" >&2; exit 2; }
done
for job in "${jobs[@]}"; do "$job"; done
if [ ${#left_out[@]} -gt 0 ]; then
  printf '\nEverything that was run passed. Not run: %s.\n' "$(printf '%s, ' "${left_out[@]}" | sed 's/, $//')"
else
  printf '\nAll checks passed.\n'
fi
