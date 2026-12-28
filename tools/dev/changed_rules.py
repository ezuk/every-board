#!/usr/bin/env python3
"""Changes one rule in each of many finished games and counts how often 'ludii compare' notices.
Usage: tools/dev/changed_rules.py [games] [ludii] (150, target/release/ludii)
Lists every game in target/changed-rules.tsv. A change that is not noticed is in a definition that the
game does not use ("unused"), in a rule that the answer names as never tried ("untried"), or "missed",
which needs a look: it can be without effect."""

import collections
import concurrent.futures
import json
import os
import pathlib
import random
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
COUNT = int(sys.argv[1]) if len(sys.argv) > 1 else 150
LUDII = sys.argv[2] if len(sys.argv) > 2 else ROOT / "target/release/ludii"
SECONDS = 600
CHANGES = [
    (r"\bOrthogonal\b", "Diagonal"),
    (r"\bDiagonal\b", "Orthogonal"),
    (r"result Mover Win", "result Mover Loss"),
    (r"result Mover Loss", "result Mover Win"),
    (r"\bis Enemy\b", "is Friend"),
    (r"\bForward\b", "Backward"),
    (r"\(remove \(to\)\)", "(remove (from))"),
    (r"\bis Line 3\b", "is Line 4"),
    (r"\bis Line 4\b", "is Line 3"),
    (r"\bis Line 5\b", "is Line 4"),
    (r"count:(\d+)", lambda found: f"count:{int(found[1]) + 1}"),
    (r"\bAll\b", "Orthogonal"),
    (r"\(is Empty \(to\)\)", "True"),
    (r"\bno Moves Next\b", "no Moves Mover"),
    (r'\(place "(\w+)" (\d+)\)', lambda found: f'(place "{found[1]}" {int(found[2]) + 1})'),
    (r"\(then \(moveAgain\)\)", ""),
    (r"\bNext Win\b", "Next Loss"),
]


def changed(text, luck):
    """The text with one rule changed, the line, and what was there before and after."""
    body = text[: text.find("(metadata")]
    options = body.find("(option")
    found = [
        (match, new)
        for pattern, new in CHANGES
        for match in re.finditer(pattern, body)
        if "//" not in body[body.rfind("\n", 0, match.start()) + 1 : match.start()]
        and (options < 0 or match.start() < options)
    ]
    if not found:
        return None
    match, new = luck.choice(found)
    new = new(match) if callable(new) else new
    text = text[: match.start()] + new + text[match.end() :]
    return text, body.count("\n", 0, match.start()) + 1, match[0], new


def lines(text, line, column):
    """The lines of the rule that starts at a place."""
    at = sum(len(before) + 1 for before in text.split("\n")[: line - 1]) + column - 1
    end, depth = at, 0
    while end < len(text):
        depth += {"(": 1, ")": -1}.get(text[end], 0)
        end += 1
        if depth == 0:
            break
    return range(line, line + text.count("\n", at, end) + 1)


def compare(task):
    """What the comparison says about a game and its changed text."""
    path, (text, line, old, new) = task
    with tempfile.TemporaryDirectory() as folder:
        other = pathlib.Path(folder) / "changed.lud"
        other.write_text(text)
        command = [LUDII, "compare", path, other, "--games", "10", "--json"]
        try:
            run = subprocess.run(command, capture_output=True, text=True, timeout=SECONDS)
            answer = json.loads(run.stdout or run.stderr)
            if answer.get("verdict") == "same":
                texts = [subprocess.check_output([LUDII, "expand", file]) for file in (path, other)]
                if texts[0] == texts[1]:
                    return "unused", path, line, old, new, ""
        except (subprocess.TimeoutExpired, ValueError) as error:
            return "failed", path, line, old, new, type(error).__name__
    if "verdict" not in answer:
        problem = answer.get("problem") or json.dumps(answer.get("findings"))
        return "unreadable", path, line, old, new, problem[:150]
    if answer["verdict"] == "different":
        return "different", path, line, old, new, answer["difference"]["message"]
    untried = {
        line
        for rules, body in zip(answer["unused"], (path.read_text(), text))
        for rule in rules
        if "file" not in rule
        for line in lines(body, rule["line"], rule["column"])
    }
    kind = answer["verdict"]
    if kind == "same":
        kind = "untried" if line in untried else "missed"
    return kind, path, line, old, new, f"{answer['finished']} games, {answer['turns']} turns"


def main():
    luck = random.Random(11)
    paths = sorted((ROOT / "games/lud").rglob("*.lud"))
    luck.shuffle(paths)
    tasks = []
    for path in paths:
        text = path.read_text()
        if len(tasks) == COUNT:
            break
        # A match is compared by its games, and very long files only take time.
        change = changed(text, luck) if "(match" not in text and len(text) < 60_000 else None
        if change:
            tasks.append((path, change))
    counts = collections.Counter()
    with (
        concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool,
        open(ROOT / "target/changed-rules.tsv", "w", encoding="utf-8") as table,
    ):
        for kind, path, *rest in pool.map(compare, tasks):
            counts[kind] += 1
            print(kind, path.relative_to(ROOT), *rest, sep="\t", file=table, flush=True)
    told = ", ".join(f"{count} {kind}" for kind, count in counts.most_common())
    print(f"{len(tasks)} games: {told}")


if __name__ == "__main__":
    main()
