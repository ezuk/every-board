#!/usr/bin/env python3
"""Draws how every game starts, for a wall of boards.

Writes into target/showcase/openings: one 240 pixel WebP for each game, list.json that names each,
and contact sheets (sheets/) to look them over. The SVG files of `ludii draw openings` are kept in
svg/. The pictures show the board only: what is below it (hands, dice) is cut off.

list.json marks a game `poor` (from poor-openings.json) or `plain` (nothing on the board yet).
`--keep-svg` remakes the pictures without drawing the games again.
Needs rsvg-convert and ImageMagick.
"""

import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/showcase/openings"
LUDII = os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii")
# Games found by eye on the contact sheets to look poor, with the reason.
POOR = Path(__file__).with_name("poor-openings.json")
SIZE = 240
PAPER = "#f4f4f1"
GAP = 12


def picture(svg):
    text = svg.read_text()
    height = float(re.search(r'height="([\d.]+)"', text)[1])
    panels = [float(y) for y in re.findall(r'<g transform="translate\(12 ([\d.]+)\) scale\(', text)]
    # Half the gap above the next panel, so that none of it shows.
    board = panels[1] - GAP / 2 if len(panels) > 1 else height
    drawn = subprocess.run(["rsvg-convert", svg], capture_output=True, check=True).stdout
    name = svg.stem
    file = OUT / f"{name}.webp"
    inner = SIZE - 8
    subprocess.run(
        ["magick", "png:-", "-crop", f"x{int(board)}+0+0", "+repage",
         "-bordercolor", PAPER, "-border", "1", "-trim", "+repage",
         "-resize", f"{inner}x{inner}", "-background", PAPER, "-gravity", "center",
         "-extent", f"{SIZE}x{SIZE}", "-quality", "82", file],
        input=drawn,
        check=True,
    )
    return name, file


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if "--keep-svg" not in sys.argv:
        subprocess.run(
            [ROOT / "target/release/ludii", "draw", "openings", OUT / "svg"],
            env={**os.environ, "LUDII": LUDII},
            cwd=ROOT,
            check=True,
        )
    with ThreadPoolExecutor(4) as pool:
        drawn = list(pool.map(picture, sorted((OUT / "svg").glob("*.svg"))))

    poor = json.loads(POOR.read_text()) if POOR.exists() else {}
    listed = []
    for stem, file in drawn:
        parts = stem.split(".")
        # A dot can also belong to a name, so the folders are found in the reference.
        folder = LUDII + "/Player/res/random_trials"
        game, rest = [], stem
        while rest:
            names = [n for n in os.listdir(folder) if rest == n or rest.startswith(n + ".")]
            name = max(names, key=len, default=rest)
            game.append(name)
            folder += "/" + name
            rest = rest[len(name) + 1 :]
        entry = {"file": file.name, "name": game[-1], "game": "/".join(game), "kind": parts[0]}
        text = (OUT / "svg" / f"{stem}.svg").read_text()
        # The board is the first group; pieces are groups with a rotation, writing is text.
        board = text.split("</g>\n", 1)[0]
        if "rotate(" not in board and "<text" not in board:
            entry["plain"] = True
        if entry["game"] in poor:
            entry["poor"] = poor[entry["game"]]
        listed.append(entry)
    (OUT / "list.json").write_text(json.dumps(listed, indent=1, ensure_ascii=False))

    sheets = OUT / "sheets"
    sheets.mkdir(exist_ok=True)
    for at in range(0, len(drawn), 80):
        labelled = []
        for number, (_, file) in enumerate(drawn[at : at + 80], at):
            labelled += ["-label", f"{number} {listed[number]['name'][:22]}", file]
        subprocess.run(
            ["montage", "-font", "/System/Library/Fonts/Helvetica.ttc", "-pointsize", "17",
             *labelled, "-tile", "8x", "-geometry", "200x200+3+3", sheets / f"{at // 80:02}.jpg"],
            check=True,
        )
    size = sum(file.stat().st_size for _, file in drawn)
    print(f"{len(drawn)} pictures, {size / 1e6:.1f} MB, {len(poor)} marked poor")


if __name__ == "__main__":
    main()
