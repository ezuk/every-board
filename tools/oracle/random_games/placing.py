"""Random ways of putting pieces down, taking them away, moving them and changing them.

Each game mixes a few decisions with effects that follow them. A variable tells where the rules think they are
after each effect, since Java does not always put that back.
"""

import re

import words

STYLES = (*words.STYLES, "mixed", "hidden", "large", "tiles", "track", "pieces", "dominoes")

# Boards with cells, on which pieces with a shape can lie.
CELLS = ["(board (square 5))", "(board (square 4))", "(board (hex 3))", "(board (rectangle 3 5))"]
# Boards that tiles with four sides lie on.
SQUARES = ["(board (square 5))", "(board (square 4))", "(boardless Square 9)"]
SHAPES = ["{F}", "{F R F}", "{F L F}", "{{F} {F F}}", "{{F R F} {L F R F}}", "{F F R F}"]
# The slots on the sides of a tile, and paths between them.
PATHS = [
    ("", "{(path from:0 to:2 colour:1) (path from:1 to:3 colour:2)}"),
    ("", "{(path from:0 to:1 colour:1) (path from:2 to:3 colour:2)}"),
    ("slotsPerSide:1", "{(path from:0 to:3 colour:2) (path from:1 to:2 colour:1)}"),
    ("slots:{1 1 1 1}", "{(path from:0 to:3 colour:1)}"),
    ("slots:{2 1 2 1}", "{(path from:0 slotsFrom:1 to:2 colour:1) (path from:0 to:1 colour:2)}"),
    ("slotsPerSide:2", "{(path from:0 slotsFrom:1 to:2 slotsTo:1 colour:1) (path from:1 to:3 slotsTo:1 colour:2)}"),
]
# Boards with a track that comes to some sites twice. Java then remembers which pieces are where along it.
TRACKS = [
    '(board (square 4) (track "Way" {0 1 2 6 5 1 0 4 8 9} directed:True))',
    '(board (square 4) {(track "Way" {0 1 5 4 0 3} P1 directed:True) (track "Back" {3 5 0 1 5 4} P2 directed:True)})',
    '(board (rectangle 1 9) (track "Way" {0 3 5 1 3 0 2} directed:True) use:Vertex)',
]
SECRETS = ("What", "Who", "Count", "State", "Rotation", "Value")


def write(w, name):
    """The text of a game."""
    if w.style == "dominoes":
        return dominoes(w, name)
    text = Game(w).write(name)
    return alone(text) if w.players == 1 else text


def alone(text):
    """The same game for one player, whose pieces have no number in their names."""
    text = re.sub(r'"(Disc|Ball|Bar)[12]"', r'"\1"', text)
    text = text.replace("(player 2)", "(player 1)").replace("NextPlayer", "NEXT")
    return words.alone(text).replace("NEXT", "NextPlayer")


class Game:
    """What one game has, and the phrases that suit it."""

    def __init__(self, w):
        self.w = w
        if w.style in ("large", "tiles"):
            w.board, w.kind = w.one(*(SQUARES if w.style == "tiles" else CELLS)), "Cell"
        if w.style == "track":
            w.board = w.one(*TRACKS)
            w.kind = "Vertex" if "Vertex" in w.board else "Cell"
        some = w.style in ("mixed", "hidden", "track", "pieces")
        self.stacks = w.style == "stack" or some and self.by(0.3)
        self.hands = w.style == "hand" or (some or w.style in ("stack", "large", "tiles", "team")) and self.by(0.4)
        # Which marks pieces have. A game without them stores less.
        self.states, self.values, self.turns = self.by(0.6), self.by(0.5), self.by(0.4)
        self.scores, self.costs = self.by(0.6), self.by(0.2)
        self.common_hand = self.hands and self.by(0.15)
        # Whether numbers can be left to chance.
        self.chance = self.by(0.25)
        if w.kind == "Edge" and w.style != "mixed" and not self.stacks:
            self.values = False  # Java has no end when it looks for the value of a piece on an edge
        self.kinds = ["Cell", "Vertex", "Edge"] if w.style == "mixed" else [w.kind]
        self.numbers = range(1, w.players + 1)

    def by(self, share):
        return self.w.chance.random() < share

    def write(self, name):
        w = self.w
        end = w.one(
            f"(no Moves {'Next' if w.players > 1 else 'Mover'}) {self.asked()}}}) (result Mover Win)",
            f"(< 150 (count Moves)) {self.asked()}}}) (result Mover Draw)",
        )
        return f"""(game "{name}" (players {w.players})
 (equipment {{ {w.board} {self.hand() if self.hands else ""}
  {self.pieces()} }})
 (rules {"(meta (swap))" if w.style == "swap" else ""} {self.start()}
  (play (or {{ {" ".join(self.decisions())} }}))
  (end (if (and {{ {end}))))
"""

    def asked(self):
        """Something that always holds. It makes most games store the marks of all pieces, and leaves
        it to the other rules in the rest."""
        marks = ['(var "a")', '(var "b")', '(var "n")']
        if self.by(0.3):
            return f"(!= -99 (+ {{{' '.join(marks)}}}))"
        marks.append("(count at:0)")
        marks += ["(score P1)"] if self.scores else []
        marks += [f"(cost {self.w.kind} at:0)"] if self.costs else []
        marks += ["(state at:0)"] if self.states else []
        marks += ["(value Piece at:0)"] if self.values else []
        marks += ["(rotation at:0)"] if self.turns else []
        return f"(!= -99 (+ {{{' '.join(marks)}}}))"

    def hand(self):
        w = self.w
        size = w.one(1, 2, 3)
        common = f"(hand Shared size:{w.one(1, 2)})" if self.common_hand else ""
        if self.by(0.8):
            return f"(hand Each size:{size}) {common}"
        return " ".join(f"(hand P{player} size:{w.one(size, 2)})" for player in self.numbers) + common

    def pieces(self):
        """Two pieces of each player, one of nobody and maybe one of everybody."""
        w = self.w
        flips = w.one("(flips 1 2)", "(flips 0 1)", "(flips 2 3)", "") if self.states else ""
        if w.style == "large":
            shapes = (f'(tile "{name}" Each {w.one(*SHAPES)} {flips})' for name in ("Disc", "Bar"))
            return " ".join((*shapes, '(piece "Ball" Each) (piece "Rock" Neutral)'))
        if w.style == "tiles":
            tiles, same = [], w.maybe(0.8, w.one(*PATHS))
            for name, owner in (("Disc", "Each"), ("Ball", "Each"), ("Rock", "Neutral")):
                slots, paths = same or w.one(*PATHS)
                tiles.append(f'(tile "{name}" {owner} numSides:4 {slots} {paths} {flips})')
            return " ".join(tiles)
        limits = " ".join(w.maybe(0.3, limit) for limit in ("maxState:5", "maxCount:9", "maxValue:9"))
        disc, ball = (self.own_rule(), self.own_rule()) if w.style == "pieces" else ("", "")
        facing = w.maybe(0.2, w.one("N", "S", "E"))
        return (
            f'(piece "Disc" Each {facing} {flips} {disc} {limits}) (piece "Ball" Each {flips} {ball}) (piece "Rock" Neutral) '
            + w.maybe(0.4, '(piece "Flag" Shared)')
        )

    def own_rule(self):
        """What a piece can do. The rule for all pieces tells it where it is."""
        w = self.w
        near = f"(to {w.one('(sites Around (from))', '(sites Empty)')} {self.maybe_if(0.4, 'to')} {self.apply() if self.by(0.4) else ''})"
        rules = [
            f"(move (from {w.maybe(0.3, '(from)')}) {near} {self.count(0.2, 1, 2)} {self.whole(0.3)} {self.then(0.5)})",
            f"(move Add {self.piece()} {near} {self.count(0.3, 1, 2)} {self.whole(0.5)} {self.then(0.4)})",
            f"(move Promote (from) {self.promoted()} {self.then(0.4)})",
            f"(move Remove {w.one('(from)', '(sites Around (from))')} {self.level(0.3)} {self.then(0.4)})",
            f"(move Swap Pieces (from) {self.sure_spot()} {self.then(0.4)})",
            f"(move Select (from) {w.maybe(0.6, near)} {self.then(0.4)})",
            f"(move Claim {self.piece()} (to (sites Around (from)) {self.maybe_if(0.4, 'to')}) {self.then(0.4)})",
        ]
        rules += [f"(move Set Rotation {self.turn('(from)')} {self.then(0.4)})"] if self.turns else []
        rules += [f"(move Set Rotation {w.one('', '{0 1}')} {self.then(0.4)})"] if self.turns else []
        return w.one(*rules) if self.by(0.7) else f"(or {{ {w.one(*rules)} {w.one(*rules)} }})"

    # What the game starts with.

    def start(self):
        w = self.w
        rules = [self.start_rule() for _ in range(w.one(0, 1, 2, 3, 4))]
        if w.style == "team":
            first, second = w.one(("P1 P3", "P2 P4"), ("P1 P4", "P2 P3"))
            rules.insert(0, f"(set Team 1 {{{first}}}) (set Team 2 {{{second}}})")
            if self.by(0.3):
                rules.append('(forEach Team (forEach (team) (place "Ball1" (+ 3 (player)))))')
        if self.hands and self.stacks:
            rules += [f'(place Stack items:{{"Ball{p}" "Disc{p}"}} (handSite P{p}))' for p in self.numbers]
        elif self.hands:
            rules.append(f'(place "Ball" "Hand" count:{w.one(1, 2, 5, "(+ 1 1)")} {self.look()})')
        return f"(start {{ {' '.join(rules)} }})" if rules else ""

    def start_rule(self):
        rules = [self.place_one, self.place_several, self.place_random, self.set_players, self.set_several]
        rules += [self.repeat_in_start, self.place_named]
        if self.stacks:
            rules += [self.place_stack] * 5
        if self.w.style == "hidden":
            rules += [self.start_hidden] * 6
        if self.costs:
            rules += [self.set_cost] * 3
        return self.w.one(*rules)()

    def look(self, turned=True):
        """How a piece that is put down looks."""
        w = self.w
        return " ".join((
            w.maybe(0.4, f"state:{w.one(0, 1, 2, 3)}") if self.states else "",
            w.maybe(0.4, f"rotation:{w.one(0, 1, 2)}") if self.turns and turned else "",
            w.maybe(0.4, f"value:{w.one(0, 1, 2, 5)}") if self.values else "",
        ))  # fmt: skip

    def name(self):
        """The full name of a component."""
        owned = [f'"{piece}{player}"' for piece in ("Disc", "Ball") for player in self.numbers]
        return self.w.one(*owned, '"Rock0"')

    def some_sites(self):
        chosen = self.w.chance.sample(range(9), self.w.one(1, 2, 3))
        return "{" + " ".join(map(str, chosen)) + "}"

    def static_region(self):
        w = self.w
        return w.one("(sites Corners)", "(sites Bottom)", "(sites Centre)", "(sites {0 2 4})", "(sites Top)")

    def place_one(self):
        w = self.w
        count = w.maybe(0.4, f"count:{w.one(1, 2, 3, '(+ 1 1)', '(count Players)')}")
        return f"(place {self.name()} {w.one('', w.kind)} {w.one(0, 1, 4, 7)} {count} {self.look()})"

    def place_several(self):
        w = self.w
        where = w.one(self.some_sites(), self.static_region())
        counts = w.maybe(0.3, f"counts:{{{w.one('1', '2', '3', '2 1', '1 3 2')}}}")
        return f"(place {self.name()} {w.one('', w.kind)} {where} {counts} {self.look()})"

    def place_named(self):
        """Pieces at places with a name."""
        w = self.w
        names = w.chance.sample(["A1", "A2", "B1", "B2"] if "(square" in w.board else ["A1", "B2", "C3"], 2)
        ways = [
            f'(place {self.name()} coord:"{names[0]}" {self.look()})',
            f'(place {self.name()} {{"{names[0]}" "{names[1]}"}} {self.look()})',
            f'(set P1 coord:"{names[0]}")',
            f'(set P2 {w.kind} {{"{names[0]}" "{names[1]}"}})',
        ]
        if self.hands:
            hand = w.one(*self.numbers)
            ways += [f'(place "{w.one("Disc", "Ball")}{hand}" "Hand{hand}" {self.look()})'] * 3
        return w.one(*ways)

    def set_cost(self):
        w = self.w
        return f"(set Cost {w.one(1, 2, 5)} {w.kind} {w.one('at:4', 'at:0', 'to:' + self.static_region())})"

    def place_random(self):
        w = self.w
        kind = w.one("", w.kind)
        if self.stacks and self.by(0.6):
            mixed = w.one(
                f"{{{self.name()} {self.name()}}} count:{{{w.one(1, 2)} {w.one(1, 2)}}} {self.look(False)}",
                f"{{(count {self.name()} 2) (count {self.name()} 1)}}",
            )
            return f"(place Random {mixed} {w.one(0, 4)} {kind})"
        where = w.maybe(0.5, self.static_region())
        count = w.maybe(0.4, f"count:{w.one(1, 2, 3)}")
        order = w.maybe(0.3, w.one("True", "False"))
        return f"(place Random {where} {{{self.name()} {self.name()}}} {count} {self.look(False)} {kind} {order})"

    def place_stack(self):
        w = self.w
        kind, site = w.one("", w.kind), w.one(0, 3, 5)
        items = w.one(self.name(), f"items:{{{self.name()} {self.name()}}}")
        count = w.maybe(0.5, f"count:{w.one(1, 2, 3)}")
        return w.one(
            f"(place Stack {items} {kind} {site} {count} {self.look()})",
            f"(place Stack {self.name()} {kind} (sites {self.some_sites()}) {count} {self.look()})",
            f"(place Stack {self.name()} {kind} {self.static_region()} {count} {self.look()})",
            *([f'(place Stack {items} "Hand{w.one(*self.numbers)}" {count} {self.look()})'] if self.hands else []),
            f"(place Stack {self.name()} {kind} (sites {{1 5}}) counts:{{{w.one(1, 2)} {w.one(1, 3)}}} {self.look()})",
        )

    def set_players(self):
        w = self.w
        return w.one(
            f"(set Score {w.one('P1', 'P2', 'Each', 'All')} {w.one(1, 7)})",
            *(["(forEach Player (set Score Player (+ 3 (player))))"] if self.scores else []),
            f"(set RememberValue {w.one('', self.label())} {w.one('3', self.static_region())} "
            f"{w.maybe(0.5, 'unique:True')})",
        )

    def set_several(self):
        w = self.w
        kind = w.one("", w.kind)
        if not self.stacks and self.by(0.5):
            return f"(set Count {w.one(1, 2, 3)} {kind} {w.one('at:4', 'to:' + self.static_region())})"
        where = w.one("1", "5", self.some_sites(), self.static_region())
        return f"(set {w.one('P1', 'P2', 'Neutral')} {kind} {where})"

    def repeat_in_start(self):
        w = self.w
        return w.one(
            f"(forEach Site {self.static_region()} if:(is Even (site)) (place {self.name()} (site) {self.look()}))",
            f"(forEach Value min:0 max:{w.one(1, 3)} (place {self.name()} (value) {self.look()}))",
            f'(forEach Player (place "{w.one("Disc", "Ball")}1" (+ {w.one(1, 4)} (player)) {self.look()}))',
            *(["(forEach Player (set Score Player (* 2 (player))))"] if self.scores else []),
        )

    def start_hidden(self):
        """Java fails when a rule hides something about an empty site where pieces stack."""
        w = self.w
        where, first = w.one("at:4", self.static_region()), ""
        if self.stacks:
            kind, sites = w.kind, where.replace("at:4", "4")
            first = (
                f"(place Stack {self.name()} {kind} {sites} count:{w.one(1, 2)})"
                if sites != "4"
                else (f"(place {self.name()} {kind} 4)")
            )
        return (
            f"{first} (set Hidden {self.secrets()} {w.one('', w.kind)} {where} {w.maybe(0.3, 'level:0')} "
            f"{w.maybe(0.3, w.one('True', 'False'))} to:{w.one('P1', 'P2', 'All')})"
        )

    def secrets(self):
        w = self.w
        return w.one("", w.one(*SECRETS), "{" + " ".join(w.chance.sample(SECRETS, 2)) + "}")

    # Places, conditions and numbers.

    def label(self):
        return self.w.one('"a"', '"b"')

    def spot(self):
        """A single site that is on the board or in a hand."""
        if self.by(0.1):
            return self.w.one("(max (array (sites Occupied by:Mover)))", "(min (array (sites Occupied by:All)))")
        return self.w.one(
            "(last To)", "(last To)", "(to)", "0", "3", "5",
            *(["(handSite Mover)", "(handSite Next)"] if self.hands else []),
            *(["(handSite Shared)"] * 2 if self.common_hand else []),
        )  # fmt: skip

    def sure_spot(self):
        """A single site that is there from the first turn on. Java stops when a decision names another."""
        hands = ["(handSite Mover)", "(handSite Next)"] if self.hands else []
        return self.w.one("(max 0 (last To))", "(max 0 (last To))", "0", "3", "5", *hands)

    def occupied(self):
        if self.w.style == "large" and self.by(0.15):
            return f"(sites LargePiece at:{self.spot()})"
        return self.w.one(
            "(sites Occupied by:Mover)", "(sites Occupied by:Mover)", "(sites Occupied by:Next)",
            "(sites Occupied by:All)", "(sites Occupied by:Neutral)", "(sites Around (last To))", "(sites {0 1 5})",
            *(["(sites Hand Mover)", '(sites Occupied by:Mover container:"Hand")'] if self.hands else []),
            *(["(sites Hand Shared)"] if self.common_hand else []),
            *(["(sites Occupied by:Mover top:False)", "(sites Occupied by:All top:False)"] if self.stacks else []),
        )  # fmt: skip

    def region(self):
        return self.w.one(self.occupied(), self.occupied(), "(sites Empty)", "(sites Corners)", "(sites {2 3})")

    def test(self, about):
        w = self.w
        site = f"({about})"
        return w.one(
            w.condition(about),
            w.condition(about),
            "(is Even (+ (from) (to)))",
            *([f"(= {w.one(0, 1, 2)} (state at:{site}))"] if self.states else []),
            *([f"(< 1 (size Stack at:{site}))", f"(= (mover) (who at:{site} level:0))"] if self.stacks else []),
        )

    def maybe_if(self, share, about):
        return self.w.maybe(share, "if:" + self.test(about))

    def level(self, share, site="(from)"):
        """A piece of a stack, by its number or worked out."""
        level = self.w.one(0, 0, 0, 1, 1, 2, f"(topLevel at:{site})", f"(- (size Stack at:{site}) 1)", "(mover)")
        return self.w.maybe(share, f"level:{level}") if self.stacks else ""

    def count(self, share, *numbers):
        return self.w.maybe(share, f"count:{self.w.one(*numbers)}")

    def whole(self, share):
        return self.w.maybe(share, "stack:True") if self.stacks else ""

    def drawn(self, highest):
        """A number left to chance, in games that have them."""
        return [f"(value Random (range 0 {highest}))"] * 3 if self.chance else []

    def state(self):
        return self.w.one("0", "1", "2", "3", "(% (count Moves) 3)", "(mover)", *self.drawn(3))

    def number(self):
        return self.w.one("0", "1", "2", "(count Moves)", "(to)", "(from)", "(- 0 1)", *self.drawn(9))

    def without_chance(self, rule):
        """A rule that is tried out on a copy of the game. Java gives a copy other numbers than the game."""
        kept, self.chance = self.chance, False
        text = rule()
        self.chance = kept
        return text

    def reading(self):
        """A question about a site, a piece or a player."""
        w = self.w
        name = w.one('"Disc"', '"Ball"', '"Rock"', '"Rock0"')
        owner = w.one("Mover", "Next", "Neutral", "P1", "All")
        kind, site = self.kind(0.3), w.one("(last To)", "0", "3", "5", *(["(handSite Mover)"] if self.hands else []))
        level = w.maybe(0.4, f"level:{w.one(0, 1)}") if self.stacks else ""
        state = w.maybe(0.3, f"state:{w.one(0, 1, 2)}") if self.states else ""
        marks = ["what", "who"] + ["state"] * self.states + ["value Piece"] * self.values + ["rotation"] * self.turns
        few = range(w.one(1, 2, 3))
        rules = self.without_chance(lambda: " ".join(self.change(self.spot(), True) for _ in few))
        if w.style == "track" and self.by(0.6):
            return f"(trackSite Move from:{site} {w.one('', w.player())} steps:{w.one(0, 1, 2)})"
        return w.one(
            f"({w.one(*marks)} {kind} at:{site} {level})",
            f"({w.one(*marks)} {kind} at:{site} {level})",
            f"({w.one('count', 'size Stack')} {kind} at:{site})",
            f"(where {name} {owner} {state} {kind})",
            f"(where Level {name} {owner} {state} {kind} at:{site} {w.maybe(0.4, 'fromTop:False')})",
            f"(where (what at:{site}))",
            f"(count Pieces {owner} {w.maybe(0.4, name)})",
            f"(+ (score {w.player()}) (* 100 (value Player {w.player()})))",
            f"(count Sites in:(sites Hidden {w.maybe(0.5, 'What')} {kind} to:{w.player()}))",
            f"(if (is Hidden {w.maybe(0.5, 'What')} {kind} at:{site} {level} to:{w.player()}) 1 0)",
            *([f"(cost {w.kind} {w.one('at:' + site, 'in:(sites Board)')})"] if self.costs else []),
            f"(id {name.replace('0', '')} {owner})",
            "(+ (counter) (* 100 (pot)))",
            f"(+ (var {self.label()}) (* 100 (value Pending)))",
            f"(if (is Threatened (what at:{site}) at:{site} (or {{ {rules} }})) 1 0)",
            "(if (is Pending) 1 0)",
        )

    def asking(self, *_):
        return f"(set Var {self.label()} {self.reading()})"

    def kind(self, share):
        return self.w.maybe(share, self.w.one(*self.kinds))

    # Parts of rules.

    def piece(self):
        """The pieces that a rule can put down."""
        w = self.w
        first = '(id "Disc" Mover)'
        second = w.one('(id "Ball" Next)', '(id "Ball" Mover)', '(id "Rock0")')
        what = w.one(
            "", w.one('"Disc1"', '"Ball1"', '"Rock0"'), first, first, f"{{{first} {second}}}", f"{{{second} {first}}}",
            '{"Disc1" "Rock0"}', "(mover)", second,
        )  # fmt: skip
        state = w.maybe(0.4, f"state:{self.state()}") if self.states else ""
        return what and f"(piece {what} {state})"

    def to(self, places, nested=False):
        """`(to ...)` with everything that can stand in it."""
        w = self.w
        ways = w.one("{N E}", "Orthogonal", "All", "N")
        turned = w.maybe(0.3, f"(rotations {ways})") if self.turns else ""
        apply = "" if nested or self.by(0.6) else self.apply()
        return f"(to {w.maybe(0.3, w.kind)} {places} {self.level(0.2)} {turned} {self.maybe_if(0.35, 'to')} {apply})"

    def apply(self):
        if self.by(0.15):
            return f"(apply if:{self.test(self.w.one('to', 'from'))})"
        return f"(apply {self.maybe_if(0.4, self.w.one('to', 'from'))} {self.effect(nested=True)})"

    def then(self, share):
        """What happens after a decision."""
        if not self.by(share):
            return ""
        effects = []
        for number in range(self.w.one(1, 2, 2, 3)):
            effects += [self.effect(), f'(set Var "c{number}" (+ (* 100 (from)) (to)))']
        return f"(then (and {{ {' '.join(effects)} }}))"

    def promoted(self):
        """What a piece becomes, and whose."""
        w = self.w
        if self.by(0.6):
            owner = w.one("Mover", "Next", "P1", "P2", "(player 1)")
            return w.one('(piece "Ball")', '(piece "Disc")', '(piece {"Disc" "Ball"})') + f" {owner}"
        return w.one(
            '(piece "Ball1")', '(piece {"Disc1" "Ball2"})', "(piece (mover))", '(piece (id "Ball" Next))',
            '(piece {(id "Disc" Mover) (id "Ball" Next)})', '(piece "Rock0")',
        )  # fmt: skip

    def turn(self, site):
        """Where and how to turn a piece."""
        w = self.w
        ways = w.one("", "1", "{0 1}", "{2}", "(% (count Moves) 4)")
        previous = w.maybe(0.4, w.one("previous:False", "previous:True"))
        return f"(to {self.kind(0.4)} {site}) {ways} {previous} {w.maybe(0.4, 'next:False')}"

    # What players can do.

    def decisions(self):
        """A simple way to go on and up to three more."""
        w = self.w
        kind = w.one(*self.kinds)
        empty = f"{kind} (sites Empty {kind})" if kind == "Edge" or w.style == "mixed" else "(sites Empty)"
        yield f"(move Add {self.piece()} (to {empty}) {self.then(0.75)})"
        rules = [self.move, self.move, self.move, self.add, self.claim, self.remove, self.promote, self.select]
        rules += [self.others]
        rules += [self.rotate] if self.turns else []
        rules += [self.for_each_piece] * 8 if w.style == "pieces" else []
        rules += [lambda: self.without_chance(self.fitting)] * 4 if w.style == "tiles" else []
        for _ in range(w.one(1, 1, 2, 3)):
            yield w.one(*rules)()

    def move(self):
        w = self.w
        targets = w.one("(sites Empty)", "(sites Empty)", "(sites Around (from))", "(sites Occupied by:Next)")
        copy = w.maybe(0.2, f"copy:{w.one('True', 'True', '(is Even (from))')}")
        source = f"(from {self.kind(0.2)} {self.occupied()} {self.level(0.3)} {self.maybe_if(0.3, 'from')})"
        count = self.count(0.25, 1, 2, "(size Stack at:(from))" if self.stacks else "(count at:(from))")
        mover = w.maybe(0.1, "Next")
        return f"(move {source} {self.to(targets)} {count} {copy} {self.whole(0.3)} {mover} {self.then(0.5)})"

    def add(self):
        targets = self.w.one("(sites Empty)", self.region(), self.sure_spot())
        return f"(move Add {self.piece()} {self.to(targets)} {self.count(0.3, 1, 2, 3)} {self.whole(0.6)} {self.then(0.5)})"

    def claim(self):
        """Java stops when a condition does not hold for a single site."""
        targets = f"{self.w.one('(sites Empty)', self.region())} {self.maybe_if(0.4, 'to')}"
        return f"(move Claim {self.piece()} (to {self.w.one(targets, targets, self.sure_spot())}) {self.then(0.5)})"

    def remove(self):
        return f"(move Remove {self.region()} {self.level(0.3)} {self.count(0.3, 1, 2)} {self.then(0.5)})"

    def promote(self):
        if self.by(0.5):
            return f"(move Promote {self.sure_spot()} {self.promoted()} {self.then(0.5)})"
        return f"(forEach Site {self.occupied()} (move Promote (site) {self.promoted()} {self.then(0.5)}))"

    def select(self):
        w = self.w
        to = w.maybe(0.5, f"(to {self.region()} {self.maybe_if(0.4, 'to')})")
        source = f"(from {self.occupied()} {self.maybe_if(0.4, 'from')})"
        return f"(move Select {source} {to} {w.maybe(0.1, 'Next')} {self.then(0.7)})"

    def others(self):
        """Decisions that do not put, move or change a single piece."""
        if self.w.style == "pieces" and self.by(0.8):
            return self.for_each_piece()
        w = self.w
        then = self.then(0.5)
        return w.one(
            f"(move Swap Pieces {self.sure_spot()} {self.sure_spot()} {then})",
            f"(forEach Site {self.occupied()} (move Swap Pieces (site) {self.sure_spot()} {then}))",
            f"(move Set NextPlayer (player {w.one('(next)', '(mover)', '1')}) {then})",
            f"(move Pass {then})",
            *([f"(move Swap Players {w.one('P1 P2', 'Mover Next', '1 2')} {then})"] if w.style == "swap" else []),
        )

    def for_each_piece(self):
        """The rules of the pieces themselves, or a rule for each of them."""
        w = self.w
        names = w.one("", "", '"Disc"', '{"Ball"}', '"Ball1"')
        kind = w.maybe(0.2, f"on:{w.one(*self.kinds)}")
        held = w.maybe(0.3, w.one("container:1", "container:(mover)")) if self.hands else ""
        rule = w.maybe(0.25, self.own_rule())
        whose = w.maybe(0.2, w.one("Mover", "Next", "All", "Neutral"))
        top = w.maybe(0.5, f"top:{w.one('True', 'False')}") if self.stacks else ""
        return f"(forEach Piece {kind} {names} {held} {rule} {whose} {top} {self.then(0.3)})"

    def fitting(self):
        """A tile that has to fit its neighbours."""
        w = self.w
        piece = w.one('(piece (id "Disc" Mover))', '(piece {(id "Disc" Mover) (id "Ball" Mover)})')
        ways = w.one("{N E}", "Orthogonal", "S")
        if self.hands:
            rule = f"(move (from (handSite Mover)) (to (sites Empty) (rotations {ways})) copy:True {self.then(0.3)})"
        else:
            rule = f"(move Add {piece} (to (sites Empty)) {self.then(0.3)})"
        return f"(do {rule} ifAfterwards:(is SidesMatch {w.one('', '(last To)')}))"

    def rotate(self):
        return f"(forEach Site {self.occupied()} (move Set Rotation {self.turn('(site)')} {self.then(0.5)}))"

    # What follows from it.

    def effect(self, nested=False):
        """One change, which can depend on something or happen to several sites."""
        w = self.w
        if self.by(0.15):
            return f"(forEach Site {self.region()} {self.change(w.one('(site)', '(site)', '(to)'), nested)})"
        if self.stacks and self.by(0.15):
            return self.for_each_level(nested)
        if self.by(0.15):
            other = self.change(self.spot(), nested) if self.by(0.4) else ""
            return f"(if {self.test('to')} {self.change(self.spot(), nested)} {other})"
        return self.change(self.spot(), nested)

    def for_each_level(self, nested):
        """One change for each piece of a stack."""
        w = self.w
        site = self.spot()
        rules = [
            f"(remove {site} level:(level))",
            f"(fromTo (from {site} level:(level)) (to {self.spot()}))",
            f"(set Var {self.label()} (+ (* 10 (var {self.label()})) (level)))",
            self.change(site, nested),
        ]
        rules += [f"(set State at:{site} level:(level) {self.state()})"] * 2 if self.states else []
        rules += [f"(set Value at:{site} level:(level) (level))"] * 2 if self.values else []
        return f"(forEach Level {site} {w.one('', 'FromBottom', 'FromTop')} {w.one(*rules)})"

    def change(self, site, nested):
        """One change of a site or of something else."""
        w = self.w
        changes = [
            self.adding, self.adding, self.removing, self.removing, self.moving, self.moving, self.promoting,
            self.taking, self.counting, self.scoring, self.remembering, self.turning_over_to, self.here,
        ]  # fmt: skip
        changes += [self.set_state, self.set_state, self.flip] if self.states else []
        changes += [self.set_value, self.set_value] if self.values else []
        changes += [self.set_rotation, self.set_rotation] if self.turns else []
        changes += [self.set_count] if self.hands and not self.stacks else []
        changes += [self.hide] * 8 if w.style == "hidden" else []
        changes += [self.asking] * 4 if not nested else []
        rule = w.one(*changes)(site, nested)
        then = w.one('(set Var "n" (to))', '(set Var "n" (from))', "(addScore Mover 1)", "(set Counter)")
        return f"{rule[:-1]} {w.maybe(0.15, f'(then {then})')})" if rule != "(moveAgain)" else rule

    def here(self, *_):
        """A change of the site that the rules are about."""
        w = self.w
        return w.one(
            f"(promote {self.promoted()})",
            f"(select (from {self.occupied()} {self.maybe_if(0.4, 'from')}))",
            *(["(flip)"] if self.states else []),
            *(["(set Rotation)", "(set Rotation {0 1})"] if self.turns else []),
        )

    def adding(self, site, nested):
        targets = self.w.one(site, site, self.region())
        if self.by(0.2):
            return f"(claim {self.piece()} (to {self.region()} {self.maybe_if(0.3, 'to')}))"
        return f"(add {self.piece()} {self.to(targets, nested)} {self.count(0.3, 0, 1, 2)} {self.whole(0.7)})"

    def removing(self, site, _):
        later = self.w.maybe(0.1, "at:EndOfTurn")
        return f"(remove {self.kind(0.3)} {self.w.one(site, self.region())} {self.level(0.3, site)} {later} {self.count(0.3, 1, 2)})"

    def moving(self, site, _):
        w = self.w
        if self.by(0.2):
            return f"(swap Pieces {w.maybe(0.7, f'{self.spot()} {self.spot()}')})"
        targets = w.one(self.spot(), "(sites Corners)")
        source = w.one(site, site, self.occupied())
        copy = w.maybe(0.2, "copy:True")
        return (
            f"(fromTo (from {self.kind(0.2)} {source} {self.level(0.3)} {self.maybe_if(0.2, 'from')}) "
            f"{self.to(targets, True) if self.by(0.3) else f'(to {targets} {self.level(0.2, site)})'} "
            f"{self.count(0.3, 1, 2)} {copy} {self.whole(0.3)} {w.maybe(0.1, 'Next')})"
        )

    def promoting(self, site, _):
        return f"(promote {self.kind(0.3)} {site} {self.promoted()})"

    def taking(self, site, _):
        w = self.w
        owner = w.one("Next", "P1", "P2", "All", "Neutral")
        where = w.one("", f"at:{site}", f"to:{self.region()}")
        return (
            f"(take Control of:{owner} by:{w.one('Mover', 'P1', 'P2', '(next)', '(mover)')} {where} {self.kind(0.3)})"
        )

    def counting(self, *_):
        w = self.w
        return w.one(
            f"(set Var {w.one('', self.label())} {self.number()})",
            f"(set Counter {w.maybe(0.8, self.number())})",
            f"(set Pot {self.number()})",
        )

    def scoring(self, *_):
        w = self.w
        return w.one(
            f"(set Score {w.one(w.role(), w.player(), '(player (next))')} {self.number()})",
            f"(addScore {w.one(w.player(), '(player (mover))')} {self.number()})",
            f"(addScore {w.one('{P1 P2}', '{(mover) 1}')} {{{self.number()} {w.one(1, 2)}}})",
            f"(set Value {w.one(w.player(), '(player (next))')} {w.one(0, 3, '(count Moves)')})",
        )

    def remembering(self, *_):
        w = self.w
        name = w.one("", self.label())
        return w.one(
            f"(remember Value {name} {self.number()} {w.maybe(0.5, 'unique:True')})",
            "(remember State)",
            f"(forget Value {name} {w.one('All', self.number())})",
        )

    def turning_over_to(self, site, _):
        """Who or what comes next."""
        w = self.w
        players = "(moveAgain)"
        if w.style in ("swap", "team"):
            players = w.one(
                "(swap Players P1 P2)", "(swap Players Mover Next)", "(swap Players 2 1)", "(swap Players Next P1)"
            )
        return w.one(
            f"(set Pending {w.one('', site, self.region())})",
            f"(set NextPlayer {w.one('(player 1)', '(player 2)', '(player (next))', '(player (mover))')})",
            players,
        )

    def set_state(self, site, _):
        return f"(set State {self.kind(0.3)} at:{site} {self.level(0.3, site)} {self.state()})"

    def flip(self, site, _):
        return f"(flip {self.kind(0.3)} {site})"

    def set_value(self, site, _):
        return f"(set Value {self.kind(0.3)} at:{site} {self.level(0.3, site)} {self.w.one(0, 1, 5, '(mover)')})"

    def set_rotation(self, site, _):
        return f"(set Rotation {self.turn(site)})"

    def set_count(self, site, _):
        return f"(set Count {self.kind(0.3)} at:{site} {self.w.one(0, 1, 2, 4)})"

    def hide(self, site, _):
        w = self.w
        where = w.one(f"at:{site}", self.region())
        if self.stacks:
            where = w.one("at:(last To)", self.occupied())
        shown = w.maybe(0.4, w.one("True", "False", "(is Even (count Moves))"))
        who = w.one(w.role(), w.player(), "(player (next))")
        level = w.maybe(0.3, f"level:{w.one(0, 0, 1)}" if self.stacks else "level:0")
        return f"(set Hidden {self.secrets()} {self.kind(0.3)} {where} {level} {shown} to:{who})"


def dominoes(w, name):
    """A game in which players put dominoes next to each other and take new ones."""
    highest, dealt = w.one((3, 3), (3, 5), (4, 5), (6, 7), (6, 14))
    site = w.one("(last To)", "(last From)", "(handSite Mover)", "(to)", "(max (array (sites Occupied by:All)))")
    asked = w.one(*(f"({what} at:{site})" for what in ("state", "count", "value Piece", "what", "who")))
    take = w.one("(take Domino)", "(if (is Even (count Moves)) (take Domino))", "(set Counter)")
    after = w.maybe(0.4, w.one(
        "(set State at:(last To) 1)", "(set Rotation (to (last To)))", "(remove (last To))", "(moveAgain)",
        "(fromTo (from (last To)) (to (last From)))", "(add (piece (what at:(last To))) (to (last From)))",
        "(promote (last To) (piece \"Domino12\"))", "(set Value at:(last To) 2)",
    ))  # fmt: skip
    hand = "(forEach (sites Hand Mover) if:(is Occupied (site)))"
    hide = w.maybe(0.3, "(set Hidden What (sites Hand P1) to:P2)")
    then = f'(then (and {{ {take} {after} (set Var "a" {asked}) }}))'
    move = f"(move (from {hand}) (to (sites LineOfPlay)) {then})"
    move = w.one(move, f"(do {move} ifAfterwards:(is PipsMatch {w.one('', '(last To)')}))")
    return f"""(game "{name}" (players 2)
 (equipment {{ (boardless Square {w.one(25, 41)}) (hand Each size:{w.one(16, 30)}) (dominoes upTo:{highest}) }})
 (rules (start {{ (deal Dominoes {dealt}) {hide} }})
  (play (priority {{ {move} (move Pass {then}) }}))
  (end {{ (if (all Sites (sites Hand Mover) if:(is Empty (site))) (result Mover Win)) (if (< {w.one(40, 80)} (count Moves)) (result Mover Draw)) }})))
"""
