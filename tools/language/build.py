#!/usr/bin/env python3
"""Writes the reference of the language, docs/language/reference/.

Usage: tools/language/build.py          writes the files
       tools/language/build.py --check  says whether they are up to date

It reads only files of this repository, so the result is the same everywhere:
  crates/ludii-core/data/language.txt  the forms of every rule, from Ludii's Java source
  tools/language/java-comments.json    the comments of that source (tools/language/extract.py)
  tools/language/usage.tsv             which games use what (ludii check examples usage)
  tools/language/support.json          what this version leaves out (tools/language/probe.py)
  tools/language/additions/*.toml      corrections and additions, by the name of the rule
  tools/language/topics/*.md           the introduction of each file
  tools/language/terms.txt             the words of rulebooks and the entries they lead to
  games/                               the games and the ready-made definitions
"""
import pathlib
import sys

import definitions
import render
import terms
import words
from model import HERE, Language
from table import ROOT
from topics import TOPICS, topic_of

OUT = ROOT / "docs/language/reference"
SOURCE = (
    "Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; "
    "texts changed and added by Every Board."
)


def files():
    """The name and text of every file of the reference."""
    language = Language()
    renderer = render.Renderer(language)
    by_topic = {}
    for entry in language.entries:
        by_topic.setdefault(topic_of(entry), []).append(entry)
    index, result = [], {}
    for file, title, _ in TOPICS:
        entries = renderer.ordered(by_topic.get(file, []))
        sets, briefs = words.sections(renderer, file)
        body = "\n\n".join([*(renderer.entry(entry) for entry in entries), *sets])
        result[f"{file}.md"] = page(file, title, body)
        index.append((file, title, renderer.briefs(entries) + briefs))
    for file, title, body, briefs in [*words.pages(renderer), *definitions.pages(renderer)]:
        result[f"{file}.md"] = page(file, title, body)
        index.append((file, title, briefs))
    result["terms.md"] = page("terms", "Words of rulebooks", terms.page(terms.places(result)))
    index.insert(0, ("terms", "Words of rulebooks", ["- what a player says, and which entry it leads to"]))
    renderer.finish()
    result["INDEX.md"] = contents(index, result)
    return result


def page(file, title, body):
    path = HERE / f"topics/{file}.md"
    intro = path.read_text().strip() if path.exists() else ""
    return "\n\n".join(part for part in (f"# {title}", intro, body, SOURCE) if part) + "\n"


def contents(index, pages):
    """The index: what exists and which file it is in."""
    intro = (HERE / "topics/INDEX.md").read_text().strip()
    parts = [intro]
    for file, title, briefs in index:
        size = round(len(pages[f"{file}.md"].split()) / 100) * 100
        parts.append(f"## {file}.md: {title} ({size} words)\n\n" + "\n".join(briefs))
    return "\n\n".join(parts) + f"\n\n{SOURCE}\n"


def main():
    wanted = files()
    if "--check" in sys.argv:
        found = {path.name: path.read_text() for path in OUT.glob("*.md")}
        wrong = sorted(name for name in wanted | found if wanted.get(name) != found.get(name))
        if wrong:
            sys.exit(f"Not up to date: {', '.join(wrong)}. Run tools/language/build.py")
        return
    OUT.mkdir(parents=True, exist_ok=True)
    for path in OUT.glob("*.md"):
        if path.name not in wanted:
            path.unlink()
    for name, text in wanted.items():
        pathlib.Path(OUT / name).write_text(text)
    total = sum(len(text.split()) for text in wanted.values())
    print(f"{len(wanted)} files, {total} words")


if __name__ == "__main__":
    main()
