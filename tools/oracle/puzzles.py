#!/usr/bin/env python3
"""Writes the traces of the deduction puzzles in fixtures/traces/puzzles, played by live Java.

These puzzles have no recordings, so these traces are what "ludii score" matches them against. Each
puzzle is played five times by a player who moves at random, once to its solution with the values in
tools/oracle/puzzle-solutions.tsv, and once with each option that changes it. "ludii shorten" keeps a
digest of each large value, so that the files stay small.
Usage: tools/oracle/puzzles.py [part of a name ...]    after cargo build --release
"""

import os
import pathlib
import subprocess
import sys
import tempfile

REPO = pathlib.Path(__file__).resolve().parents[2]
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
RANDOM_PLAYS = 5
RANDOM_TURNS = 16
OPTION_TURNS = 4
# Java itself cannot play this one. It stores the values from 0 to 31 in the way that has room for 31,
# without any room, and stops with a NullPointerException.
JAVA_STOPS = [("puzzle/deduction/Latin Square", "option Board Size/31x31")]


def plays():
    """Every trace to write: the game, its choice, the file, the seed, the turns and the player."""
    solutions = {}
    for line in (REPO / "tools/oracle/puzzle-solutions.tsv").read_text().splitlines():
        if not line.startswith("#"):
            game, values = line.split("\t")
            solutions[game] = values
    number = 0
    for line in (REPO / "fixtures/inventory.tsv").read_text().splitlines():
        game, kind, label, *remark = line.split("\t") if "\t" in line else (line, "", "")
        if not game.startswith("puzzle/deduction/"):
            continue
        if kind == "game":
            number = 0
            for seed in range(1, RANDOM_PLAYS + 1):
                yield game, "default", f"random {seed}", seed, RANDOM_TURNS, "random"
            values = solutions[game]
            yield game, "default", "solved", 1, values.count("=") + 1, f"values:{values}"
        elif not any(remark):
            number += 1
            if (game, f"{kind} {label}") in JAVA_STOPS:
                continue
            yield game, f"{kind} {label}", f"option {number}", 1, OPTION_TURNS, "random"


def main(wanted):
    jobs = [play for play in plays() if not wanted or any(text in play[0] for text in wanted)]
    with tempfile.TemporaryDirectory() as work:
        work = pathlib.Path(work)
        lines = []
        for at, (game, choice, _, seed, turns, player) in enumerate(jobs):
            lud = LUDII / "Common/res/lud"
            lines.append(f"play\t{lud}\t{game}\t{choice}\t{seed}\t{turns}\t{player}\t{work}/{at}.jsonl")
        (work / "jobs.tsv").write_text("\n".join(lines) + "\n")
        run = [REPO / "tools/oracle/run.sh", "Traces", "batch", work / "jobs.tsv", "0", "1"]
        done = subprocess.run(run, capture_output=True, text=True)
        report = done.stdout.splitlines()
        if len(report) != len(jobs):
            sys.exit(done.stdout + done.stderr[-4000:])
        for at, (game, _, name, *_) in enumerate(jobs):
            if not report[at].startswith("OK"):
                continue
            file = REPO / "fixtures/traces/puzzles" / game.rsplit("/", 1)[1] / f"{name}.jsonl"
            file.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run([REPO / "target/release/ludii", "shorten", work / f"{at}.jsonl", file], check=True)
    failed = [line for line in report if not line.startswith("OK")]
    print("\n".join(failed + [f"{len(jobs) - len(failed)} of {len(jobs)} traces written"]))
    sys.exit(bool(failed))


if __name__ == "__main__":
    main(sys.argv[1:])
