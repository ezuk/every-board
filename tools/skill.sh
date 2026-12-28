#!/bin/bash
# Puts the skill for authors of games together, as a folder and as one zip that work anywhere with Node.
# Usage: tools/skill.sh          into target/skill, with the checker that was built last
#        tools/skill.sh --build  builds the checker first
#        tools/skill.sh --check  says whether target/skill has the state of the sources
set -euo pipefail
cd "$(dirname "$0")/.."
NAME=ludii-game-author
OUT=target/skill
ENGINE=packages/author/engine

# What the checker is built from.
CHECKER=(Cargo.lock 'crates/*/src/*' 'crates/*/Cargo.toml' games/def tools/build.sh)

# A digest of the content of files. Links to folders have no content.
digest() {
  git ls-files -z -co --exclude-standard -- "$@" | sort -zu |
    { xargs -0 shasum -a 256 2>/dev/null || true; } | shasum -a 256 | cut -c1-64
}

# A digest of everything that the skill is made of.
state() {
  digest "${CHECKER[@]}" games/lud packages/author docs/language docs/AUTHOR-TOOL.md \
    "skills/$NAME" tools/skill.sh
}

if [ "${1:-}" = --check ]; then
  if [ "$(cat "$OUT/state" 2>/dev/null)" = "$(state)" ] && [ -f "$OUT/$NAME.zip" ]; then
    echo "$OUT/$NAME.zip is up to date"
    exit
  fi
  echo "$OUT/$NAME.zip is missing or older than its sources. Run tools/skill.sh --build" >&2
  exit 1
fi
if [ "${1:-}" = --build ]; then
  sources=$(digest "${CHECKER[@]}")
  tools/build.sh author
  echo "$sources" >"$ENGINE/sources"
fi
if [ "$(cat "$ENGINE/sources" 2>/dev/null)" != "$(digest "${CHECKER[@]}")" ]; then
  echo "The checker is not built from these sources. Run tools/skill.sh --build" >&2
  exit 1
fi

rm -rf "$OUT"
mkdir -p "$OUT"
# The links of the repository become files of their own. Tests stay behind.
cp -RL "skills/$NAME" "$OUT/"
find "$OUT/$NAME" -type f \( -name '*.test.mjs' -o -name README.md -o -name llms.txt -o -name .DS_Store \
  -o -name sources \) -exec rm {} +
node - "$OUT/$NAME/scripts/games.json.br" <<'JS'
const { readdirSync, readFileSync, writeFileSync } = require('node:fs');
const { brotliCompressSync, constants } = require('node:zlib');
const names = readdirSync('games/lud', { recursive: true }).filter((name) => name.endsWith('.lud'));
const games = names.sort().map((name) => [name.slice(0, -4), readFileSync(`games/lud/${name}`, 'utf8')]);
const text = Buffer.from(JSON.stringify(Object.fromEntries(games)));
const params = { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_LGWIN]: 24 };
writeFileSync(process.argv[2], brotliCompressSync(text, { params }));
JS
(cd "$OUT" && zip -qr -X -9 "$NAME.zip" "$NAME")
state >"$OUT/state"
printf '%s\n' "$OUT/$NAME.zip: $(($(wc -c <"$OUT/$NAME.zip") / 1024)) kB"
