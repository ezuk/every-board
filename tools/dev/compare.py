#!/usr/bin/env python3
"""Puts our pictures of games next to Java's: the opening, the middle and the end of the first
recording of each game, on one sheet for each game. Ours are above.

Usage: tools/dev/compare.py java <folder> <game>...   draws what is missing of Java's pictures
       tools/dev/compare.py ours <folder> <game>...   draws ours again, and the sheets
A game is a full name such as board/space/line/Tic-Tac-Toe, or - to read names from the input, one
at the start of each line. Sheets go to <folder>/sheets.
Build the runner first (cargo build --release), or name one in RUNNER. Java wants a turn:
tools/dev/heavy.sh tools/dev/compare.py java ...
"""

import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
RUNNER = os.environ.get("RUNNER", ROOT / "target/release/ludii")
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
MOMENTS = ["start", "middle", "end"]
FONT = "/System/Library/Fonts/Helvetica.ttc"


def main():
    if len(sys.argv) < 4 or sys.argv[1] not in ("java", "ours"):
        sys.exit(__doc__)
    folder, games = pathlib.Path(sys.argv[2]), sys.argv[3:]
    if games == ["-"]:
        games = [line.split("\t")[0].strip() for line in sys.stdin if line.strip()]
    for part in ("java", "ours", "sheets"):
        (folder / part).mkdir(parents=True, exist_ok=True)
    if sys.argv[1] == "java":
        draw_java(folder, games)
        return
    draw_ours(folder, games)
    for game in games:
        parts = ours(folder, game) + java(folder, game)
        shown = []
        for part in parts:
            there = part.exists()
            shown += ["-label", part.stem if there else "none", str(part) if there else "null:"]
        sheet = folder / "sheets" / f"{plain(game)}.png"
        size = ["-tile", "3x", "-geometry", "760x760>+6+6", "-background", "white"]
        subprocess.run(["magick", "montage", "-font", FONT, *shown, *size, sheet], check=True)
        print(sheet, flush=True)


def plain(game):
    return game.rsplit("/", 1)[-1]


def recording(game):
    """The first recording of a game and its options."""
    files = sorted((LUDII / "Player/res/random_trials" / game).glob("*.t[xr][tl]"))
    if not files:
        return None, []
    lines = files[0].read_text().splitlines()
    options = lines[lines.index("START GAME OPTIONS") + 1 : lines.index("END GAME OPTIONS")]
    return files[0], options


def java(folder, game):
    return [folder / "java" / f"{plain(game)}, {moment} in Java.png" for moment in MOMENTS]


def draw_java(folder, games):
    """Asks Java for all pictures at once, because it takes long to start."""
    jobs = []
    for game in games:
        file, options = recording(game)
        choice = f"option {options[0]}" if options else "default"
        for moment, image in zip(MOMENTS if file else MOMENTS[:1], java(folder, game)):
            if not image.exists():
                job = [LUDII / "Common/res/lud", game, choice, file or "-", moment, 900, image.resolve()]
                jobs.append("\t".join(map(str, job)) + "\n")
    if jobs:
        (folder / "jobs.tsv").write_text("".join(jobs))
        script = [ROOT / "tools/oracle/images.sh", "batch", (folder / "jobs.tsv").resolve(), "0", "1"]
        sys.exit(subprocess.run(script).returncode)


def draw_ours(folder, games):
    for old in (folder / "ours").iterdir():
        if old.stem.rsplit(", ", 1)[0] in map(plain, games):
            old.unlink()
    subprocess.run([RUNNER, "draw", "moments", (folder / "ours").resolve(), *games], cwd=ROOT)


def ours(folder, game):
    images = [folder / "ours" / f"{plain(game)}, {moment}.png" for moment in MOMENTS]
    for image in images:
        svg = image.with_suffix(".svg")
        if svg.exists():
            subprocess.run(["rsvg-convert", "-z", "1.5", svg, "-o", image], check=True)
    return images


main()
