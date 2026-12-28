#!/usr/bin/env python3
"""Writes the lists of what there is in docs/language, from the files themselves: the indexes of the
recipes and pitfalls, and llms.txt.

tools/language/lists.py          writes them
tools/language/lists.py --check  says whether they are up to date
"""

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[2] / "docs/language"

# The order of the recipes in their list.
FAMILIES = {
    "Moving and capturing": [
        "step-capture", "slide-checkmate", "hop-forced-capture", "capture-the-most",
        "hop-without-capture", "custodial-escape", "push", "remember-moves",
        "captured-pieces-return", "stacks", "hunt", "points-and-lines", "gates",
    ],
    "Placing": [
        "line", "connect", "surround-territory", "flip", "place-then-move", "edges-and-boxes",
        "large-tiles", "shoot-and-block", "walls",
    ],
    "Sowing": ["sow-and-capture", "sow-with-stores", "sow-relay"],
    "Dice, hands and secrets": [
        "race-hit-and-safe", "race-two-dice", "draft-and-score", "bidding", "hidden-pieces",
        "hide-and-guess",
        "choose-together", "piles",
    ],
    "Turns, players and variants": [
        "two-moves-a-turn", "last-one-standing", "teams", "options",
    ],
    "Puzzles": ["puzzle-moves", "puzzle-numbers"],
}
GROUPS = ["Moves", "Directions", "Choice", "Captures", "Places", "Effects", "Turns", "Endings"]


def header(path):
    """The comment at the start of a file: title, and the paragraphs below it."""
    lines = []
    for line in path.read_text().splitlines():
        if not line.startswith("//"):
            break
        lines.append(line[2:].strip())
    return lines[0], lines[2:]


def fields(lines):
    """The parts of a header that begin with a name and a colon."""
    found, name = {}, None
    for line in lines:
        start = re.match(r"(Words|Rules|Note|Group): ?(.*)", line)
        if start:
            name, line = start.groups()
            found[name] = []
        if line:
            found.setdefault(name, []).append(line)
    return found


def recipes():
    folder = HERE / "recipes"
    known = {path.stem for path in folder.glob("*.lud")}
    listed = [name for names in FAMILIES.values() for name in names]
    if known != set(listed):
        sys.exit(f"tools/language/lists.py does not list the same recipes: {known ^ set(listed)}")
    text = [
        "# Recipes",
        "",
        "Small complete games, each for one pattern of rulebooks. The head of a file lists its rules by "
        "number and what to take care of. The file `.scenario` beside it proves each rule by its "
        "number, and shows how such proofs are written. Read a recipe before you write its pattern.",
        "",
    ]
    for family, names in FAMILIES.items():
        text += [f"## {family}", ""]
        for name in names:
            title, rest = header(folder / f"{name}.lud")
            words = " ".join(fields(rest)["Words"])
            text.append(f"- `{name}.lud`: {title}. In rulebooks: {words}.")
        text.append("")
    return folder / "INDEX.md", "\n".join(text)


def with_code(text):
    """Marks the pieces of code in a sentence: what stands in brackets and begins like a rule."""
    code = r"\((?:[a-z][a-zA-Z]*(?: [^()]*(?:\([^()]*\)[^()]*)*)?)\)"
    return re.sub(code, lambda found: f"`{found[0]}`", text)


def item(text, name):
    """The text between the angle brackets of an option's item."""
    start = text.index(f'(item "{name}" <') + len(f'(item "{name}" <')
    end = min(at for at in (text.find('> "As ', start),) if at > 0)
    return text[start:end]


def pitfalls():
    folder = HERE / "pitfalls"
    groups = {group: [] for group in GROUPS}
    for path in sorted(folder.glob("*.lud")):
        title, rest = header(path)
        group, *lines = fields(rest)["Group"]
        text = path.read_text()
        groups[group].append(
            f"### {title}\n\n{with_code(' '.join(lines))}\n\n"
            f"Wrong: `{item(text, 'Wrong')}`\n\nRight: `{item(text, 'Right')}`\n\n"
            f"Tried in `{path.name}`.\n"
        )
    text = [
        "# Pitfalls",
        "",
        "Texts that the engine accepts and that play something else than was meant. Read this list "
        "before you write, and again when a scenario fails. Each one is a small game with both texts "
        "as an option, and the scenarios beside it show what each of them does.",
        "",
    ]
    for group, entries in groups.items():
        text += [f"## {group}", "", *entries]
    return folder / "INDEX.md", "\n".join(text)


def llms():
    text = [
        "# The Ludii game description language, for Every Board",
        "",
        "> How to write a board game as a .lud file that opens, plays by its rulebook and shows well: a "
        "guide, tested recipes, pitfalls, the grammar and a reference of every rule, with the finished "
        "games of Ludii 1.3.14 as the measure.",
        "",
        "Begin with the guide. Every example was run with the engine of Every Board. A file is not done "
        "until the checker has read, tested and played it. The texts of the reference are based on "
        "Ludii, by Cameron Browne and the Ludii team at Maastricht University, CC BY-NC-ND 4.0, used "
        "with permission.",
        "",
        "## Guide",
        "",
        "- [From a rulebook to a correct file](GUIDE.md): the questions to ask of a rulebook, and the work in order",
        "- [Writing the file](guide/writing.md): the language in the order in which an author needs it",
        "- [Translating from other sources](guide/translating.md): Zillions files, GDL, diagrams, forum posts, code, other languages",
        "- [What cannot be written](guide/limits.md): the limits, and what to say then",
        "- [An example](guide/example.md): one game from its text to the hand-over",
        "- [Recipes](recipes/INDEX.md): small complete games for the patterns of rulebooks, with scenarios that prove them",
        "- [Pitfalls](pitfalls/INDEX.md): texts that are accepted and play wrongly, with the right ones",
        "",
        "## Language",
        "",
        "- [Syntax](GRAMMAR.md): how a file is written, definitions, options, rulesets, messages",
        "- [What exists and where](reference/INDEX.md): every rule by topic, and which file to load for which question",
        "- [Words of rulebooks](reference/terms.md): from what a player says to the name of the rule",
        "",
        "## Optional",
        "",
    ]
    for path in sorted((HERE / "reference").glob("*.md")):
        if path.stem not in ("INDEX", "terms"):
            title = path.read_text().splitlines()[0].lstrip("# ")
            text.append(f"- [{title}](reference/{path.name})")
    return HERE / "llms.txt", "\n".join(text)


def main():
    stale = []
    for path, text in (recipes(), pitfalls(), llms()):
        text = text.rstrip() + "\n"
        if "--check" not in sys.argv:
            path.write_text(text)
        elif not path.exists() or path.read_text() != text:
            stale.append(path)
    if stale:
        names = ", ".join(str(path.relative_to(HERE)) for path in stale)
        sys.exit(f"{names}: out of date. Run python3 tools/language/lists.py")


if __name__ == "__main__":
    main()
