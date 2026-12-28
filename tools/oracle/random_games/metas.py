"""Random games with rules for every move: what may not repeat, fall, be stacked on, be forced or be swapped."""

import threats
from words import alone, ask

__all__ = ["STYLES", "write"]

# Which rules for every move the games of a style have, and what kind of game needs them.
STYLES = ("pyramid", "forced", "again", "stack", "hand", "boardless", "swap")

PYRAMIDS = [
    ("(board (square 3 pyramidal:True) use:Vertex)", 14),
    ("(board (square 4 pyramidal:True) use:Vertex)", 30),
]
SMALL_BOARDS = [
    ("(board (square 2))", "Cell", 4),
    ("(board (rectangle 1 3))", "Cell", 3),
    ("(board (rectangle 2 3) use:Vertex)", "Vertex", 6),
    ("(board (hex 2))", "Cell", 7),
    ("(board (square 3) use:Vertex)", "Vertex", 9),
]
# How pieces move by themselves. The last way makes stacks.
STEPS = ("(move Step (to if:(is Empty (to))))", "(move Hop (to if:(is Empty (to))))",
         "(move Step (to if:(is Enemy (who at:(to))) (apply (remove (to)))))",
         "(move Step (to if:(is Empty (to))) stack:True)")  # fmt: skip
BOARDLESS = ["(boardless Square)", "(boardless Hexagonal)", "(boardless Triangular)"]


def write(w, name):
    """The text of a game."""
    w.sites_in_all = 0
    w.players = w.one(2, 2, 3, 4) if w.style == "swap" else w.one(2, 2, 2, 1, 3)
    make = {"pyramid": _pyramid, "forced": _forced, "swap": _swap}.get(w.style, _again)
    gear, start, meta, play = make(w)
    questions = [threats.question(w) for _ in range(2 if w.style == "forced" else 5)]
    then = f"(then (and {{ {_changes(w)} {' '.join(ask(questions))} }}))"
    pieces = " ".join(f'(piece "{piece}" Each {_step(w)})' for piece in ("Disc", "Ball"))
    text = f"""(game "{name}" (players {w.players})
 (equipment {{ {w.board} {gear}
  {pieces} (piece "Rock" Neutral) }})
 (rules (meta {{ {" ".join(meta)} }}) {f"(start {{ {start} }})" if start else ""}
  (play {threats.with_then(play, then)})
  (end {{ (if (no Moves {"Next" if w.players > 1 else "Mover"}) (result Mover Win)) {_early_end(w)} }})))
"""
    text = alone(text) if w.players == 1 else text
    return threats.fitted(text, w.sites_in_all or 9)


def _early_end(w):
    """An ending that keeps a game without a board short. Java gets slower with every piece there."""
    return "(if (<= 16 (count Moves)) (result Mover Draw))" if w.board in BOARDLESS else ""


def _step(w):
    """How a piece moves. Java fails when it looks for threats to stacks on other sites than cells."""
    return w.one(*(STEPS if w.kind == "Cell" else STEPS[:-1]))


# What else a move can change without moving a piece, about the site it goes to or the player.
SMALL_CHANGES = (
    "(set State at:(last To) (% (count Moves) 2))",
    "(set Rotation (to (last To)) (% (count Moves) 2))",
    "(set Value at:(last To) (% (count Moves) 2))",
    "(if (is Even (last To)) (moveAgain))",
    '(set Var "x" (% (count Moves) 3))',
    "(addScore Mover 1)",
    "(set Score Next (count Moves))",
    "(set Pending)",
    "(set Counter)",
    "(set NextPlayer (player (mover)))",
    "(remember Value (last To))",
    '(remember Value "seen" (last To) unique:True)',
    "(forget Value (last To))",
    '(trigger "Rock" Mover)',
    "(set Hidden What at:(last To) to:Mover)",
    "(swap Players Mover Next)",
)
# What else a move can do to the pieces near the site it goes to.
BIG_CHANGES = (
    "(remove (last To))",
    "(remove (sites Occupied by:Next) at:EndOfTurn)",
    '(promote (last To) (piece "Ball") Mover)',
    '(add (piece "Rock0") (to (sites Around (last To)) if:(is Empty (to))))',
    "(fromTo (from (last To)) (to (sites Around (last To)) if:(is Empty (to))))",
    "(fromTo (from (last To)) (to (sites Around (last To)) if:(is Enemy (who at:(to))) (apply (remove (to)))))",
    "(step (from (last To)) (to if:(is Empty (to))))",
    "(attract (from (last To)))",
    "(push (from (last To)) E)",
    "(swap Pieces (last To) 0)",
    "(custodial (from (last To)))",
    "(surround (from (last To)))",
)


def _changes(w):
    """Other things that a move changes."""
    if w.style == "pyramid" or w.chance.random() < 0.6:
        return w.maybe(0.5, w.one(*_for_players(w, SMALL_CHANGES)))
    return " ".join([w.one(*_for_players(w, BIG_CHANGES)), *_some(w, 0.1, *_for_players(w, SMALL_CHANGES))])


def _for_players(w, changes):
    """Those that make sense for the number of players."""
    return [change for change in changes if w.players > 1 or "Next" not in change and "surround" not in change]


def _some(w, share, *rules):
    return [rule for rule in rules if w.chance.random() < share]


def _placed(w, sites, share):
    """Pieces that lie on some of the sites from the start."""
    pieces = [f"{piece}{player}" for piece in ("Disc", "Ball") for player in range(1, w.players + 1)]
    return " ".join(f'(place "{w.one(*pieces, "Rock0")}" {site})' for site in sites if w.chance.random() < share)


def _pyramid(w):
    w.board, sites = w.one(*PYRAMIDS)
    w.kind = "Vertex"
    base = 9 if sites == 14 else 16
    fits = w.one("if:(is Flat)", "if:(is Flat (to))", "if:(is Flat)", "")
    taking = w.one("", "", "(apply (if (is Enemy (who at:(to))) (remove (to))))")
    free = w.one("(sites Empty)", "(sites Empty)", "(intersection (sites Empty) (sites Layer 1))")
    mine = "(from (sites Occupied by:Mover))"
    moves = [
        f"(move Add (piece {w.one('(id \"Disc\" Mover)', '(id \"Rock0\")')}) (to {free} {fits}))",
        f"(move {mine} (to {free} {fits}))",
        f"(move {mine} (to {free} {fits}))",
        f"(move Step {mine} {w.one('', 'Upward', 'Downward', 'Orthogonal')} (to if:(is Empty (to)) {taking}))",
        f"(move Slide (from {w.one('(last To)', '(max (array (sites Occupied by:Mover)))')}) {w.one('', 'Upward', 'Downward')})",
        f"(move Hop {mine} (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Empty (to))))",
        "(move Remove (sites Occupied by:Mover))",
        "(move Remove (sites Occupied by:Next))",
        f"(move {mine} (to (sites Occupied by:Next) (apply (remove (to)))))",
    ]
    meta = _some(w, 0.6, "(noStackOn Fallen)", "(pin SupportMultiple)", w.one("(gravity)", "(gravity PyramidalDrop)"))
    if "Fallen" in " ".join(meta) or "pin" in " ".join(meta):
        # Java fails on moves that do something else on their way.
        moves = [move for move in moves if "apply" not in move]
    meta += _some(w, 0.15, "(no Repeat)", "(passEnd NoEnd)", "(swap)" if w.players > 1 else "")
    w.chance.shuffle(meta)
    start = _placed(w, range(base), 0.8) + " " + _placed(w, range(base, sites), 0.3)
    return "", start, meta, f"(or {{ {' '.join(w.chance.sample(moves, 3))} }})"


def _near(w):
    """What a site needs before a piece can go there."""
    around = w.one("(sites Around (to))", "(sites Around (to) Orthogonal)")
    return w.one(
        f"(= {w.one(0, 1, 1, 2)} (count Pieces All in:{around}))",
        f"(< {w.one(0, 1, 2)} (count Pieces Mover in:{around}))",
        "(is Line 2 through:(to) what:(id \"Disc\" Mover))",
        f"(is Even (+ (to) (count Pieces Mover in:{around})))",
        "(is In (to) (sites Outer))",
        "(is Even (to))",
    )


def _forced(w):
    """Placing pieces where few of them fit, so that some moves are the only ones to their site."""
    if w.chance.random() < 0.1:
        return _forced_without_board(w)
    w.board, w.kind, w.sites_in_all = w.one(*SMALL_BOARDS)
    adds = [f'(move Add (piece (id "{piece}" {w.one("Mover", "Mover", "Next")})) (to (sites Empty) if:{_near(w)}))'
            for piece in ("Disc", "Ball", "Disc")]  # fmt: skip
    play = f"(or {{ {' '.join(adds[: w.one(2, 2, 3)])} }})"
    meta = ["(automove)", *_some(w, 0.2, "(passEnd NoEnd)", "(no Repeat)")]
    return "", _placed(w, range(3), 0.4), meta, play


def _forced_without_board(w):
    """Placing pieces anywhere, except where the neighbours leave one choice. Other moves never run out."""
    # On hexagons one piece after another is forced until the whole space is full.
    w.board, w.kind = w.one("(boardless Square)", "(boardless Triangular)"), "Cell"
    around = "(count Pieces All in:(sites Around (to) Orthogonal))"
    near = "(sites Around (sites Occupied by:All) if:(is Empty (to)))"
    adds = [f'(move Add (piece (id "{piece}" {role})) (to {near} if:({test} {around})))'
            for piece, role, test in (("Disc", "Mover", "= 1"), ("Ball", "Mover", "= 1"), ("Disc", "Next", "< 1"))]  # fmt: skip
    first = '(move Add (piece (id "Disc" Mover)) (to (centrePoint)))'
    return "", "", ["(automove)"], f"(if (= 0 (count Moves)) {first} (or {{ {' '.join(adds)} }}))"


def _again(w):
    """Moves back and forth on few sites, so that positions come back."""
    gear, start = "", ""
    if w.style == "boardless":
        w.board, w.kind = w.one(*BOARDLESS), "Cell"
        free = "(if (= 0 (count Pieces All)) (sites {(centrePoint)}) (sites Around (sites Occupied by:All) if:(is Empty (to))))"
    else:
        w.board, w.kind, sites = threats.choose_board(w, SMALL_BOARDS)
        w.sites_in_all = sites
        free = "(sites Empty)"
        start = _placed(w, range(sites), 0.3)
    mine, everyone = "(sites Occupied by:Mover)", "(sites Occupied by:All)"
    on_board = '(sites Occupied by:All container:"Board")'
    low = "(to (sites Board) if:(< (size Stack at:(to)) 5))"
    moves = [
        "(move Remove (sites Occupied by:Next))",
        f"(move Remove {everyone})",
        f"(move (from {mine}) (to {free}))",
        f"(move (from {mine}) (to {free}))",
        f'(move Add (piece (id "Disc" Mover)) (to {free}))',
        f'(move Add (piece {{(id "Disc" Mover) (id "Ball" Next)}}) (to {free}))',
        f"(move Promote (last To) (piece \"Ball\") {w.one('Mover', 'Next')})",
        "(move Pass)",
        "(forEach Piece)",
        w.one("(forEach Piece Next)", '(forEach Piece "Disc")', "(forEach Piece top:True)", f"(forEach Piece {STEPS[0]})"),
        f"(if (< 1 (count Sites in:{on_board})) (move Swap Pieces (min (array {on_board})) (max (array {on_board}))))",
    ]
    if w.style == "stack":
        moves = [move for move in moves if "Swap" not in move] + [
            f"(move (from {mine}) (to (sites Around (from))))",
            f"(move (from {mine}) (to (sites Around (from))) stack:True)",
            f'(move Add (piece (id "Disc" Mover)) {low} stack:True)',
            f'(move Add (piece (id "Ball" Next) state:1) {low} stack:True)',
            f"(move Remove {mine} level:0)",
        ]
        moves = moves[-5:] + w.chance.sample(moves[:-5], 2)
    elif w.style == "hand":
        gear = "(hand Each size:2)"
        start += " " + " ".join(
            f'(place "{piece}{player}" (handSite P{player} {place}) count:2)'
            for piece, place in (("Disc", 0), ("Ball", 1))
            for player in range(1, w.players + 1)
        )
        moves = [
            f'(move (from (sites Occupied by:Mover container:"Hand")) (to {free}))',
            f"(move (from {mine}) (to (sites Hand Mover)))",
            *w.chance.sample(moves, 2),
        ]
    kinds = ("", "Positional", "Situational", "PositionalInTurn", "SituationalInTurn")
    meta = [f"(no Repeat {w.one(*kinds)})", *_some(w, 0.2, "(passEnd NoEnd)", "(passEnd Draw)")]
    return gear, start, meta, f"(or {{ {' '.join(w.chance.sample(moves, 3))} }})"


def _swap(w):
    w.board, w.kind, sites = w.one(*SMALL_BOARDS)
    w.sites_in_all = sites
    mine = "(from (sites Occupied by:Mover))"
    moves = [
        '(move Add (piece (id "Disc" Mover)) (to (sites Empty)))',
        f"(move {mine} (to (sites Empty)))",
        f"(move Step {mine} (to if:(is Empty (to))))",
        "(move Remove (sites Occupied by:Next))",
        "(move Pass)",
    ]
    meta = ["(swap)", *_some(w, 0.2, "(passEnd NoEnd)", "(no Repeat)", "(no Repeat Situational)")]
    w.chance.shuffle(meta)
    return "", _placed(w, range(sites), 0.3), meta, f"(or {{ {' '.join(w.chance.sample(moves, 2))} }})"
