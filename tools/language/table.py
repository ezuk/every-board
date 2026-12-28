"""Reads crates/ludii-core/data/language.txt, the language as the engine sees it."""
import dataclasses
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
TABLE = ROOT / "crates/ludii-core/data/language.txt"


@dataclasses.dataclass
class Parameter:
    """One argument of a form."""

    name: str
    type: str
    depth: int  # How many lists it is nested in.
    labelled: bool
    optional: bool
    groups: str  # The letters of its groups of alternatives: a, b and d.


@dataclasses.dataclass
class Form:
    """One way to write a rule."""

    kind: str  # `construct` or `new`.
    hidden: bool
    parameters: list
    checks: list = dataclasses.field(default_factory=list)
    index: int = 0  # Its place among the forms of the class.


@dataclasses.dataclass
class Class:
    """A rule, a type or a set of words."""

    name: str
    flags: set
    fills: list
    forms: list = dataclasses.field(default_factory=list)

    @property
    def short(self):
        return self.name.rsplit(".", 1)[-1]


class Table:
    """The whole language."""

    def __init__(self, path=TABLE):
        self.classes, self.symbols, self.constants, self.words = {}, {}, {}, {}
        self.spelling = {}
        for line in path.read_text().splitlines():
            if not line or line.startswith("#"):
                continue
            kind, *fields = line.split("\t")
            getattr(self, "_" + kind)(*fields)

    def _constant(self, name, value):
        self.constants[name] = int(value)

    def _symbol(self, name, classes):
        self.symbols[name] = classes.split(",")

    def _terminal(self, _name, words):
        for word in words.split(","):
            owner, constant = word.rsplit(".", 1)
            self.words.setdefault(owner, set()).add(constant)

    def _tostring(self, word, text):
        self.spelling[word] = text

    def _class(self, name, flags, fills):
        self._last = Class(name, set(flags.split(",")) - {"-"}, fills.split(","))
        self.classes[name] = self._last

    def _exec(self, kind, hidden, parameters):
        listed = [] if parameters == "-" else [_parameter(p) for p in parameters.split("|")]
        form = Form(kind, hidden == "hidden", listed, index=len(self._last.forms))
        self._last.forms.append(form)

    def _check(self, kind, detail):
        self._last.forms[-1].checks.append((kind, detail))


def _parameter(text):
    name, type_, flags = text.split(";")
    depth = 0
    while type_.endswith("[]"):
        type_, depth = type_[:-2], depth + 1
    groups = "".join(letter for letter in "abd" if letter in flags)
    optional = any(letter in flags for letter in "oab")
    return Parameter(name, type_, depth, "n" in flags, optional, groups)
