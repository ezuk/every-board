"""The ready-made definitions, from the files in games/def."""
import dataclasses
import re

from table import ROOT

PACK = ROOT / "games"
FILES = [
    ("definitions-rules", "Ready-made definitions: rules", ("conditions", "directions", "functions", "rules", "walk")),
    ("definitions-boards", "Ready-made definitions: boards and pieces", ("equipment",)),
]
LONG = 130  # A body of more words is left out.


@dataclasses.dataclass
class Definition:
    """One ready-made definition."""

    name: str
    folder: str
    text: str
    arguments: list
    examples: list
    body: str
    games: list = dataclasses.field(default_factory=list)


def plain(text):
    """A comment in the words that the reference uses."""
    text = re.sub(r"\s*This ludemeplex can be used only (as an effect|in an ending condition)\.", "", text)
    text = text.replace("ludemeplex", "definition").replace("ludeme", "rule")
    return re.sub(r"``?(\w+)''?", r"'\1'", text)


def read(path):
    """A definition with its comments."""
    source = path.read_text()
    head, _, rest = source.partition("(define")
    comments = [line.strip()[2:].strip() for line in head.splitlines() if line.strip().startswith("//")]
    text, arguments, examples = [], [], []
    for line in comments:
        if match := re.match(r"#(\d+)\s*=?\s*(.*)", line):
            arguments.append((int(match.group(1)), match.group(2)))
        elif line.startswith("@example"):
            examples.append(line.removeprefix("@example").strip())
        elif examples:
            examples[-1] += " " + line
        elif arguments:
            number, about = arguments[-1]
            arguments[-1] = (number, f"{about} {line}")
        elif line:
            text.append(line)
    name = re.match(r'\s*"([^"]+)"', rest).group(1)
    body = rest[rest.index(f'"{name}"') + len(name) + 2 :].rstrip()
    body = re.sub(r"//[^\n]*", "", body.removesuffix(")"))
    folder = "/".join(path.relative_to(PACK / "def").parts[:-1])
    arguments = [(number, plain(about)) for number, about in arguments]
    return Definition(name, folder, plain(" ".join(text)), arguments, examples, body)


def load():
    """Every definition, with the games that use it."""
    found = {d.name: d for d in map(read, sorted((PACK / "def").rglob("*.def")))}
    for path in sorted((PACK / "lud").rglob("*.lud")):
        source = re.sub(r"(?m)^\s*//[^\n]*", "", path.read_text())
        rules = source.split("(metadata")[0]
        own = set(re.findall(r'\(define\s+"([^"]+)"', rules))
        game = str(path.relative_to(PACK / "lud").with_suffix(""))
        for name in set(re.findall(r'"(\w+)"', rules)) - own:
            if name in found:
                found[name].games.append((len(rules), game))
    return found


def tidy(body):
    """A body with its brackets lined up, short groups on one line."""
    tokens = re.findall(r'"[^"]*"|[(){}]|[^\s(){}"]+', body)
    tree, _ = parse(tokens, 0)
    return "\n".join(line for node in tree for line in layout(node, 0))


def parse(tokens, place):
    nodes = []
    while place < len(tokens):
        token = tokens[place]
        if token in "({":
            inner, place = parse(tokens, place + 1)
            nodes.append((token, inner))
        elif token in ")}":
            return nodes, place + 1
        else:
            nodes.append(token)
            place += 1
    return nodes, place


def flat(node):
    if isinstance(node, str):
        return node
    opening, inner = node
    text = ""
    for item in inner:
        text += flat(item) if not text or text.endswith(":") else f" {flat(item)}"
    return opening + text + {"(": ")", "{": "}"}[opening]


def layout(node, depth):
    pad, line = "  " * depth, flat(node)
    if isinstance(node, str) or len(pad) + len(line) <= 96:
        return [pad + line]
    opening, inner = node
    lines, head = [], opening
    items = list(inner)
    while items and isinstance(items[0], str) and not items[0].endswith(":"):
        head += ("" if head == opening else " ") + items.pop(0)
    lines.append(pad + head)
    label = ""
    for item in items:
        if isinstance(item, str) and item.endswith(":"):
            label = item
            continue
        block = layout(item, depth + 1)
        block[0] = "  " * (depth + 1) + label + block[0].lstrip()
        lines += block
        label = ""
    lines[-1] += {"(": ")", "{": "}"}[opening]
    return lines


def pages(renderer):
    """The files about definitions."""
    from render import indented, sentence, used

    found = load()
    more = {name: renderer.additions.get(f'"{name}"', {}) for name in found}
    renderer.used |= {f'"{name}"' for name in found}
    users = {name: [] for name in found}
    for definition in found.values():
        for name in set(re.findall(r'"(\w+)"', definition.body)) & set(found):
            users[name].append(definition.name)
    for file, title, folders in FILES:
        parts, names = [], []
        chosen = [d for d in found.values() if d.folder.split("/")[0] in folders]
        for definition in sorted(chosen, key=lambda d: (order(folders, d), d.name)):
            name, extra = definition.name, more[definition.name]
            text = extra.get("text") or sentence(definition.text)
            games = [game for _, game in sorted(definition.games)]
            facts = [f"Gives: {extra.get('gives') or gives(definition)}."]
            facts.append(used(len(games), 0, spread(games)) if games else "No game uses it directly.")
            if users[name]:
                facts.append(f"Part of {', '.join(sorted(users[name]))}.")
            lines = [f'## "{name}"', "", " ".join(facts), "", text]
            arguments = dict(definition.arguments)
            arguments |= {int(number): about for number, about in extra.get("arguments", {}).items()}
            written = {int(n) for n in re.findall(r"#(\d+)", definition.body)}
            if written:
                lines.append("")
            for number in sorted(written):
                lines.append(f"- #{number}: {sentence(arguments[number])}")
            body = tidy(definition.body)
            if len(body.split()) <= LONG:
                lines += ["", "Stands for:", "", indented(body)]
            else:
                lines += ["", f"Stands for a text of {len(body.split())} words, in games/def/{definition.folder}/."]
            lines += ["", *[f"- {note}" for note in extra.get("notes", [])]] if extra.get("notes") else []
            examples = extra.get("examples") or definition.examples or [f'("{name}")']
            kind = extra.get("frame") or frame(definition)
            lines += ["", f"Example{'s' if len(examples) > 1 else ''}, as {kind}:", ""]
            lines += [indented(example) for example in examples]
            parts.append("\n".join(lines))
            names.append(name)
        yield file, title, "\n\n".join(parts), renderer.brief.several(names)


def order(folders, definition):
    return folders.index(definition.folder.split("/")[0]), definition.folder


def spread(games):
    """The shortest games, from different folders where there are enough of them."""
    folders, first, others = set(), [], []
    for game in games:
        folder = game.rpartition("/")[0]
        (others if folder in folders else first).append(game)
        folders.add(folder)
    return (first + others)[:3]


KINDS = [
    ("conditions", "condition"), ("directions", "directions"), ("functions", "number"), ("walk", "walk"),
    ("equipment/board/tracks", "tracks"), ("equipment/board", "board"), ("equipment/dice", "equipment"),
    ("equipment/graph", "board shape"), ("equipment/pieces", "equipment"), ("equipment/players", "players"),
    ("equipment", "equipment"), ("rules/end", "end rule"), ("rules/phase", "phase"), ("rules/play/capture", "consequence"),
    ("rules/play/consequences", "consequence"), ("rules/play/dice", "moves"), ("rules/play", "moves"),
    ("rules/start", "start rule"),
]  # fmt: skip


def frame(definition):
    return next(kind for folder, kind in KINDS if definition.folder.startswith(folder))


def gives(definition):
    return frame(definition)
