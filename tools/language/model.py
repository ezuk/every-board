"""The rules of the language as entries of the reference."""
import dataclasses
import json
import re

from table import ROOT, Table

HERE = ROOT / "tools/language"

# What the reference calls the types that an argument can have, and what an example of one is
# tried as.
KINDS = {
    "game.functions.booleans.BooleanFunction": "condition",
    "game.functions.ints.IntFunction": "number",
    "game.functions.dim.DimFunction": "size",
    "game.functions.floats.FloatFunction": "decimal number",
    "game.functions.region.RegionFunction": "sites",
    "game.functions.intArray.IntArrayFunction": "list of numbers",
    "game.functions.range.RangeFunction": "range",
    "game.functions.graph.GraphFunction": "board shape",
    "game.util.directions.Direction": "directions",
    "game.functions.directions.DirectionsFunction": "directions",
    "game.rules.play.moves.nonDecision.NonDecision": "effect",
    "game.rules.play.moves.nonDecision.effect.Effect": "effect",
    "game.rules.play.moves.Moves": "moves",
    "game.equipment.container.board.Board": "board",
    "game.equipment.Item": "equipment",
    "game.rules.start.StartRule": "start rule",
    "game.rules.end.EndRule": "end rule",
    "game.rules.end.Result": "result",
    "game.rules.meta.MetaRule": "rule for every move",
    "game.rules.phase.NextPhase": "next phase",
    "game.rules.phase.Phase": "phase",
    "game.players.Players": "players",
    "game.mode.Mode": "mode",
    "game.rules.Rules": "rules",
    "metadata.graphics.GraphicsItem": "graphics",
    "metadata.info.InfoItem": "information",
    "game.Game": "game",
    "game.util.graph.GraphElement": "part of a board",
}
# Rules that only one other rule takes, with the name of the frame for their examples.
PARTS = {
    "game.equipment.Equipment": "all equipment",
    "game.equipment.component.tile.Path": "path",
    "game.equipment.container.board.Track": "track",
    "game.match.Games": "games",
    "game.match.Subgame": "subgame",
    "game.players.Player": "player",
    "game.rules.end.End": "end",
    "game.rules.meta.Meta": "meta",
    "game.rules.play.Play": "play",
    "game.rules.play.moves.nonDecision.effect.Then": "then",
    "game.rules.play.moves.nonDecision.effect.Apply": "apply",
    "game.rules.start.Start": "start",
    "game.util.end.Payoff": "payoff",
    "game.util.end.Score": "score",
    "game.util.equipment.Card": "card",
    "game.util.equipment.Hint": "hint",
    "game.util.equipment.Values": "values",
    "game.util.graph.Poly": "polygon",
    "game.util.math.Count": "piece to place",
    "game.util.math.Pair": "pair",
    "game.util.moves.Between": "between",
    "game.util.moves.Flips": "flips",
    "game.util.moves.From": "from",
    "game.util.moves.Piece": "piece for a move",
    "game.util.moves.Player": "player for a move",
    "game.util.moves.To": "to",
    "metadata.Metadata": "metadata",
    "metadata.graphics.Graphics": "all graphics",
    "metadata.info.Info": "all information",
}
LITERALS = {
    "java.lang.String": "text",
    "java.lang.Boolean": "true or false",
    "boolean": "true or false",
    "java.lang.Integer": "whole number",
    "int": "whole number",
    "java.lang.Float": "written decimal",
    "float": "written decimal",
}
# Groups that are one entry with a list of words.
TOGETHER = (
    "metadata.graphics.util.colour.UserColourType",
    "game.functions.intArray.players.PlayersTeamType",
    "game.functions.graph.generators.basis.tiling.TilingType",
)
# Words at the start of a form that can be left out.
OPTIONAL = ("game.functions.ints.count.CountSiteType",)
OUTSIDE = ("metadata.ai.", "metadata.recon.")
# Words that are always numbers, whatever set they are in.
NUMBERS = ("Off", "End", "Undefined", "Infinity")
# A word for boards without an outline, which no rule can make a board of.
SHAPELESS = "NoShape"
SIGNS = {
    "Equals": "=", "NotEqual": "!=", "Lt": "<", "Le": "<=", "Gt": ">", "Ge": ">=",
    "Add": "+", "Sub": "-", "Mul": "*", "Div": "/", "Pow": "^", "Mod": "%",
}  # fmt: skip


@dataclasses.dataclass
class Entry:
    """One rule: what an opening bracket and its first words can be."""

    cls: object
    word: str  # The word that says which rule of a group it is, or nothing.
    forms: list
    name: str = ""  # As an author writes it, such as `is Line`.
    title: str = ""  # The name, with the kind where several rules share it.
    kind: str = ""
    text: str = ""
    remarks: str = ""
    count: int = 0  # Games that use it by default.
    chosen: int = 0  # Games that use it only with an option or ruleset.
    games: list = dataclasses.field(default_factory=list)

    @property
    def key(self):
        return f"{self.cls.name} {self.word}".strip()


@dataclasses.dataclass
class Shape:
    """One form of an entry with the comments about it."""

    form: object
    text: str
    params: dict
    examples: list


class Language:
    """Everything the reference knows about the rules."""

    def __init__(self):
        self.table = Table()
        self.java = json.loads((HERE / "java-comments.json").read_text())
        self._read_usage()
        self.reachable = self._reachable()
        self.entries = self._entries()
        self._name()

    def _read_usage(self):
        """How many games use each part, by class, word, form and argument."""
        self.usage, self.examples = {}, {}
        for line in (HERE / "usage.tsv").read_text().splitlines():
            cls, word, form, argument, count, chosen, games = line.split("\t")
            self.usage[cls, word, form, argument] = int(count), int(chosen)
            if games:
                self.examples[cls, word] = games.split("|")

    def fillers(self, type_):
        """The classes that can be written where `type_` is wanted."""
        named = {c for classes in self.table.symbols.values() for c in classes}
        for cls in self.table.classes.values():
            if type_ in cls.fills and cls.name in named and "hidden" not in cls.flags:
                yield cls

    def _reachable(self):
        """Every class that can occur in a game or its metadata."""
        found, wanted = set(), ["game.Game", "metadata.Metadata"]
        while wanted:
            type_ = wanted.pop()
            if type_ in found or type_.startswith(OUTSIDE):
                continue
            found.add(type_)
            for cls in self.fillers(type_):
                if cls.name != type_:
                    wanted.append(cls.name)
            cls = self.table.classes.get(type_)
            if cls and "abstract" not in cls.flags:
                for form in cls.forms:
                    if not form.hidden:
                        wanted.extend(p.type for p in form.parameters)
        return found

    def can_be_written(self, parameter):
        """Whether an author can give an argument at all."""
        name = parameter.type
        if name in LITERALS or name in KINDS or self.is_words(name):
            return True
        return not name.startswith(OUTSIDE) and any(self.fillers(name))

    def is_words(self, name):
        cls = self.table.classes.get(name)
        return cls is not None and "enum" in cls.flags

    def selector(self, form):
        """The argument that says which rule of a group a form is for."""
        first = form.parameters[0] if form.parameters else None
        general = ("game.types.", "game.util.")
        if first and first.type in OPTIONAL:
            return first
        if first and not first.optional and not first.labelled and self.is_words(first.type):
            if not first.depth and not first.type.startswith(general) and first.type not in TOGETHER:
                return first
        return None

    def _entries(self):
        entries = []
        named = {c for classes in self.table.symbols.values() for c in classes}
        for name, cls in self.table.classes.items():
            if name not in self.reachable or name not in named or not cls.forms:
                continue
            if cls.flags & {"hidden", "abstract", "enum"}:
                continue
            by_word = {}
            for form in cls.forms:
                if form.hidden or any(kind == "never" for kind, _ in form.checks):
                    continue
                selector = self.selector(form)
                words = self.words(selector.type) if selector else [""]
                if selector and selector.optional:
                    words = ["", *words]
                for word in words:
                    by_word.setdefault(word, []).append(form)
            counted = {"": "*"} if set(by_word) == {""} else {}
            entries += [
                self._entry(cls, word, forms, counted.get(word, word)) for word, forms in by_word.items()
            ]
        return entries

    def words(self, name):
        """The words of a set in the order of the source, as authors write them."""
        written = self.table.words.get(name, set())
        listed = [self.table.spelling.get(f"{name}.{w}", w) for w in self.java[name]["words"]]
        words = [w for w in listed if w in written] + sorted(written - set(listed))
        return [word for word in words if word not in NUMBERS and word != SHAPELESS]

    def _entry(self, cls, word, forms, counted):
        java = self.java[cls.name]
        entry = Entry(cls, word, [])
        for form in forms:
            java_form = java["forms"][form.index]
            params = {n[:1].lower() + n[1:]: t for n, t in reversed(java_form.get("params", []))}
            examples = [
                text
                for text in java_form.get("examples", [])
                if not word or re.match(rf"\(\S+ {re.escape(word)}\b", text)
            ]
            entry.forms.append(Shape(form, java_form.get("text", ""), params, examples))
        own = self._own(cls, word)
        entry.text = own.get("text") or java.get("text", "")
        entry.remarks = own.get("remarks") or ("" if word else java.get("remarks", ""))
        entry.count, entry.chosen = self.usage.get((cls.name, counted, "", ""), (0, 0))
        entry.games = self.examples.get((cls.name, counted), [])
        entry.kind = self.kind(cls)
        return entry

    def _own(self, cls, word):
        """The comments of the hidden class that does the work of one word."""
        package, _, short = cls.name.rpartition(".")
        if word:
            for name in self.java:
                if name.startswith(package + ".") and name.endswith(f".{short}{word}"):
                    return self.java[name]
        return {}

    def kind(self, cls):
        """What a rule gives, which says where it can be written."""
        if cls.name in PARTS:
            return PARTS[cls.name]
        if ".deductionPuzzle." in cls.name:
            return "start rule of a puzzle" if ".start." in cls.name else "rule of a puzzle"
        for type_, kind in KINDS.items():
            if type_ in cls.fills:
                return kind
        raise KeyError(f"no kind for {cls.name}")

    def _name(self):
        """Gives every entry its name, and tells those apart that share one."""
        tokens = {}
        for symbol, classes in self.table.symbols.items():
            for cls in classes:
                if symbol[0].isalpha():
                    tokens[cls] = symbol[:1].lower() + symbol[1:]
        signs = {c for s, classes in self.table.symbols.items() if not s[0].isalpha() for c in classes}
        by_name = {}
        for entry in self.entries:
            name = tokens[entry.cls.name]
            if entry.cls.name in signs and ".math." in entry.cls.name:
                name = SIGNS[entry.cls.short]
            entry.name = f"{name} {entry.word}".strip()
            by_name.setdefault(entry.name, []).append(entry)
        for name, entries in by_name.items():
            for entry in entries:
                entry.title = name if len(entries) == 1 else f"{name} ({entry.kind})"

    def used(self, entry, shape, argument=None):
        """How many games use a form of an entry or one of its arguments."""
        place = "" if argument is None else str(argument)
        key = entry.cls.name, entry.word, str(shape.form.index), place
        return sum(self.usage.get(key, (0, 0)))


def default(text):
    """Splits a description into what it says and the default that Java gives in brackets."""
    match = re.fullmatch(r"(.*?)\s*\[([^\[\]]*(?:\[[^\]]*\][^\[\]]*)*)\]\.?", text)
    return (match.group(1), match.group(2).strip().rstrip(".")) if match else (text, "")
