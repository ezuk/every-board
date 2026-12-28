#!/usr/bin/env python3
"""Chooses games for the display review (docs/reviews/display.md): together they have every way of
showing something that a game asks for.

Usage: tools/oracle/display_sample.py [part of a name...]
Games with one of the parts in their name are always chosen. The rest are as few as possible, the
less known ones first. Prints a line for each game: its name, and what no game before it has.
Reads the games' full texts, which survey.sh writes to target/oracle/expanded, or ORACLE/expanded.
"""

import collections
import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TEXTS = pathlib.Path(os.environ.get("ORACLE", ROOT / "target/oracle")) / "expanded"
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
PICTURES = LUDII / "Common/res/img/svg"
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[(){}]|[^\s(){}"]+')
# Words that stand for a player, a place in the world or a colour do not make another setting.
PLAIN = re.compile(r"P\d+|Each|All|Shared|Neutral|Mover|Next|[NSEW]+|True|False")
GRAPHICS = {"board", "piece", "region", "show", "no", "stackType", "hiddenImage", "player"}
EQUIPMENT = {
    "hand", "dice", "deck", "dominoes", "tile", "track", "card", "map", "regions",
    "mancalaBoard", "surakartaBoard", "boardless",
}  # fmt: skip
RULES = {
    "cover": "stacks", "stack:True": "stacks", "count": "counts", "hidden": "secrets",
    "hide": "secrets", "setState": "states", "simultaneous": "turns at the same time",
    "score": "scores", "bet": "bets", "vote": "votes", "propose": "offers",
}  # fmt: skip


def main():
    families = piece_families()
    found = {}
    for path in sorted(TEXTS.rglob("*.txt")):
        name = str(path.relative_to(TEXTS))[: -len(".txt")]
        found[name] = features(path.read_text(), families)
    known = collections.Counter(feature for features in found.values() for feature in features)
    left, chosen = set(known), []

    def choose(name):
        chosen.append((name, sorted(found[name] & left)))
        left.difference_update(found[name])

    for name in found:
        if any(part in name for part in sys.argv[1:]):
            choose(name)
    while left:
        # The rarest feature decides, so that a game never comes for something others have too
        rare = min(left, key=lambda feature: (known[feature], feature))
        having = [name for name in found if rare in found[name]]
        choose(max(having, key=lambda name: (len(found[name] & left), name)))
    for name, new in chosen:
        print(name, "; ".join(new), sep="\t")
    print(f"{len(chosen)} games have all {len(known)} features", file=sys.stderr)


def features(text, families):
    """Everything about a game that says how something is drawn."""
    found = set()
    game, _, about = text.partition("\n=====\n")
    for call in calls(read(game)):
        name = call[0]
        if name == "board" and len(call) > 1:
            found |= {f"board shape {shape}" for shape in shapes(call[1])}
        elif name in EQUIPMENT:
            found.add(f"equipment {name}")
        elif name == "piece" and len(call) > 1:
            found.add(f"pieces {families.get(bare(call[1]), 'without a known picture')}")
        for word in [name, *(word for word in call if isinstance(word, str))]:
            if word in RULES:
                found.add(RULES[word])
    for call in calls(read(about)):
        if call[0] == "graphics":
            for item in calls(call[1:]):
                found |= setting(item)
    return found


def setting(item):
    """What one part of (graphics ...) asks for, with its named arguments but without their values."""
    if item[0] not in GRAPHICS:
        return set()
    words = [word for word in item[1:] if isinstance(word, str) and word[0].isupper()]
    words = [word for word in words if not PLAIN.fullmatch(word)][:3]
    if not words:
        return set()
    named = [word.split(":")[0] for word in item[1:] if isinstance(word, str) and re.match(r"\w+:", word)]
    kind = " ".join([item[0], words[0]])
    return {" ".join([item[0], *words]), *(f"{kind} with {name}" for name in named)}


def shapes(graph):
    """The names of the functions that make a board, with the words that choose a shape."""
    for call in calls([graph]):
        words = [word for word in call[1:] if isinstance(word, str) and re.match(r"[A-Z]", word)]
        yield " ".join([call[0], *(word for word in words if not PLAIN.fullmatch(word))][:3])


def calls(tree):
    """Every bracket in a tree that has a name."""
    for part in tree:
        if isinstance(part, list):
            if part and isinstance(part[0], str) and re.match(r"[a-zA-Z]", part[0]):
                yield part
            yield from calls(part)


def read(text):
    """A text as nested lists of words. A name before a bracket stays a word of its own."""
    stack = [[]]
    for token in TOKEN.findall(text):
        if token in "({":
            stack.append([])
        elif token in ")}":
            if len(stack) > 1:
                done = stack.pop()
                stack[-1].append(done)
        else:
            stack[-1].append(token)
    return stack[0]


def bare(name):
    return re.sub(r"\d+$", "", name.strip('"')).lower() if isinstance(name, str) else ""


def piece_families():
    """The folder of Java's picture for each name of a piece."""
    files = sorted(PICTURES.rglob("*.svg"), reverse=True)
    return {bare(path.stem): f"from {path.relative_to(PICTURES).parent}" for path in files}


main()
