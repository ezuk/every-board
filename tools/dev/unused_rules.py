#!/usr/bin/env python3
"""Checks that rules which 'ludii try' says never came into effect really had none.
Usage: tools/dev/unused_rules.py [games] [ludii] (40, target/release/ludii)
Plays random games of finished games, puts False or True in the place of up to three conditions that
were always that, and plays the same games again. Needs target/author-unused.tsv, which 'ludii check
author' writes, to pick games from. Everything has to stay the same, except the numbers of a game that
runs out of work, because it is broken off at another point."""

import json
import pathlib
import random
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
COUNT = int(sys.argv[1]) if len(sys.argv) > 1 else 40
LUDII = sys.argv[2] if len(sys.argv) > 2 else ROOT / "target/release/ludii"


def play(path):
    """What 30 random games come to."""
    command = [LUDII, "try", path, "--games", "30", "--computer", "0", "--json"]
    run = subprocess.run(command, capture_output=True, text=True, check=False)
    return json.loads(run.stdout or run.stderr)


def end_of(text, at):
    """Where the call that starts at a place ends."""
    depth = 0
    while True:
        depth += {"(": 1, ")": -1}.get(text[at], 0)
        at += 1
        if depth == 0:
            return at


def without(text, rule):
    """The text with a constant in the place of a condition, or None if it is no such rule."""
    at = sum(len(line) + 1 for line in text.split("\n")[: rule["line"] - 1]) + rule["column"] - 1
    constant = "True" if "always true" in rule["what"] else "False"
    if rule["kind"] == "ending":
        start = re.match(r"\(if\s*(?=\()", text[at:])
        if not start:
            return None
        at += start.end()
    elif text[at] != "(" or not re.search("never true|always true", rule["what"]):
        return None
    return text[:at] + constant + text[end_of(text, at) :]


def main():
    lines = (ROOT / "target/author-unused.tsv").read_text().splitlines()
    own = [line for line in lines if "used in line" not in line and "(in def/" not in line]
    names = {line.split("\t")[0] for line in own if re.search("never true|never reached|always true", line)}
    names = random.Random(21).sample(sorted(names), COUNT)
    same = other = 0
    for name in names:
        path = ROOT / f"games/lud/{name}.lud"
        text, before = path.read_text(), play(path)
        rules = [
            rule
            for rule in before.get("unused", [])
            if rule["kind"] in ("condition", "ending") and not {"file", "usedInLine"} & rule.keys()
        ]
        for rule in random.Random(1).sample(rules, min(3, len(rules))):
            changed = without(text, rule)
            if changed is None:
                continue
            with tempfile.NamedTemporaryFile("w", suffix=".lud") as file:
                file.write(changed)
                file.flush()
                after = play(file.name)
            if after.get("random") == before["random"]:
                same += 1
            else:
                other += 1
                broken = before["random"]["brokenOff"]
                print(f"{name} line {rule['line']}: other games follow ({broken} ran out of work)")
    print(f"{same + other} rules left out: {same} without effect, {other} with")


if __name__ == "__main__":
    main()
