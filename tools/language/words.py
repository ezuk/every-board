"""The sets of words that arguments take, and the names of pictures."""
import re

from render import FEW, sentence
from table import ROOT

# Where a set is described that is not in words.md.
PLACES = {
    "game.util.directions.AbsoluteDirection": "directions",
    "game.util.directions.RelativeDirection": "directions",
    "game.util.directions.CompassDirection": "directions",
    "metadata.graphics.util.ContainerStyleType": "looks",
    "metadata.graphics.util.BoardGraphicsType": "looks",
    "metadata.graphics.util.ComponentStyleType": "looks-pieces",
    "metadata.graphics.util.PieceStackType": "looks-pieces",
    "metadata.graphics.util.colour.UserColourType": "looks",
}
COLOURS = "metadata.graphics.util.colour.UserColourType"
MANY = 3  # A set that so many rules take is described once.


def shared(language):
    """The sets of words that get a description of their own, with the rules that take them."""
    takers = {}
    for entry in language.entries:
        for shape in entry.forms:
            for parameter in shape.form.parameters:
                if language.is_words(parameter.type) and parameter is not language.selector(shape.form):
                    names = takers.setdefault(parameter.type, [])
                    if entry.title not in names:
                        names.append(entry.title)
    return {n: t for n, t in takers.items() if len(t) >= MANY or len(language.words(n)) > FEW or n in PLACES}


def place(name):
    return PLACES.get(name, "words")


def members(title):
    """The words that `P1 to P16` stands for."""
    match = re.fullmatch(r"([A-Za-z]+)(\d+) to \1(\d+)", title)
    if not match:
        return [title]
    start, first, last = match.groups()
    return [f"{start}{number}" for number in range(int(first), int(last) + 1)]


def section(renderer, name, takers):
    """The description of one set of words."""
    language = renderer.language
    java, more = language.java[name], renderer.additions.get(name, {})
    renderer.used.add(name)
    about = more.get("words", {})
    series = {first: (title, rest) for title in about for first, *rest in [members(title)] if rest}
    unknown = set(about) - set(language.words(name)) - {title for title, _ in series.values()}
    if unknown:
        raise ValueError(f"{name} has no words {unknown}")
    lines = [f"## {name.rsplit('.', 1)[-1]}", "", more.get("text") or sentence(java.get("text", ""))]
    if len(takers) <= 12:
        lines.append(f"Taken by {', '.join(takers)}.")
    lines += ["", *[f"- {note}" for note in more.get("notes", [])], ""] if more.get("notes") else [""]
    if name == COLOURS:
        return "\n".join([*lines, colours() + "."])
    comments = {language.table.spelling.get(f"{name}.{w}", w): t for w, t in java["words"].items()}
    done = set()
    for word in language.words(name):
        if word in done:
            continue
        if word in series:
            title, rest = series[word]
            done.update(rest)
            lines.append(f"- {title}: {about[title]}")
            continue
        text = about.get(word) or sentence(comments.get(word, ""))
        left_out = " Not in this version." if renderer.support.get(f"{name}={word}") else ""
        lines.append(f"- {word}: {text}{left_out}")
    return "\n".join(lines)


def sections(renderer, file):
    """The sets of words that belong in one file."""
    found = shared(renderer.language)
    names = sorted((n for n in found if place(n) == file), key=lambda n: n.rsplit(".", 1)[-1])
    briefs = []
    for name in names:
        short_name = name.rsplit(".", 1)[-1]
        more = renderer.additions.get(name, {})
        text = more.get("text") or renderer.language.java[name].get("text", "")
        briefs.append(f"- {short_name}: {renderer.brief(short_name, text)}")
    return [section(renderer, name, found[name]) for name in names], briefs


def pages(renderer):
    parts, briefs = sections(renderer, "words")
    yield "words", "Fixed words", "\n\n".join(parts), briefs
    yield "pictures", "Names of pieces that have a picture", pictures(), ["- the names for (piece ...) that come with a drawing"]


def pictures():
    """The names of pictures in the engine's own file, by the folder they come from."""
    folders = {}
    known = dict(line.split("\t") for line in (ROOT / "tools/language/pictures.tsv").read_text().splitlines())
    for name in art():
        folders.setdefault(known.get(name, "other"), []).append(name)
    return "\n\n".join(
        f"## {folder}\n\n{', '.join(sorted(names))}" for folder, names in sorted(folders.items(), key=lambda f: f[0].lower())
    )


def colours():
    """The named colours, from the table that the engine draws with."""
    code = (ROOT / "crates/ludii-app/src/scene/look/colour.rs").read_text()
    return ", ".join(f"{name} #{value}" for name, value in re.findall(r'\("(\w+)", 0x(\w{6})\)', code))


def art():
    """The names in art.bin. `crates/ludii-app/src/scene/art.rs` describes the file."""
    data = (ROOT / "crates/ludii-app/src/scene/art.bin").read_bytes().removeprefix(b"LART1")
    place = 0

    def number():
        nonlocal place
        value = shift = 0
        while True:
            byte = data[place]
            place += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value

    names = []
    for _ in range(number()):
        length = number()
        names.append(data[place : place + length].decode())
        place += length
        outlines = number()
        place += outlines
    return names
