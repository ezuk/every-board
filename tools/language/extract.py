#!/usr/bin/env python3
"""Copies the comments of Ludii's Java source about the language into java-comments.json, and the
folders of its pictures of pieces into pictures.tsv.

Usage: tools/language/extract.py [--check]

The Java checkout is $LUDII or ~/Documents/GitHub/Ludii. The texts are Cameron Browne's and his
co-authors', from Ludii 1.3.14, under CC BY-NC-ND 4.0 and used with his permission.
"""
import json
import os
import pathlib
import re
import sys

from table import Table

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "java-comments.json"
PICTURES = HERE / "pictures.tsv"
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
SOURCE = LUDII / "Core/src"

SKIP = re.compile(r"\s+|//[^\n]*|/\*(?!\*)(?:.|\n)*?\*/|@\w+(?:\s*\((?:[^()\"]|\"[^\"]*\")*\))?")


def clean(text):
    """A comment without its stars, on one line."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in text.splitlines()]
    text = " ".join(line.strip() for line in lines)
    text = re.sub(r"\{\\(?:tt|it|bf)\s+([^{}]*)\}", r"\1", text)
    text = re.sub(r"\{@(?:link|code)\s+([^{}]*)\}", r"\1", text)
    text = re.sub(r"\\url\{([^{}]*)\}", r"\1", text)
    text = re.sub(r"\$(\\\w+)\$", r"\1", text).replace("``", '"').replace("''", '"')
    return re.sub(r"\s+", " ", text).strip()


def comment(block):
    """The description of a Javadoc block and its tags."""
    parts = re.split(r"(?m)^\s*\*?\s*@(\w+)", block)
    found = {"text": clean(parts[0])}
    for tag, text in zip(parts[1::2], parts[2::2]):
        text = clean(text)
        if tag == "param":
            name, _, rest = text.partition(" ")
            found.setdefault("params", []).append([name, rest.strip()])
        elif tag == "example":
            found.setdefault("examples", []).append(text)
        elif tag == "remarks":
            found["remarks"] = text
    return {key: value for key, value in found.items() if value}


def before(source, position):
    """The Javadoc comment that belongs to the declaration at `position`, if any."""
    for block in reversed(list(re.finditer(r"/\*\*((?:.|\n)*?)\*/", source[:position]))):
        between = SKIP.sub("", source[block.end() : position])
        between = re.sub(r"\b(?:public|private|protected|static|final|abstract)\b", "", between)
        return comment(block.group(1)) if re.fullmatch(r"[\w<>?, ]*", between.strip()) else {}
    return {}


def blank(source):
    """The source with comments and strings blanked, so that brackets can be counted."""
    def hide(match):
        return re.sub(r"[^\n]", " ", match.group())

    return re.sub(r"/\*(?:.|\n)*?\*/|//[^\n]*|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])'", hide, source)


def close(text, start):
    """The place of the bracket that closes the one at `start`."""
    pairs = {"(": ")", "{": "}"}
    depth, opening, closing = 0, text[start], pairs[text[start]]
    for place in range(start, len(text)):
        depth += (text[place] == opening) - (text[place] == closing)
        if depth == 0:
            return place
    raise ValueError("a bracket is not closed")


def body_of(name, bare):
    """Where a class is declared, and where its body starts and ends."""
    declared = re.search(rf"\b(?:class|enum|interface)\s+{name}\b", bare)
    start = bare.index("{", declared.end())
    return declared.start(), start, close(bare, start)


def names(bare, start):
    """The names of the parameters listed from the bracket at `start`."""
    inside = bare[start + 1 : close(bare, start)]
    inside = re.sub(r"@\w+(?:\s*\([^()]*\))?", " ", inside)
    while "<" in inside:
        inside = re.sub(r"<[^<>]*>", "", inside)
    return [re.search(r"(\w+)(?:\s*\[\])*\s*$", part).group(1) for part in inside.split(",") if part.strip()]


def depth_at(bare, start, place):
    return bare.count("{", start, place) - bare.count("}", start, place)


def forms(name, source, bare, span):
    """The comments of the `construct` methods and constructors, in the order of the source."""
    _, start, end = span
    for kind, pattern in (
        ("construct", r"\bstatic\s+[\w<>\[\].]+\s+(construct)\s*\("),
        ("new", rf"(?<![\w.])(?<!new )({name})\s*\("),
    ):
        for match in re.finditer(pattern, bare[start:end]):
            place = start + match.start()
            if depth_at(bare, start, place) != 1:
                continue
            opening = start + match.end() - 1
            yield kind, names(bare, opening), before(source, place)


def words(source, bare, span):
    """The comments of the words of an enum."""
    _, start, end = span
    found, place = {}, start + 1
    while place < end:
        match = re.compile(r"[\s,]*(?:@\w+\s*)*(\w+)\s*").match(bare, place)
        if not match:
            break
        found[match.group(1)] = before(source, match.start(1)).get("text", "")
        place = match.end()
        while place < end and bare[place] in "({":
            place = close(bare, place) + 1
            place = re.compile(r"\s*").match(bare, place).end()
        if bare[place] != ",":
            break
    return found


def extract():
    table, result = Table(), {}
    for name, cls in table.classes.items():
        if not name.startswith(("game.", "metadata.")) or name.startswith("metadata.ai."):
            continue
        outer, _, inner = name.partition("$")
        path = SOURCE / (outer.replace(".", "/") + ".java")
        source = path.read_text(errors="replace")
        bare = blank(source)
        short = inner or outer.rsplit(".", 1)[-1]
        span = body_of(short, bare)
        entry = before(source, span[0])
        entry.pop("params", None)
        if "enum" in cls.flags:
            entry["words"] = words(source, bare, span)
            missing = table.words.get(name, set()) - {
                table.spelling.get(f"{name}.{word}", word) for word in entry["words"]
            } - set(entry["words"])
            if missing:
                print(f"{name}: no comment found for {sorted(missing)}", file=sys.stderr)
        else:
            entry["forms"] = pair(name, cls, list(forms(short, source, bare, span)))
        result[name] = entry
    return result


def pair(name, cls, found):
    """The comments of the forms in the order of the table."""
    paired = []
    for form in cls.forms:
        wanted = [parameter.name for parameter in form.parameters]

        def lower(items):
            return [item[:1].lower() + item[1:] for item in items]

        for place, (kind, given, text) in enumerate(found):
            if kind == form.kind and lower(given) == lower(wanted):
                paired.append(text)
                del found[place]
                break
        else:
            print(f"{name}: no source found for a form with {wanted}", file=sys.stderr)
            paired.append({})
    return paired


def pictures():
    """The name of every picture of a piece and its folder. The first path of a name counts."""
    folder, found = LUDII / "Common/res/img/svg", {}
    for path in sorted(folder.rglob("*.svg"), key=str):
        found.setdefault(path.name.split(".")[0].lower(), path.relative_to(folder).parts[0])
    return "".join(f"{name}\t{place}\n" for name, place in sorted(found.items()))


def main():
    comments = json.dumps(dict(sorted(extract().items())), indent=1, ensure_ascii=False) + "\n"
    for path, text in ((OUT, comments), (PICTURES, pictures())):
        if "--check" not in sys.argv:
            path.write_text(text)
        elif path.read_text() != text:
            sys.exit(f"{path.name} differs from the Java source. Run tools/language/extract.py")


if __name__ == "__main__":
    main()
