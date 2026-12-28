#!/usr/bin/env python3
"""Draws turns of recorded games with `ludii draw` and packs each game into one JSON file.

Writes target/showcase/replays/<name>.json and example.html, and the drawn SVG files into
target/showcase/replays/svg/<name>/ for compare.mjs.

A packed game:
  {game, title, recording, parts, start, end, frames: [[width, height, status, ids]]}
  `parts` holds every piece of SVG text once. The picture of turn t is
  `<svg xmlns="http://www.w3.org/2000/svg" width="W" height="H">`
  + parts[i] for i in start + ids + end, joined, + `</svg>`.
"""

import json
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/showcase/replays"
LUDII = Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
MOST = 400

# name, title, game, number of the recording
GAMES = [
    ("gyan-chaupar", "Gyan Chaupar", "board/race/reach/Gyan Chaupar", 1),
    ("reversi", "Reversi", "board/space/territory/Reversi", 1),
    ("trax", "Trax", "board/space/connection/Trax", 2),
    ("oware", "Oware", "board/sow/two_rows/Oware", 2),
    ("bashni", "Bashni", "board/war/leaping/diagonal/Bashni", 1),
    ("hex", "Hex", "board/space/connection/Hex", 2),
    ("baghchal", "Baghchal", "board/hunt/Baghchal", 1),
    ("plakoto", "Plakoto", "board/race/escape/Plakoto", 1),
]

SVG = re.compile(r'<svg xmlns="http://www.w3.org/2000/svg" width="([\d.]+)" height="([\d.]+)">(.*)</svg>', re.S)
# A piece is its opening tag, its drawing as one part, and the closing tag.
TOKEN = re.compile(
    r'(?P<piece><g transform="translate\([^)]*\) rotate\([^)]*\) scale\([^)]*\)">)(?P<drawing>.*?)</g>'
    r"|<text\b.*?</text>|<[^>]*>|[^<]+",
    re.S,
)


def turns_recorded(game, number):
    """The number of moves after the setup."""
    text = sorted((LUDII / "Player/res/random_trials" / game).glob("*.txt"))[number - 1].read_text()
    moves = len(re.findall(r"^Move=", text, re.M))
    setup = re.search(r"^numInitialPlacementMoves=(\d+)", text, re.M)
    return moves - (int(setup[1]) if setup else 0)


def draw(game, number, turn, file):
    done = subprocess.run(
        [ROOT / "target/release/ludii", "draw", game, str(number), str(turn), file],
        env={**os.environ, "LUDII": str(LUDII)},
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    return done.stdout.splitlines()[0]


def tokens(body):
    for found in TOKEN.finditer(body):
        if found["piece"]:
            yield from (found["piece"], found["drawing"], "</g>")
        else:
            yield found[0]


def shared(lists):
    count = 0
    for items in zip(*lists):
        if len(set(items)) != 1:
            break
        count += 1
    return count


def pack(name, title, game, number, pool):
    folder = OUT / "svg" / name
    folder.mkdir(parents=True, exist_ok=True)
    turns = range(min(MOST, turns_recorded(game, number)) + 1)
    files = [folder / f"{turn:03}.svg" for turn in turns]
    statuses = list(pool.map(lambda turn: draw(game, number, turn, files[turn]), turns))

    parts, ids, frames = [], {}, []
    for file, status in zip(files, statuses):
        text = file.read_text()
        width, height, body = SVG.fullmatch(text).groups()
        found = []
        for token in tokens(body):
            if token not in ids:
                ids[token] = len(parts)
                parts.append(token)
            found.append(ids[token])
        assert "".join(parts[i] for i in found) == body, f"{file} does not pack"
        frames.append([width, height, status, found])

    start = shared([frame[3] for frame in frames])
    end = shared([frame[3][start:][::-1] for frame in frames])
    first = frames[0][3]
    packed = {
        "game": game,
        "title": title,
        "recording": number,
        "parts": parts,
        "start": first[:start],
        "end": first[len(first) - end :],
        "frames": [[w, h, s, found[start : len(found) - end]] for w, h, s, found in frames],
    }
    data = json.dumps(packed, separators=(",", ":"), ensure_ascii=False)
    (OUT / f"{name}.json").write_text(data)
    print(f"{name}: {len(frames) - 1} turns, {len(data.encode()) / 1000:.0f} KB")
    return data


def example(packed):
    player = (Path(__file__).with_name("player.js")).read_text()
    games = "\n".join(
        '<script type="application/json" class="replay">' + data.replace("</", "<\\/") + "</script>"
        for data in packed
    )
    page = f"""<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Replays</title>
<style>
  body {{ font: 15px/1.4 system-ui, sans-serif; margin: 24px; background: #fff; color: #222; }}
  main {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(320px, 1fr)); gap: 32px; }}
  .player h2 {{ font-size: 18px; margin: 0 0 8px; }}
  .player .board svg {{ display: block; width: 100%; height: auto; }}
  .player .bar {{ display: flex; gap: 8px; align-items: center; margin-top: 8px; }}
  .player input {{ flex: 1; }}
  .player button {{ width: 4.5em; }}
  .player output {{ display: block; color: #666; margin-top: 4px; }}
</style>
<h1>Whole games, turn by turn</h1>
<p>Press play or drag a slider. After clicking a game, the left and right arrows step through it.</p>
<main id="games"></main>
{games}
<script>
{player}
for (const script of document.querySelectorAll("script.replay")) {{
  const host = document.createElement("section");
  document.getElementById("games").append(host);
  replayPlayer(host, JSON.parse(script.textContent));
}}
</script>
</html>
"""
    (OUT / "example.html").write_text(page)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(3) as pool:
        example([pack(*game, pool) for game in GAMES])


if __name__ == "__main__":
    main()
