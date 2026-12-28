"""Shipped games with a few things changed by chance: words, numbers, boards, and rules from other games.

The changes are made to the call trees of Java, so that what is put in a place has a type that fits there.
"""

import collections
import functools
import os
import pathlib
import re

from language import BOOLS, FLOATS, INTS, TEXT, Call, Language, Word
from words import BOARDS

__all__ = ["STYLES", "write"]

STYLES = ("one", "few", "many", "grown", "boards", "rare", "damaged", "words", "flags")

REPO = pathlib.Path(__file__).resolve().parents[3]
ORACLE = pathlib.Path(os.environ.get("ORACLE", REPO / "target/oracle"))

# Kinds of change and how often each is made.
CHANGES = {
    "one": (1, 1, "word word number number text graft graft graft drop add join list swap board"),
    "few": (2, 4, "word word number number text graft graft graft drop add add join join list swap board"),
    "many": (6, 12, "word word number text graft graft drop add add join join list swap grow board"),
    "grown": (1, 3, "grow grow grow add"),
    "boards": (1, 2, "board board number word graft"),
    "rare": (1, 3, "rare rare rare rare word number"),
    "damaged": (0, 1, "graft"),
    "words": (0, 1, "graft"),
}

BOOL = "game.functions.booleans.BooleanFunction"
INT = "game.functions.ints.IntFunction"
REGION = "game.functions.region.RegionFunction"
MOVES = "game.rules.play.moves.Moves"
GRAPH = "game.functions.graph.GraphFunction"
ROLE = "game.types.play.RoleType"

# The names that equipment and phases give, by the kind of thing they name.
NAMING = {
    "game.equipment.component.Piece": "piece",
    "game.equipment.component.Die": "piece",
    "game.equipment.component.tile.Tile": "piece",
    "game.equipment.component.tile.Domino": "piece",
    "game.equipment.other.Regions": "region",
    "game.equipment.container.board.Track": "track",
    "game.equipment.other.Map": "map",
    "game.rules.phase.Phase": "phase",
}

# Constructs of single number puzzles, which are of no use elsewhere.
PUZZLE = "deductionPuzzle"
# Constructs that hold the whole game, or all of its equipment or rules.
WHOLE = ("game.Game", "game.equipment.Equipment", "game.rules.Rules")
# Never grown: other games by name, and boards, which have a change of their own.
NOT_GROWN = ("game.match", "game.functions.graph", "game.Game", "game.util.graph")


@functools.cache
def language():
    return Language()


@functools.cache
def shipped():
    """The shipped games by category, each with how long Java needs for it."""
    games = collections.defaultdict(list)
    for line in (ORACLE / "games.tsv").open():
        name, _, compiling, flags, _, _, replaying, *_ = line.split("\t")
        replay = re.search(r"\d+", replaying)
        if flags != "match" and replay:
            cost = int(compiling) + int(replay.group())
            games["/".join(name.split("/")[:-1][:2])].append((name, 1 / (300 + cost)))
    return games


@functools.cache
def left_out():
    """Constructs that no shipped game uses."""
    lines = (ORACLE / "language-scope.tsv").read_text().splitlines()
    return {line.split("\t")[0] for line in lines if line.split("\t")[2] == "unused"}


@functools.cache
def users():
    """The shipped games that use each construct, told apart by the first word in it."""
    found = collections.defaultdict(list)
    for games in shipped().values():
        for name, _ in games:
            for construct in set(re.findall(r"\(([\w.$]+)(?: ([\w.$]+))?", tree_text(name))):
                if not construct[0].startswith("game.functions.graph") and construct[0] not in WHOLE:
                    found[construct].append(name)
    return found


@functools.cache
def tree_text(name):
    with (ORACLE / "calls" / f"{name}.txt").open() as file:
        return file.readline().strip()


def write(w, name):
    """The text of a game."""
    if w.style == "flags":
        return flagged(w.chance)
    least, most, kinds = CHANGES[w.style]
    mutant = Mutant.of_shipped(w.chance)
    for _ in range(w.chance.randint(least, most)):
        mutant.change(kinds.split())
    text = language().write(mutant.tree)
    if w.style == "damaged":
        text = damaged(w.chance, text)
    if w.style == "words":
        text = with_other_words(w.chance, text)
    return f"// {mutant.name}: {'; '.join(mutant.done)}\n{text}\n"


def damaged(chance, text):
    """The text with something wrong in it."""
    at = chance.randrange(len(text))
    brackets = [m.start() for m in re.finditer(r"[(){}]", text)]
    bracket = chance.choice(brackets)
    piece = text[at : at + chance.randint(1, 80)]
    odd = chance.choice(
        ["\N{GRINNING FACE}", "\N{NO-BREAK SPACE}", "\N{ZERO WIDTH SPACE}", "\N{LEFT DOUBLE QUOTATION MARK}", "\\", "\0",
         "\N{BOM}", "\r", "//", '"', "<", ">", "#", "[", "|", ";", ":", "e\N{COMBINING ACUTE ACCENT}", "()", "{}", "\t"]
    )  # fmt: skip
    return chance.choice(
        [
            lambda: text[:at],
            lambda: text[at:],
            lambda: text[:bracket] + text[bracket + 1 :],
            lambda: text[:bracket] + chance.choice("(){}") + text[bracket + 1 :],
            lambda: text[:at] + chance.choice("(){}") + text[at:],
            lambda: text[:at] + odd + text[at:],
            lambda: text[:at] + odd + text[at:],
            lambda: text[:at] + piece + text[at:],
            lambda: text[:at] + text[at + len(piece) :],
            lambda: re.sub(r"\b\d+\b", chance.choice(["99999999999", "-0", "1e9", "2147483648", "007", "1.5"]), text, count=1),
        ]
    )()


def with_other_words(chance, text):
    """The text with some words that do not fit where they are."""
    tokens = re.split(r"([\s(){}]+)", text)
    words = [i for i, token in enumerate(tokens) if token and not re.match(r"[\s(){}]", token)]
    for _ in range(chance.choice([1, 1, 2, 3])):
        at, other = chance.choice(words), chance.choice(words)
        new = chance.choice([tokens[other], tokens[other], tokens[other], "", "0.5", '"Pawn"', "true", "-1", "P1", "if:"])
        tokens[at] = new
    return "".join(tokens)


def names_in(tree):
    """The names that a game gives to its things, by kind."""
    found = collections.defaultdict(list)
    for place in language().places(tree):
        value = place.holder[place.index]
        if isinstance(value, Call) and value.form.class_name in NAMING:
            label = value.args[0]
            if isinstance(label, str):
                found[NAMING[value.form.class_name]].append(label)
    return found


def copy(value):
    if isinstance(value, Call):
        return Call(value.form, [copy(arg) for arg in value.args])
    return [copy(item) for item in value] if isinstance(value, list) else value


ADD = "(move Add (to (sites Empty)))"
END = "(end (if (no Moves Next) (result Next Loss)))"
# The rules of a small game with a hole for a construct of each type.
HOLES = {
    MOVES: f"(play (or {ADD} HOLE)) {END}",
    BOOL: f"(play (if HOLE {ADD})) {END}",
    INT: f"(play (if (= 1 HOLE) {ADD})) {END}",
    REGION: f"(play (if (= 1 (count Sites in:HOLE)) {ADD})) {END}",
    "game.functions.intArray.IntArrayFunction": f"(play (if (= 1 (size Array HOLE)) {ADD})) {END}",
    "game.util.directions.Direction": f"(play (forEach Piece (move Step HOLE (to if:(is Empty (to)))))) {END}",
    "game.functions.range.RangeFunction": f"(play (forEach Piece (move Slide (between HOLE if:(is Empty (between)))))) {END}",
    "game.functions.floats.FloatFunction": f"(play (if (= 1 (toInt HOLE)) {ADD})) {END}",
    "game.rules.start.StartRule": f"(start {{ HOLE }}) (play {ADD}) {END}",
    "game.rules.meta.MetaRule": f"(meta HOLE) (play {ADD}) {END}",
    "game.rules.end.EndRule": f"(play {ADD}) (end {{ HOLE (if (no Moves Next) (result Next Loss)) }})",
}
# Moves that need something of a game.
EFFECTS = ["(addScore P1 (state at:0))", "(set State at:0 1)", "(set Value at:0 (level))", "(set Pending)",
           "(set Hidden at:0 to:P1)", "(moveAgain)", "(remove 0 at:EndOfTurn)", "(set Count at:0 2)",
           "(roll)", '(remember Value "x" 1)', "(swap Players P1 P2)"]  # fmt: skip
# Values that need something of a game, by type.
NEEDY = {
    MOVES: EFFECTS,
    f"{MOVES.rsplit('.', 1)[0]}.nonDecision.NonDecision": EFFECTS,
    INT: ["(state at:0)", "(value Piece at:0)", '(var "x")', "(count at:0)", "(rotation at:0)", "(size Stack at:0)",
          "(score P1)", "(amount P1)", "(count Pips)", "(value Random (range 0 1))", "(value Pending)", "(level)",
          "(count Steps Orthogonal 0 1)", "(topLevel at:0)", "(count Stack in:(sites Board))", "(layer of:0)",
          "(who Edge at:0)", "(what Vertex at:0)", "(what Cell at:0)", "(handSite P1)", "(count Edges)"],
    BOOL: ["(is Decided)", "(is Visited 0)", "(is Repeat)", "(is Cycle)", "(is Hidden at:0 to:P1)", "(all DiceEqual)",
           "(= 0 (state at:0))", "(all Passed)", "(is Empty Edge 0)", "(is Pending)", "(is Occupied Vertex 0)"],
    REGION: ["(sites Pending)", "(sites ToClear)", "(sites Random)", "(sites LineOfPlay)", "(sites Hidden to:P1)",
             "(sites {(state at:0)})", "(sites Empty Edge)", "(sites Board Vertex)", "(sites Empty Cell)"],
    "game.util.directions.Direction": ["(directions Random Orthogonal num:1)", "(directions Vertex from:(state at:0) to:1)"],
}  # fmt: skip


# How a value `a` is joined to another one of its type, `b`, and to a condition `c`.
JOINS = {
    BOOL: ["(and {a} {b})", "(or {a} {b})", "(not {a})", "(and {b} {a})", "(or {{{a} {b} {b}}})",
           "(if {b} {a})", "(= {a} {b})", "(!= {a} {b})"],
    INT: ["(+ {a} {b})", "(- {a} {b})", "(* {a} {b})", "(% {a} {b})", "(/ {a} {b})", "(max {a} {b})",
          "(min {a} {b})", "(abs {a})", "(if {c} {a} {b})", "(+ {a} 1)", "(- {a} 1)", "(^ {a} 2)"],
    REGION: ["(union {a} {b})", "(intersection {a} {b})", "(difference {a} {b})", "(if {c} {a} {b})",
             "(expand {a})", "(union {{{a} {b} {b}}})", "(difference {b} {a})",
             "(sites {{(max (array {a}))}})", "(forEach {a} if:{c})"],
    MOVES: ["(or {a} {b})", "(and {a} {b})", "(if {c} {a} {b})", "(if {c} {a})", "(seq {{{a} {b}}})",
            "(append {a})", "(priority {{{a} {b}}})", "(max Moves {a})", "(max Captures {a})",
            "(do {b} next:{a})", "(do {a} ifAfterwards:{c})", "(or {b} {a})", "(allCombinations {a} {b})",
            "(firstMoveOnTrack {a})", "(max Distance {a})", "(forEach Player {a})",
            "(forEach Value min:1 max:2 {a})"],
}  # fmt: skip
ON_TRACK = ("(max Distance", "(firstMoveOnTrack")


def flagged(chance):
    """A small game with one construct that holds something with needs of its own, to compare the flags."""
    mutant = Mutant(chance, "Flags", None)
    for _ in range(1000):
        wanted = chance.choice(list(HOLES))
        found = [form for c in language().buildable(wanted) if mutant._is_useful(c) for form in language().forms[c]]
        call = mutant._filled(chance.choice(found), 1) if found else None
        places = [p for p in language().places(call) if p.depth == 0 and p.type in NEEDY] if call else []
        if places:
            break
    place = chance.choice(places)
    if chance.random() < 0.8:
        place.holder[place.index] = Raw(chance.choice(NEEDY[place.type]))
    board = chance.choice(["(square 3)", "(square 3)", "(square 3) use:Vertex", "(square 3) use:Edge"])
    rules = HOLES[wanted].replace("HOLE", language().write(call))
    return f"""(game "Flags" (players 2) (equipment {{ (board {board}) (piece "Disc" Each) (regions "Home" P1 (sites {{0 1}})) }})
 (rules {rules}))
"""


class Mutant:
    """A game that is being changed."""

    def __init__(self, chance, name, tree):
        self.chance = chance
        self.name = name
        self.tree = tree
        self.names = names_in(tree) if tree else {}
        self.is_puzzle = "puzzle/deduction" in self.name
        self.done = []

    @classmethod
    def of_shipped(cls, chance, among=None):
        """A shipped game, small ones more often and every category represented."""
        games = shipped()
        if among:
            games = {"": [game for category in games.values() for game in category if game[0] in among]}
        categories = sorted(games)
        category = chance.choices(categories, [len(games[c]) ** 0.5 for c in categories])[0]
        names, weights = zip(*games[category])
        name = chance.choices(names, weights)[0]
        return cls(chance, name, language().read(tree_text(name)))

    def change(self, kinds):
        """Makes one change. Kinds that find nothing to change are tried again as another one."""
        for _ in range(20):
            kind = self.chance.choice(kinds)
            note = getattr(self, f"_{kind}")()
            if note:
                self.done.append(f"{kind} {note}"[:100].replace("\n", " "))
                return

    def _place(self, wanted):
        """A place whose value passes a test. Rules are chosen more often than equipment."""
        places = [p for p in language().places(self.tree) if p.owner is not self.tree and wanted(p)]
        if not places:
            return None
        return self.chance.choice(places)

    def _put(self, place, value):
        old = place.holder[place.index]
        place.holder[place.index] = value
        return f"{self._brief(old)} -> {self._brief(value)}"

    @staticmethod
    def _brief(value):
        text = "nothing" if value is None else language().write(value)
        return re.sub(r"\s+", " ", text)[:40]

    # The kinds of change. Each gives a short note, or nothing if there was nothing to change.

    def _word(self):
        """Another word of the same type."""
        def is_word(p):
            value = p.holder[p.index]
            return isinstance(value, Word) and len(language().words.get(value.class_name, ())) > 1

        place = self._place(is_word)
        if not place:
            return None
        old = place.holder[place.index]
        same_kind = language().words[old.class_name]
        return self._put(place, self.chance.choice(same_kind if self.chance.random() < 0.7
                                                   else language().choices(place.type)))  # fmt: skip

    def _number(self):
        place = self._place(
            lambda p: isinstance(p.holder[p.index], Word)
            and p.holder[p.index].class_name in INTS + FLOATS + BOOLS
        )
        if not place:
            return None
        old = place.holder[place.index]
        if old.class_name in BOOLS:
            return self._put(place, Word("false" if old.text == "true" else "true", old.class_name))
        value = float(old.text) if re.match(r"-?[\d.]+$", old.text) else 0
        near = value + self.chance.choice([-2, -1, -1, 1, 1, 2])
        text = self.chance.choice([f"{near:g}", f"{near:g}", self._int(place.type).text])
        return self._put(place, Word(text, old.class_name))

    def _text(self):
        place = self._place(lambda p: isinstance(p.holder[p.index], str))
        if not place:
            return None
        everything = [name for names in self.names.values() for name in names] + ["Hand", "Board"]
        name = self.chance.choice(everything) + self.chance.choice(["", "", "", "1", "2", "0"])
        return self._put(place, name)

    def _graft(self):
        """A value from another game, or from another place of this one."""
        place = self._place(lambda p: isinstance(p.holder[p.index], Call))
        return place and self._put_new(place, self._donated(place))

    def _put_new(self, place, value):
        return None if value is None else self._put(place, value)

    def _donated(self, place, same_parameter=False):
        """A value for this place from one of a few games."""
        for _ in range(6):
            donor = Mutant.of_shipped(self.chance) if self.chance.random() < 0.9 else self
            found = [
                p.holder[p.index]
                for p in language().places(donor.tree)
                if p.depth == place.depth and self._fills(p.holder[p.index], place)
                and (not same_parameter or p.owner.form is place.owner.form and p.type == place.type)
            ]  # fmt: skip
            if found:
                return self._renamed(copy(self.chance.choice(found)), donor.names)
        return None

    @staticmethod
    def _fills(value, place):
        return value is not None and language().accepts(value, place.type, place.depth)

    def _renamed(self, value, names):
        """Replaces the names that the other game gave to its things with names of this game."""
        if isinstance(value, Call):
            value.args = [self._renamed(arg, names) for arg in value.args]
        elif isinstance(value, list):
            return [self._renamed(item, names) for item in value]
        elif isinstance(value, str):
            stem = value.rstrip("0123456789")
            for kind, known in names.items():
                if stem in known or value in known:
                    if self.names[kind]:
                        return self.chance.choice(self.names[kind]) + ("" if value in known else value[len(stem):])
        return value

    def _drop(self):
        """Leaves out something that may be left out."""
        def droppable(p):
            return p.holder[p.index] is not None and set(p.flags) & set("oab")

        place = self._place(droppable)
        return place and self._put(place, None)

    def _add(self):
        """Adds something that had been left out."""
        place = self._place(lambda p: p.holder[p.index] is None)
        if not place:
            return None
        value = self._donated(place, same_parameter=True) if self.chance.random() < 0.6 else None
        if value is None:
            value = self._grown(place.type, place.depth, 2)
        return None if value is None else f"{place.owner.form.class_name.rsplit('.')[-1]} {self._put(place, value)}"

    def _join(self):
        """Joins a value to another one of the same type."""
        place = self._place(lambda p: p.depth == 0 and p.type in JOINS and p.holder[p.index] is not None)
        return place and self._joined(place, self.chance.choice(self._joins(place)))

    def _joins(self, place):
        """What can join a value to another one. Without tracks, the rules of Java that need one keep a forced
        pass for good, so that the play would depend on earlier plays."""
        templates = JOINS[place.type]
        has_track = self.names.get("track")
        return templates if has_track else [template for template in templates if not template.startswith(ON_TRACK)]

    def _joined(self, place, template, other=None):
        """Puts a value where a template says, with `other` or something from another game as its `b`."""
        parts = {"a": place.holder[place.index]}
        if "{b}" in template:
            parts["b"] = other or self._donated(place)
        if "{c}" in template:
            parts["c"] = self._donated(place._replace(type=BOOL))
        if None in parts.values():
            return None
        text = template.format(**{key: language().write(value) for key, value in parts.items()})
        return self._put(place, Raw(text))

    def _rare(self):
        """A construct picked evenly among all of them, from a game that uses it."""
        class_name, word = self.chance.choice(sorted(users()))
        donor = Mutant.of_shipped(self.chance, users()[class_name, word])
        found = [
            value for value in (p.holder[p.index] for p in language().places(donor.tree))
            if isinstance(value, Call) and value.form.class_name == class_name
            and (not word or value.args and isinstance(value.args[0], Word) and word.startswith(value.args[0].class_name))
        ]  # fmt: skip
        if not found:
            return None
        value = self._renamed(copy(self.chance.choice(found)), donor.names)
        place = self._place(lambda p: self._fills(value, p))
        if place and place.depth == 0 and place.type in JOINS and place.holder[place.index] is not None:
            templates = [template for template in self._joins(place) if "{b}" in template]
            return self._joined(place, self.chance.choice(templates), value)
        return place and self._put(place, value)

    def _list(self):
        """Adds, takes away, repeats or moves an item of a list."""
        place = self._place(lambda p: isinstance(p.holder[p.index], list) and p.holder[p.index])
        if not place:
            return None
        items = place.holder[place.index]
        at = self.chance.randrange(len(items))
        what = self.chance.choice(["remove", "repeat", "move", "donate"])
        if what == "remove":
            items.pop(at)
        elif what == "repeat":
            items.insert(self.chance.randrange(len(items) + 1), copy(items[at]))
        elif what == "move":
            items.insert(self.chance.randrange(len(items)), items.pop(at))
        else:
            value = self._donated(place._replace(depth=place.depth - 1))
            if value is None:
                return None
            items.insert(at, value)
        return f"{what} in {place.owner.form.class_name.rsplit('.')[-1]}"

    def _swap(self):
        """Exchanges two values of the same type that are not inside each other."""
        first = self._place(lambda p: isinstance(p.holder[p.index], Call))
        if not first:
            return None
        inside = {id(p.holder) for p in language().places(first.holder[first.index])}
        same = [
            p for p in language().places(self.tree)
            if p.type == first.type and p.depth == first.depth and p.holder[p.index] is not None
            and p.owner is not self.tree and id(p.holder) not in inside
            and first.holder not in [q.holder for q in language().places(p.holder[p.index])]
        ]  # fmt: skip
        second = self.chance.choice(same) if same else first
        if second.holder is first.holder and second.index == first.index:
            return None
        values = first.holder[first.index], second.holder[second.index]
        first.holder[first.index], second.holder[second.index] = values[1], values[0]
        return f"{self._brief(values[0])} and {self._brief(values[1])}"

    def _board(self):
        """Another board, or one made from this board."""
        place = self._place(lambda p: p.type == GRAPH and p.depth == 0 and p.holder[p.index] is not None)
        if not place:
            return None
        old = language().write(place.holder[place.index])
        small = re.search(r"\(board (.*?)(?: use:\w+)?\)$", self.chance.choice(BOARDS)[0]).group(1)
        changed = self.chance.choice(
            ["(dual {})", "(rotate 90 {})", "(shift 1 2 {})", "(scale 2 {})", "(skew .5 {})", "(subdivide {})",
             "(trim {})", "(clip {} (poly {{{{0 0}} {{0 3}} {{3 3}} {{3 0}}}}))", "(merge {{ {} (shift 1 1 {}) }})",
             "(union {{ {} (shift 9 0 {}) }})", "(hole {} (poly {{{{1 1}} {{1 2}} {{2 2}} {{2 1}}}}))",
             "(keep {} (poly {{{{0 0}} {{0 4}} {{4 4}} {{4 0}}}}))", "(splitCrossings {})", "(makeFaces {})",
             "(intersect {} {})", "(remove {} cells:{{0}})", "(remove {} vertices:{{1}})", "(add {} edges:{{ {{0 2}} }})",
             "(renumber {})", "(complete {})"]  # fmt: skip
        )
        changed = changed.replace("{}", "\0").format().replace("\0", old)
        options = [changed, small, small, small, "(square 3)", "(square 5)", "(hex 2)", "(tri 3)", "(rectangle 2 5)"]
        value = Raw(self.chance.choice(options)) if self.chance.random() < 0.7 else self._donated(place)
        return self._put_new(place, value)

    def _grow(self):
        """Something made up from the language table."""
        place = self._place(lambda p: isinstance(p.holder[p.index], Call) and p.type != GRAPH)
        return place and self._put_new(place, self._grown(place.type, place.depth, self.chance.choice([1, 2, 3])))

    def _grown(self, wanted, depth, levels):
        """A random value of a type, or nothing if none can be made."""
        if depth > 0:
            items = [self._grown(wanted, depth - 1, levels) for _ in range(self.chance.choice([1, 2, 2, 3]))]
            return items if None not in items else None
        if wanted in INTS or wanted == INT and self.chance.random() < 0.4:
            return self._int(wanted)
        if wanted in BOOLS or wanted == BOOL and levels < 1:
            return Word(self.chance.choice(["true", "false"]), "boolean")
        if wanted in FLOATS or wanted.endswith("FloatFunction"):
            return Word(self.chance.choice(["0.5", "1", "2", "90", "0"]), "float")
        if wanted == TEXT:
            known = [name for names in self.names.values() for name in names]
            known = ["Disc", "Home", "x"] if self.name == "Flags" else known
            return self.chance.choice(known or ["Pawn"]) + self.chance.choice(["", "", "1", "2"])
        words = language().choices(wanted)
        classes = [c for c in language().buildable(wanted) if self._is_useful(c)]
        if words and (not classes or self.chance.random() < 0.8):
            return self.chance.choice(words)
        for _ in range(8):
            forms = [form for c in classes for form in language().forms[c]]
            if levels < 1:
                forms = [f for f in forms if not any(self._is_big(p) for p in f.parameters)]
            if not forms:
                return Word("0", "int") if wanted == INT else None
            call = self._filled(self.chance.choice(forms), levels - 1)
            if call:
                return call
        return None

    @staticmethod
    def _is_big(parameter):
        """Whether a parameter has to be given and is itself a construct."""
        return not parameter.flags.strip("n") and (
            parameter.type in (REGION, MOVES) or parameter.depth > 0 or parameter.type.endswith("Function")
            and parameter.type not in (BOOL, INT)
        )  # fmt: skip

    def _is_useful(self, class_name):
        if class_name.startswith(NOT_GROWN) or class_name in left_out():
            return False
        return self.is_puzzle or PUZZLE not in class_name

    def _filled(self, form, levels):
        """A construct with random values for its parameters."""
        given = [not p.flags.strip("n") or self.chance.random() < 0.3 for p in form.parameters]
        for kind, names in form.limits:
            members = [i for i, p in enumerate(form.parameters) if p.name in names and set(p.flags) & set("ab")]
            chosen = [i for i in members if given[i]]
            if kind != "at-least-one" and len(chosen) > 1 or kind != "at-most-one" and not chosen:
                kept = self.chance.choice(members) if members else None
                for i in members:
                    given[i] = i == kept
        args = [self._grown(p.type, p.depth, levels) if g else None for p, g in zip(form.parameters, given)]
        missing = [g and arg is None for g, arg in zip(given, args)]
        return None if any(missing) else Call(form, args)

    def _int(self, wanted):
        if wanted in ("java.lang.Integer", "int"):
            return Word(self.chance.choice(["0", "1", "1", "2", "2", "3", "4", "5", "7"]), "int")
        some = ["0", "1", "1", "2", "2", "3", "4", "5", "7", "10", "20", "-1", "Off", "End", "Infinity"]
        return Word(self.chance.choice(some), "game.functions.ints.IntConstant")


class Raw(Word):
    """Text that is not looked into any further."""

    def __init__(self, text):
        super().__init__(text, "")
