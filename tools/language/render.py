"""Turns the entries of the language into text."""
import json
import re
import tomllib

from model import HERE, KINDS, LITERALS, default

# Where Java's names for arguments say little, the names that the reference uses.
NAMES = {
    "dirn": "direction", "dirns": "directions", "dirnChoice": "directions", "locationFunction": "site",
    "regionFunction": "sites", "boolFn": "condition", "intFn": "number", "elementType": "type",
    "graphFn": "graph", "moverRole": "role", "nonDecision": "effect", "conditionSite": "left",
    "conditionSite2": "right",
}  # fmt: skip
# The words that describe the kinds of site, which most rules take.
SITE_TYPE = "game.types.board.SiteType"
THEN = "game.rules.play.moves.nonDecision.effect.Then"
BOARD_DEFAULT = re.compile(
    r"(the )?(default|cell)\b.*(type|board|intersections|uses this)\w*\)?|defaultsite|default", re.I
)
FEW = 7  # A set of at most so many words is listed where it is used.


class Renderer:
    """Writes entries, merging Java's comments with the additions."""

    def __init__(self, language):
        self.language = language
        self.support = json.loads((HERE / "support.json").read_text())
        self.additions, self.used, self.bare = {}, set(), []
        self.brief = Briefs((HERE / "briefs.txt").read_text())
        for path in sorted((HERE / "additions").glob("*.toml")):
            for name, addition in tomllib.loads(path.read_text()).items():
                if name in self.additions:
                    raise ValueError(f"{path.name}: {name} is there twice")
                self.additions[name] = addition
        for entry in language.entries:
            entry.title = self.more(entry).get("title", entry.title)
        titles = [entry.title for entry in language.entries]
        twice = {title for title in titles if titles.count(title) > 1}
        if twice:
            raise ValueError(f"these rules need a title: {sorted(twice)}")
        self.token = {}
        for entry in language.entries:
            self.token.setdefault(entry.cls.name, entry.name.split(" ")[0])

    def more(self, entry):
        """What the additions say about an entry."""
        for name in (entry.key, entry.title):
            if name in self.additions:
                self.used.add(name)
                return self.like(name, self.additions[name])
        return {}

    def like(self, name, more):
        """An addition, with what it shares with the addition named in `like`."""
        if "like" not in more:
            return more
        other = self.additions[more["like"]]
        old, new = f"({more['like']} ", f"({name.split(' (')[0]} "
        examples = [text.replace(old, new) for text in other.get("examples", [])]
        keep = {key: other[key] for key in ("params", "form") if key in other}
        return keep | {"examples": examples} | more

    def finish(self):
        """Every addition has to be about something that exists."""
        unknown = set(self.additions) - self.used
        if unknown:
            raise ValueError(f"additions about nothing: {sorted(unknown)}")
        if self.bare:
            raise ValueError(f"no example for {self.bare}")
        self.brief.finish()

    def ordered(self, entries):
        """The rules by name, then those without an effect, then those that are left out."""

        def rank(e):
            return 2 if self.is_left_out(e) else 1 if self.is_idle(e) else 0

        return sorted(entries, key=lambda e: (rank(e), e.title.lower(), e.title))

    def is_left_out(self, entry):
        return self.more(entry).get("left_out", self.support.get(entry.key, "") != "")

    def is_idle(self, entry):
        """Whether an entry can be written but changes nothing."""
        return self.more(entry).get("idle", False)

    def briefs(self, entries):
        """The lines about entries in the index."""
        lines = [
            f"- {entry.title}: {self.brief(entry.title, self.text(entry))}"
            for entry in entries
            if not self.is_left_out(entry) and not self.is_idle(entry)
        ]
        for title, group in (
            ("Without effect", [e for e in entries if self.is_idle(e) and not self.is_left_out(e)]),
            ("Not in this version", [e for e in entries if self.is_left_out(e)]),
        ):
            if group:
                lines.append(f"- {title}: {', '.join(entry.title for entry in group)}.")
        return lines

    def text(self, entry):
        return self.more(entry).get("text") or sentence(entry.text)

    def entry(self, entry):
        more = self.more(entry)
        lines = [f"## {entry.title}", "", self.facts(entry), "", self.text(entry)]
        if entry.remarks and "text" not in more and "remarks" not in more:
            lines.append(sentence(entry.remarks))
        elif more.get("remarks"):
            lines.append(more["remarks"])
        for number, shape in enumerate(entry.forms, 1):
            lines += ["", *self.form(entry, shape, number, more)]
        notes = more.get("notes", [])
        if notes:
            lines += ["", "Notes:", ""] + [f"- {note}" for note in notes]
        lines += self.examples(entry, more)
        return "\n".join(lines)

    def facts(self, entry):
        """What a rule gives, whether it works here, and who uses it."""
        facts = [f"Gives: {self.gives(entry)}."]
        if self.is_left_out(entry):
            facts.append("Not in this version: a file that uses it is refused.")
        elif self.is_idle(entry):
            facts.append("It can be written, but changes nothing in this version.")
        if entry.count or entry.chosen:
            facts.append(used(entry.count, entry.chosen, entry.games))
        elif not self.is_left_out(entry):
            facts.append("No game uses it.")
        return " ".join(facts)

    def gives(self, entry):
        return self.more(entry).get("gives", entry.kind)

    def examples(self, entry, more):
        found = list(more.get("examples", []))
        if "examples" not in more:
            fixed = more.get("fix", {})
            for shape in entry.forms:
                found += [fixed.get(text, text) for text in shape.examples]
            unknown = set(fixed) - {text for shape in entry.forms for text in shape.examples}
            if unknown:
                raise ValueError(f"{entry.title}: no such examples: {unknown}")
        found += more.get("more", [])
        found = [text for text in dict.fromkeys(found) if text]
        if not found and not more.get("wrong") and any(self.needs_nothing(shape.form) for shape in entry.forms):
            found = [f"({entry.name})"]
        if not found and not more.get("wrong"):
            self.bare.append(entry.title)
        lines = []
        frame = more.get("frame", self.frame(entry))
        left_out = [text for text in found if self.is_left_out(entry)] + more.get("left", [])
        works = [text for text in found if text not in left_out]
        for title, texts in (
            ("Examples" if len(works) > 1 else "Example", works),
            ("Not in this version", left_out),
            ("Wrong", more.get("wrong", [])),
        ):
            if texts:
                lines += ["", f"{title}, as {frame}:", ""] + [indented(text) for text in texts]
        return lines

    def needs_nothing(self, form):
        """Whether a form can be written without arguments."""
        selector = self.language.selector(form)
        must = any(kind in ("exactly-one", "at-least-one") for kind, _ in form.checks)
        return not must and all(p.optional or p is selector for p in form.parameters)

    def frame(self, entry):
        """What the examples of an entry are tried as."""
        return {"effect": "consequence"}.get(entry.kind, entry.kind)

    def form(self, entry, shape, number, more):
        """One form with a line for each of its arguments."""
        about = more.get("form", {}).get(str(number), {})
        renamed = NAMES | more.get("rename", {}) | about.get("rename", {})
        given = more.get("params", {}) | about.get("params", {})
        text = about.get("text", "" if len(entry.forms) == 1 else sentence(shape.text))
        parameters = [
            (index, parameter)
            for index, parameter in enumerate(shape.form.parameters)
            if self.language.can_be_written(parameter)
        ]
        selector = self.language.selector(shape.form)
        head = entry.name.split(" ")[0]
        if selector is not None:
            parameters = parameters[1:]
            head = f"{head} {entry.word}".strip()
        rows, pieces = [], []
        known = {parameter.name for _, parameter in parameters}
        for name in set(about.get("params", {})) - known:
            raise ValueError(f"{entry.title}: form {number} has no argument {name}")
        for index, parameter in parameters:
            name = renamed.get(parameter.name, parameter.name)
            missing = self.support.get(f"{entry.key}#{shape.form.index}#{index}", "")
            if self.literal(parameter):
                pieces.append((parameter, self.written(parameter, "")))
                continue
            described = given.get(parameter.name, shape.params.get(parameter.name, ""))
            pieces.append((parameter, self.written(parameter, name)))
            if parameter.type == THEN and parameter.name not in given and not missing:
                continue
            row = f"- {name}: {self.described(parameter, described)}"
            rows.append(row + (" Not in this version." if missing else ""))
        line = f"({' '.join([head, *grouped(pieces, shape.form.checks)])})"
        lines = [f"Form{'' if len(entry.forms) == 1 else f' {number}'}: `{line}`"]
        if text:
            lines[0] += f" {text}"
        if rows and not more.get("idle"):
            lines += ["", *dict.fromkeys(rows)]
        return lines

    def literal(self, parameter):
        """The only word that can be written for an argument, if there is one."""
        words = self.language.words(parameter.type) if self.language.is_words(parameter.type) else []
        return words[0] if len(words) == 1 else None

    def written(self, parameter, name):
        """An argument as it stands in a form."""
        text = self.literal(parameter) or f"<{name}>"
        if parameter.type == THEN:
            text = "(then ...)"
        text = "{" * parameter.depth + text + " ..}" * parameter.depth
        return f"{parameter.name}:{text}" if parameter.labelled else text

    def described(self, parameter, text):
        """The type, meaning and default of an argument."""
        text, usual = default(text)
        type_ = self.type(parameter)
        if parameter.type == SITE_TYPE:
            text = "" if re.match(r"The (graph element )?type\b", text) else text
            if not usual or BOARD_DEFAULT.fullmatch(usual):
                usual = "that of the board" if parameter.optional else ""
        parts = [f"{type_}."]
        if text:
            parts.append(sentence(text))
        if usual:
            parts.append(f"Default: {usual}.")
        return " ".join(parts)

    def type(self, parameter):
        """What the reference calls the type of an argument."""
        name = parameter.type
        cls = self.language.table.classes.get(name)
        if name in LITERALS:
            text = LITERALS[name]
        elif name in KINDS:
            text = KINDS[name]
        elif self.language.is_words(name):
            listed = self.language.words(name)
            text = " | ".join(listed) if len(listed) <= FEW else f"{cls.short} word"
        elif name in self.token:
            text = f"({self.token[name]} ...)"
        else:
            text = {"game.util.directions.DirectionFacing": "compass direction"}[name]
        if not parameter.depth:
            return text
        text = {"text": "texts", "sites": "sets of sites", "rule for every move": "rules for every move"}.get(text, text)
        text = re.sub(r"(number|size|shape|condition|rule|decimal|word)$", r"\1s", text)
        text = re.sub(r"^list of", "lists of", text)
        return ("list of " if parameter.depth == 1 else "list of lists of ") + text


def grouped(pieces, checks):
    """The arguments of a form, with brackets around what may be left out and bars between
    alternatives."""
    exact = [detail.split(",") for kind, detail in checks if kind == "exactly-one"]
    result, group = [], []

    def close():
        if not group:
            return
        must = any(group[0][0].name in names for names in exact)
        optional = all(p.optional for p, _ in group) and not must
        text = " | ".join(dict.fromkeys(text for _, text in group))
        result.append(f"[{text}]" if optional else text)
        group.clear()

    for parameter, text in pieces:
        together = group and parameter.groups and parameter.groups == group[-1][0].groups
        if not together or "d" in parameter.groups:
            close()
        group.append((parameter, text))
    close()
    return result


def used(count, chosen, games):
    """How many games use something, and some to read."""
    total = count + chosen
    text = f"Games: {total}" + (f" ({chosen} only with an option)" if chosen else "")
    return text + (f", such as {', '.join(games)}." if games else ".")


def indented(text):
    return "\n".join("    " + line for line in text.strip().splitlines())


def sentence(text):
    """A text that starts with a capital and ends with a full stop."""
    text = text.strip()
    if not text:
        return ""
    text = text[0].upper() + text[1:] if not re.match(r"\w+:|\(", text) else text
    return text if text[-1] in ".!?:" else text + "."


class Briefs:
    """What the index says about names, a line for each or for several in quotes."""

    def __init__(self, text):
        self.lines = {}
        for line in text.splitlines():
            if not line.startswith("# "):
                name, brief = line.rsplit(": ", 1)
                if name in self.lines:
                    raise ValueError(f"briefs.txt has {name} twice")
                self.lines[name] = brief
        self.used = set()

    def __call__(self, name, text):
        self.used.add(name)
        found = self.lines.get(name) or short(text)
        return found if found[1:2].isupper() else found[:1].lower() + found[1:]

    def several(self, names):
        """The lines about ready-made definitions, each of which has to be named once."""
        found = {line: re.findall(r'"([^"]+)"', line) for line in self.lines if line.startswith('"')}
        found = {line: words for line, words in found.items() if set(words) & set(names)}
        named = sorted(word for words in found.values() for word in words)
        if named != sorted(names):
            raise ValueError(f"briefs.txt is wrong about {sorted(set(named) ^ set(names))}")
        self.used |= set(found)
        return [f"- {line}: {self.lines[line]}" for line in found]

    def finish(self):
        unknown = set(self.lines) - self.used
        if unknown:
            raise ValueError(f"briefs.txt has lines about nothing: {sorted(unknown)}")


def short(text, most=11):
    """The first sentence of a text, or its start."""
    first = re.split(r"(?<=[.;:]) ", text)[0].rstrip(".;:")
    parts = first.split()
    return " ".join(parts[:most]) + ("" if len(parts) <= most else " ...")
