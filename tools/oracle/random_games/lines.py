"""Random questions about lines, patterns, threats, repeated positions and what players can still do."""

from words import STYLES, ask, placing_game, yes_or_no

__all__ = ["STYLES", "write"]


# Boards with edges that cross each other.
CROSSING = [
    ("(board (complete (square 2)) use:Vertex)", "Vertex"),
    ("(board (complete (hex 1)) use:Edge)", "Edge"),
    ("(board (add (square 3) edges:{{0 4} {1 3} {4 8}}) use:Vertex)", "Vertex"),
]


def write(w, name):
    """The text of a game."""
    if w.style != "stack" and w.chance.random() < 0.1:
        w.board, w.kind = w.one(*CROSSING)
    w.lands = True
    count = 6 if w.style in ("hand", "stack") else 12
    questions = [_question(w) for _ in range(count)]
    return placing_game(w, name, ask(questions))


def _question(w):
    if w.chance.random() < 0.15:
        return _number(w)
    return yes_or_no(condition(w))


def _number(w):
    pattern = f"(sites {_pattern(w)})"
    return w.one(
        f"(count SizeBiggestLine {w.site_type()} {_way(w)} {w.maybe(0.6, 'if:' + w.condition())})",
        f"(count Sites in:{pattern})",
        f"(+ (max (array {pattern})) (* 100 (min (array {pattern}))))",
    )


def condition(w):
    kind = w.site_type()
    plain = ["(is Full)", "(is Pending)", "(is Cycle)", f"(is Repeat {_repetition(w)})",
             f"(is LastTo {w.one('Cell', 'Vertex', 'Edge')})", f"(all Sites {w.sites()} if:{w.condition('site')})"]  # fmt: skip
    return w.one(
        *[_line(w)] * 6,
        *[f"(is {_pattern(w)})"] * 3,
        f"(is Pattern {{F}} froms:{w.sites()})",
        f"(is Within {_piece(w)} {kind} {_place(w)})",
        f"(is Related {_relation(w)} {kind} {_on_board(w)} {w.one(_on_board(w), _on_board_sites(w))})",
        f"(is Related {_relation(w)} {kind} {_on_board(w)} {w.one(_on_board(w), _on_board_sites(w))})",
        f"(no Pieces {kind} {w.one('', w.role(), 'of:' + w.one('0', '1', '2', '(mover)', '(next)'))} {w.maybe(0.3, w.one(*NAMES))} "
        f"{w.maybe(0.4, 'in:' + w.sites())})",
        f"(is Empty {kind} {w.site()})",
        f"(is Occupied {kind} {w.site()})",
        w.one(*plain),
        f"(is Crossing {_on_board(w)} {_on_board(w)})",
        _target(w),
    )


NAMES = ('"Disc"', '"Ball"', '"Rock"', '"Disc1"', '"Ball2"')


def _repetition(w):
    return w.one("", "Positional", "Situational", "PositionalInTurn", "SituationalInTurn")


def _way(w):
    """Directions that a line can follow."""
    return w.one("", "", "", "Orthogonal", "Diagonal", "Adjacent", "All", "N", "E", "NE", "SSW", "OffDiagonal",
                 "Upward", "Downward")  # fmt: skip


def _relation(w):
    return w.one("Adjacent", "Orthogonal", "Diagonal", "All", "OffDiagonal")


def _on_board(w):
    """A site that is always on the board."""
    lands = ["(last To)"] * 3 if getattr(w, "lands", False) else []
    return w.one("0", "1", "2", *lands)


def _on_board_sites(w):
    return w.one("(sites {0 1 2})", "(sites Occupied by:Mover)", "(sites Empty)", "(sites Corners)")


def _place(w):
    return w.one("", "at:" + w.site(), "in:" + w.sites())


def _piece(w):
    """The number of a component that exists."""
    neutral = [] if w.style == "stack" else ['(id "Rock0")']
    return w.one('(id "Disc" Mover)', '(id "Disc" Next)', '(id "Ball" Mover)', '(id "Disc1")', '(id "Ball2")', "1",
                 '(if (is Prev P1) (id "Disc2") (id "Disc1"))', *neutral)  # fmt: skip


def _any_piece(w):
    """The number of a component, or 0 for none."""
    return w.one(_piece(w), _piece(w), "(what at:(last To))", "0", "(mover)")


def _truth(w):
    return w.one("True", "False", "True", w.condition())


def _plain_truth(w):
    """The same where Java forgets to tell the rules inside which kind of site is usual."""
    return w.one("True", "False", "(is Even (to))", "(is Mover P1)", "(is Even (count Moves))")


def _line(w):
    length = w.one("2", "2", "3", "3", "4", "1", "(mover)")
    through = w.one("", "", "through:" + w.site(), "throughAny:" + w.sites())
    pieces = " ".join(_any_piece(w) for _ in range(w.chance.randint(1, 3)))
    whose = w.one("", "", w.role(), f"what:{_any_piece(w)}", f"whats:{{{pieces}}}")
    words = [
        w.maybe(0.3, "exact:" + _truth(w)),
        w.maybe(0.3, "contiguous:" + _plain_truth(w)),
        w.maybe(0.3, "if:" + w.condition()),
        w.maybe(0.3, "byLevel:" + _truth(w)),
        w.maybe(0.3, "top:" + _truth(w)),
        w.maybe(0.2, "throughHowMuch:" + w.number()),
        w.maybe(0.6 if w.is_pyramid else 0.1, "isVisible:" + _truth(w)),
        w.maybe(0.2, "useOpposites:" + _truth(w)),
    ]
    return " ".join(f"(is Line {w.site_type()} {length} {_way(w)} {through} {whose} {' '.join(words)})".split())


def _pattern(w):
    walk = " ".join(w.one("F", "F", "R", "L") for _ in range(w.chance.randint(1, 5)))
    pieces = " ".join(_any_piece(w) for _ in range(w.chance.randint(1, 3)))
    what = w.one("", "", f"what:{_any_piece(w)}", f"whats:{{{pieces}}}")
    start = w.one("", "", "", f"from:{w.site()}", f"from:{w.site()}")
    return f"Pattern {{{walk}}} {w.site_type()} {start} {what}"


def _target(w):
    """Whether some sites have certain pieces, or whether one of them has a certain stack."""
    stacks = w.style == "stack"
    size = w.chance.randint(1, 2) if stacks else w.chance.randint(1, 3)
    wanted = " ".join(w.one("1", "1", "2", "3") if stacks else w.one("0", "0", "1", "2", "3") for _ in range(size))
    listed = w.chance.sample(range(3), 3) if stacks else w.chance.sample(range(3), size)
    sites = " ".join(map(str, listed if w.chance.random() < 0.9 else [0, 0]))
    where = w.one("", w.one("0", "1", "2"), f"{{{sites}}}", f"{{{sites}}}")
    container = w.one("", "", "0", '"Board"')
    whole = getattr(w, "sites_in_all", 0)
    if 0 < whole < 5 and not stacks and w.chance.random() < 0.7:
        wanted, where = " ".join(w.one("0", "0", "1", "2") for _ in range(whole)), ""
    return f"(is Target {container} {{{wanted}}} {where})"
