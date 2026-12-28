"""Words and phrases of the game language that random games of every rule family are made from."""

import random
import re

BOARDS = [
    ("(board (square 4))", "Cell"),
    ("(board (square 3 diagonals:Alternating) use:Vertex)", "Vertex"),
    ("(board (hex 3))", "Cell"),
    ("(board (tri 4) use:Vertex)", "Vertex"),
    ("(board (hex Triangle 5))", "Cell"),
    ("(board (rectangle 3 4) use:Vertex)", "Vertex"),
    ("(board (square 3) use:Edge)", "Edge"),
    ("(board (hex 2) use:Edge)", "Edge"),
    ("(board (tiling T488 2))", "Cell"),
    ("(board (tiling T3636 2) use:Vertex)", "Vertex"),
    ("(board (square 3 pyramidal:True) use:Vertex)", "Vertex"),
    ("(board (square 4 pyramidal:True) use:Vertex)", "Vertex"),
    ("(board (concentric {4 8}) use:Vertex)", "Vertex"),
]

# What the games of a style have besides a board and pieces.
STYLES = ("plain", "hand", "stack", "team", "swap", "solo")


class Words:
    """Picks words by chance for one game: its board, its players and what its rules ask."""

    def __init__(self, seed, style):
        self.chance = random.Random(seed)
        self.style = style
        self.board, self.kind = self.one(*BOARDS)
        self.players = {"hand": 2, "team": 4, "swap": 2, "solo": 1}.get(style) or self.one(2, 2, 2, 3)

    def one(self, *options):
        return self.chance.choice(options)

    def maybe(self, share, text):
        """A text in this share of all cases, and nothing in the others."""
        return text if self.chance.random() < share else ""

    @property
    def is_pyramid(self):
        return "pyramidal" in self.board

    def site_type(self):
        return self.one("", "", self.kind)

    def directions(self):
        return self.one(
            "", "", "Orthogonal", "Orthogonal", "Adjacent", "Diagonal", "All", "N",
            "(directions {N E})", "(directions {N S E W})",
        )  # fmt: skip

    def player(self):
        """A role that means one player."""
        in_teams = ["TeamMover", "Ally", "Friend", "Enemy", "P4"] if self.style == "team" else []
        return self.one("Mover", "Next", "P1", "P2", "Prev", *in_teams)

    def role(self):
        """A role that can mean several players, or none."""
        in_teams = ["TeamMover", "P4"] if self.style == "team" else []
        return self.one(
            "Mover", "Next", "P1", "P2", "Prev", "Neutral", "All", "Shared", "Each", "Enemy",
            "NonMover", "Friend", "Ally", *in_teams,
        )  # fmt: skip

    def number(self):
        return self.one("0", "1", "2", "3", "(mover)", "(next)")

    def range(self):
        return self.one(
            "(exact 1)", "(exact 2)", "(exact 3)", "(exact 4)", "(exact 5)", "(exact 6)", "(range 1 3)",
            "(range 2 4)", "(range 3 8)", "(range 2 12)", "(max 4)", "(min 2)",
        )  # fmt: skip

    def condition(self, about="to"):
        """A condition for the site that `about` names."""
        site = f"({about})"
        return self.one(
            f"(is Occupied {site})",
            f"(is Empty {site})",
            f"(= (who at:{site}) (mover))",
            f"(is Mover (who at:{site}))",
            f"(is Next (who at:{site}))",
            f"(is Enemy (who at:{site}))",
            f"(!= {site} (from))",
            f"(!= {site} (site))",
            f"(is Even {site})",
            f"(= (what at:{site}) (what at:(last To)))",
            f"(is In {site} (sites Occupied by:Mover))",
            f"(= 1 (state at:{site}))",
        )

    def site(self):
        """A single site, which can also be off the board."""
        in_hands = ["(handSite Mover)", "(handSite Next)", "(handSite Mover 1)"]
        return self.one(
            "(last To)", "(last To)", "(last To)", "(last From)", "0", "3", "(from)", "(to)",
            "(max (array (sites Occupied by:Mover)))", *(in_hands if self.style == "hand" else []),
        )  # fmt: skip

    def sites(self):
        """A set of sites."""
        more = {
            "hand": [
                "(sites Hand Mover)",
                "(sites Hand Next)",
                "(sites Occupied by:All)",
                '(sites Occupied by:Mover container:"Hand")',
                '(sites Occupied by:Next container:"Hand")',
            ],
            "team": [
                "(sites Occupied by:Enemy)",
                "(sites Occupied by:Ally)",
                "(sites Occupied by:Friend)",
                "(sites Occupied by:TeamMover)",
            ],
            "stack": ["(sites Occupied by:All top:False)", "(sites Occupied by:Next top:False)"],
        }
        return self.one(
            "(sites Occupied by:Mover)", "(sites Occupied by:Next)", "(sites Occupied by:Neutral)",
            "(sites Around (last To))", "(sites Empty)", "(sites Outer)", "(sites Corners)", "(sites Board)",
            "(sites Side N)", "(sites {0 1 5})", "(sites Centre)", *more.get(self.style, []),
        )  # fmt: skip


def ask(questions, first=0):
    """Rules that write the answers down, one variable for each question, numbered from `first`.

    After each question another variable tells where the rules think they are, since Java does not always
    put that back.
    """
    # The names look like coordinates, since Java knows no other names in a long rule.
    rules = ['(set Var "b0" (+ (* 100 (from)) (to)))']
    for number, question in enumerate(questions, first):
        rules.append(f'(set Var "q{number}" {question})')
        rules.append(f'(set Var "c{number}" (+ (* 100 (from)) (to)))')
    return rules


def yes_or_no(condition):
    return f"(if {condition} 1 0)"


def placing_game(words, name, rules, regions=""):
    """A game of placing pieces anywhere, with these rules after every move."""
    w = words
    pieces = w.one(
        '(piece {(id "Disc" Mover) (id "Ball" Next) (id "Rock0")})',
        '(piece {(id "Disc" Mover) (id "Ball" Mover)})',
        '(piece (id "Disc" Mover))',
        '(piece (id "Disc" Mover) state:(% (count Moves) 2))',
    )
    taking = "(if (is Even (count Moves)) (remove (max (array (sites Occupied by:Next)))))"
    after = " ".join([w.maybe(0.3, taking), *rules])
    empty = "Edge (sites Empty Edge)" if w.kind == "Edge" else "(sites Empty)"
    then = f"(then (and {{ {after} }}))"
    move, gear, start, meta = f"(move Add {pieces} (to {empty}) {then})", "", "", ""
    if w.style == "stack":
        move = _stacking(w, pieces, empty, then)
    elif w.style == "hand":
        gear = "(hand Each size:2)"
        start = " ".join(
            f'(place "{piece}{player}" (handSite P{player} {place}) count:{count})'
            for piece, place, count in (("Disc", 0, 4), ("Ball", 1, 3))
            for player in (1, 2)
        )
        from_hand = '(from (sites Occupied by:Mover container:"Hand"))'
        move = f"(or (move {from_hand} (to {empty}) {then}) {move})"
    elif w.style == "team":
        first, second = w.one(("P1 P3", "P2 P4"), ("P1 P4", "P2 P3"))
        start = f"(set Team 1 {{{first}}}) (set Team 2 {{{second}}})"
    elif w.style == "swap":
        meta = "(meta (swap))"
    text = f"""(game "{name}" (players {w.players})
 (equipment {{ {w.board} {gear} {regions}
  (piece "Disc" Each) (piece "Ball" Each) (piece "Rock" Neutral) }})
 (rules {meta} {f"(start {{ {start} }})" if start else ""}
  (play {move})
  (end (if (no Moves {"Next" if w.players > 1 else "Mover"}) (result Mover Win)))))
"""
    return alone(text) if w.players == 1 else text


def _stacking(w, pieces, empty, then):
    """Placing pieces on others, and moving them about."""
    if w.kind == "Edge":
        to, effect = empty, ""
    else:
        near_the_last = "(if (= 0 (count Moves)) (sites Board) (sites Around (last To)))"
        to = w.one("(sites Board)", "(sites Board)", "(sites Empty)", near_the_last)
        effect = w.one(
            "",
            "(apply (remove (to)))",
            "(apply if:(is Occupied (to)) (remove (to)))",
            "(apply (and (remove (to)) (remove (sites Around (to)))))",
            "(apply (remove (to) level:0))",
            "(apply (fromTo (from (to)) (to (max (array (sites Around (to)))))))",
            "(apply (set State at:(to) 1))",
            '(apply (add (piece (id "Ball" Mover)) (to (to)) stack:True))',
        )
    count = w.maybe(0.4, f"count:{w.one(0, 1, 2, 3)}")
    move = f"(move Add {pieces} (to {to} {effect}) {count} stack:True {then})"
    if w.kind == "Edge" or w.chance.random() < 0.7:
        return move
    return f"(or {move} (move (from (sites Occupied by:Mover)) (to (sites Around (from))) {then}))"


def alone(text):
    """The same game for one player, whose pieces have no number."""
    single = {r"\(is Next": "(is Mover", r"\(player 2\)": "P1", r"\(next\)": "1", r"\bNext\b": "P1", "P2": "P1",
              r'\b(Disc|Ball)[12]"': r'\1"'}  # fmt: skip
    for word, other in single.items():
        text = re.sub(word, other, text)
    return text
