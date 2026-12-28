#!/bin/bash
# Publishes the last commit: the source on the branch main of the public repository, and the built
# website on its branch gh-pages, which GitHub serves.
# Usage: tools/publish.sh          builds and publishes
#        tools/publish.sh --dry    stops before anything is pushed
set -euo pipefail
cd "$(dirname "$0")/.."
REPOSITORY=${REPOSITORY:-https://github.com/ezuk/every-board.git}
OUT=$PWD/target/publish
# Notes about the work itself, which stay private.
PRIVATE=(STATUS.md CLAUDE.md docs/CONTINUATION-PROMPT.md docs/MAC-PROMPT.md docs/OPEN-WORK.md
  docs/Ludii-WASM-Plan.md docs/Ludii-WASM-Agent-Prompt.md)

[ -z "$(git status --porcelain)" ] || { echo "Commit or put away your changes first." >&2; exit 1; }
version=$(git rev-parse --short HEAD)

PROFILE=release tools/build.sh pack
tools/build.sh web
npm --prefix web run build

# Makes the checkout of a branch hold nothing but its own history.
checkout() {
  local folder=$OUT/$1 branch=$2
  [ -d "$folder/.git" ] || git clone --quiet --no-checkout "$REPOSITORY" "$folder"
  git -C "$folder" fetch --quiet origin
  if git -C "$folder" rev-parse --verify --quiet "origin/$branch" >/dev/null; then
    git -C "$folder" checkout --quiet --force -B "$branch" "origin/$branch"
  else
    git -C "$folder" symbolic-ref HEAD "refs/heads/$branch"
  fi
  find "$folder" -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} +
}
commit() {
  git -C "$OUT/$1" add -A
  git -C "$OUT/$1" diff --cached --quiet 2>/dev/null || git -C "$OUT/$1" commit --quiet -m "$2"
}

mkdir -p "$OUT"
checkout source main
git archive HEAD -- . "${PRIVATE[@]/#/:(exclude)}" | tar -x -C "$OUT/source"
commit source "feat: Every Board, as of $version"
checkout site gh-pages
cp -R web/dist/. "$OUT/site/"
# Without this file GitHub would run the site through Jekyll.
touch "$OUT/site/.nojekyll"
commit site "build: the website of $version"

[ "${1:-}" != --dry ] || { echo "Ready in $OUT. Nothing was pushed."; exit; }
git -C "$OUT/source" push origin main
git -C "$OUT/site" push origin gh-pages
