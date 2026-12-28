"""Random games of moving pieces: threats, moves that are left, repeated positions and rules for every move."""

import lines
from words import alone, ask, yes_or_no

__all__ = ["STYLES", "write"]

# What the games of a style are about, besides pieces that move and capture.
STYLES = ("moving", "check", "repeat", "stack", "team", "phases", "pass", "together")

# Boards with the kind of site to play on and how many of those they have.
BOARDS = [
    ("(board (square 4))", "Cell", 16),
    ("(board (square 3))", "Cell", 9),
    ("(board (hex 3))", "Cell", 19),
    ("(board (rectangle 3 4) use:Vertex)", "Vertex", 12),
    ("(board (square 4 diagonals:Alternating) use:Vertex)", "Vertex", 16),
    ("(board (tri 4) use:Vertex)", "Vertex", 10),
    ("(board (tiling T3636 2))", "Cell", 13),
    ("(board (square 3) use:Edge)", "Edge", 12),
]
SMALL_BOARDS = [
    ("(board (rectangle 1 4))", "Cell", 4),
    ("(board (square 2))", "Cell", 4),
    ("(board (rectangle 2 3) use:Vertex)", "Vertex", 6),
    ("(board (hex 2))", "Cell", 7),
]


def write(w, name):
    """The text of a game."""
    w.board, w.kind, sites = choose_board(w, SMALL_BOARDS if w.style == "repeat" else BOARDS)
    if w.style == "repeat":
        w.players = w.one(2, 2, 1)
    w.sites_in_all = sites
    questions = [question(w) for _ in range(6)]
    then = f"(then (and {{ {_effects(w)} {' '.join(ask(questions))} }}))"
    pieces = [f'(piece "Disc" Each {piece_rule(w)})', f'(piece "Ball" Each {piece_rule(w)})']
    text = f"""(game "{name}" (players {w.players}) {"(mode Simultaneous)" if w.style == "together" else ""}
 (equipment {{ {w.board}
  {pieces[0]}
  {pieces[1]}
  (piece "Rock" Neutral) }})
 (rules {_meta(w)} (start {{ {_start(w, sites)} }})
  {_play(w, then)}
  (end {{
   {"(if (no Pieces P1) (result P2 Win))" if w.style == "together" else _no_moves(w)}
   (if (no Pieces Mover) (result Mover Loss))
   {w.maybe(0.3, _late_end(w))}
  }})))
"""
    text = alone(text) if w.players == 1 else text
    return fitted(text, sites)


def _no_moves(w):
    return f"(if (no Moves {'Next' if w.players > 1 else 'Mover'}) (result Mover Win))"


def _late_end(w):
    """An ending that asks a question once the game has gone on for a while."""
    return f"(if (and (< 20 (count Moves)) {_condition(w)}) (result {w.one('Mover', 'Next')} {w.one('Win', 'Loss', 'Draw')}))"


def fitted(text, sites):
    """The same game without sites that a small board does not have."""
    if sites < 6:
        text = text.replace("(sites {0 1 5})", "(sites {0 1 2})")
    return text if sites > 3 else text.replace("at:3", "at:2")


def choose_board(w, boards):
    """A board on which Java can ask about threats in a game of this style."""
    # On other sites than cells it writes to the cells, and a stack fails if there are too few of them.
    return w.one(*[board for board in boards if w.style != "stack" or board[1] == "Cell"])


def _start(w, sites):
    """Puts one or two pieces of each kind on the board for each player, and some that are nobody's."""
    free = list(range(sites))
    w.chance.shuffle(free)
    many = 1 if w.style == "repeat" else w.one(1, 2)
    placed = []
    for piece in ("Disc", "Ball"):
        if w.style == "repeat" and piece == "Ball" and w.chance.random() < 0.7:
            continue
        for player in range(1, w.players + 1):
            for _ in range(many):
                if free:
                    kind = "Stack " if w.style == "stack" and w.chance.random() < 0.5 else ""
                    count = f" count:{w.one(2, 3)}" if kind else ""
                    placed.append(f'(place {kind}"{piece}{player}" {free.pop()}{count})')
    if free and w.chance.random() < 0.4:
        placed.append(f'(place "Rock0" {free.pop()})')
    teams = "(set Team 1 {P1 P3}) (set Team 2 {P2 P4})" if w.style == "team" else ""
    return " ".join([teams, *placed])


def _meta(w):
    if w.chance.random() < {"repeat": 0.6, "phases": 0.3, "team": 0.2, "check": 0.2, "stack": 0.2}.get(w.style, 0):
        return f"(meta (no Repeat {repetition(w)}))"
    if w.style == "pass":
        return w.one("(meta (passEnd NoEnd))", "(meta (passEnd Draw))", "")
    return ""


def _effects(w):
    """What else a move does."""
    return " ".join([
        w.maybe(0.2, f"(if {w.one('(is Even (count Moves))', w.condition('last To'))} (moveAgain))")
        if w.style != "together" else "",
        w.maybe(0.3, f"(set Pending {w.one('', '(last To)', '(sites Around (last To))', '(count Moves)')})"),
    ])  # fmt: skip


def _play(w, then):
    if w.style != "phases":
        return f"(play {_moves(w, then)})"
    return f"""phases:{{
   (phase "One" (play {_moves(w, then)}) (nextPhase {w.one('Mover', 'All', 'P1', 'Next')} {w.condition('last To')} "Two"))
   (phase "Two" (play {_moves(w, then)}) (nextPhase {w.one('Mover', 'All')} {w.condition('last To')} "One"))
  }}"""


def _before(w):
    """Something to ask before the moves of a turn are listed."""
    return w.one("(is Pending)", "(is Pending)", "(is Cycle)", f"(is Repeat {repetition(w)})",
                 "(was Pass)", "(all Passed)", f"(is Visited {w.one(0, 1, 2)})", _threatened(w), _threatened(w),
                 f"(can Move {_specific(w)})", lines.condition(w))  # fmt: skip


def _moves(w, then):
    """The rule for all moves of a turn."""
    if w.chance.random() < 0.25:
        one, other = _plain_moves(w, then), _plain_moves(w, then)
        return f"(if {_before(w)} {one} {other})"
    return _plain_moves(w, then)


def _plain_moves(w, then):
    every = w.one("(forEach Piece)", "(forEach Piece)", '(or (forEach Piece "Disc") (forEach Piece "Ball"))',
                  '(priority {(forEach Piece "Disc") (forEach Piece "Ball")})')  # fmt: skip
    if w.style == "pass" or w.style == "repeat" and w.chance.random() < 0.3:
        every = f"(or {every} (move Pass))"
    if w.style != "check" and w.chance.random() < 0.7:
        return with_then(every, then)
    return f"(do {every} ifAfterwards:{_safe(w)} {then})"


def with_then(rule, then):
    """The rule with what follows from its moves."""
    return f"{rule[:-1]} {then})"


def _safe(w):
    """What has to hold after a move."""
    king = '(id "Disc" Mover)'
    where = w.one("", 'at:(where "Disc" Mover)', "at:(last To)", 'in:(sites Occupied by:Mover component:"Disc")')
    safe = f"(not (is Threatened {king} {where}))"
    return w.one(
        safe,
        safe,
        safe,
        "(not (is Threatened in:(sites Occupied by:Mover)))",
        f"(not {question(w)[4:-5]})",
        f"(or {safe} (is Even (last To)))",
        f"(not {_threatened(w)})",
        "(can Move (forEach Piece))",
        "(not (no Moves Next))" if w.players > 1 else "(can Move (forEach Piece))",
    )


def _target(w):
    """Where a piece can go, and what happens there."""
    capture = w.one("(apply (remove (to)))", "(apply (if (is Enemy (who at:(to))) (remove (to))))")
    return w.one(
        f"(to if:(not (is Friend (who at:(to)))) {capture})",
        f"(to if:(or (is Empty (to)) (is Enemy (who at:(to)))) {capture})",
        f"(to if:(is Enemy (who at:(to))) {capture})",
        "(to if:(is Empty (to)))",
        f"(to if:(and (is Empty (to)) {_safe_there(w)}))",
    )


def _safe_there(w):
    """What the site that a piece goes to should be like."""
    return w.one(
        "(not (is Threatened (what at:(from)) at:(to)))",
        '(not (is Threatened (id "Disc" Mover) at:(to)))',
        "(not (is Visited (to)))",
        "(not (is In (to) (sites Pending)))",
        '(not (is Line 2 through:(to) what:(id "Disc" Mover)))',
        "(not (is Pattern {F} from:(to) what:(id \"Disc\" Mover)))",
    )


def _one_rule(w):
    """A rule for the moves of one kind of piece."""
    way = w.one("", "", "Orthogonal", "Diagonal", "All", "Forwards", "(directions {N E})")
    walk = w.one("{F F R F}", "{F F}", "{F R F} {F L F}")
    between = "(between if:(is Enemy (who at:(between))) (apply (remove (between))))"
    return w.one(
        f"(move Step {way} {_target(w)})",
        f"(move Step {way} {_target(w)})",
        f"(move Slide {way} (to if:(is Enemy (who at:(to))) (apply (remove (to)))))",
        f"(move Slide {way})",
        f"(move Hop {way} {between} (to if:(is Empty (to))))",
        f"(move Leap {{{walk}}} {_target(w)})",
        f"(move (from) (to (sites Around (from)) {_target(w)[4:]})",
    )


def piece_rule(w):
    one, other = _one_rule(w), _one_rule(w)
    return w.one(
        one,
        one,
        f"(or {one} {other})",
        f"(or {{{one} {other}}})",
        f"(if {w.condition('from')} {one} {other})",
        f"(priority {{{one} {other}}})",
        f"(do {one} ifAfterwards:(not (is Threatened (what at:(last To)) at:(last To))))",
    )


def repetition(w):
    return w.one("", "Positional", "Situational", "PositionalInTurn", "SituationalInTurn")


def _specific(w):
    """Moves to look at instead of those of the opponents."""
    step = f"(move Step (from (sites Occupied by:Mover)) {_target(w)})"
    return w.one(
        "(forEach Piece)",
        '(forEach Piece "Disc")',
        "(forEach Piece Next)",
        f"(forEach Piece {_one_rule(w)})",
        f"(or (forEach Piece \"Ball\") (forEach Piece \"Disc\" {_one_rule(w)}))",
        f"(move (from (sites Occupied by:Mover)) (to (sites Around (from)) {_target(w)[4:]})",
        f"(forEach Site (sites Occupied by:Mover) (move Step (from (site)) {_target(w)}))",
        "(do (forEach Piece) ifAfterwards:(not (is Threatened (id \"Disc\" Mover))))",
        "(if (is Mover P1) (forEach Piece))",
        "(max Moves (forEach Piece))",
        f"(priority {{(forEach Piece \"Disc\") {step}}})",
        f"(and (forEach Piece \"Disc\") {step})",
        "(move Set Rotation)",
        "(move Pass)",
        "(note \"Hello\")",
        "(move Select (from (sites Occupied by:All)))",
        "(move Remove (sites Occupied by:Next))",
        "(move Remove (sites Occupied by:All) (then (moveAgain)))",
        f"(move Promote {w.one('(last To)', '0')} (piece \"Ball\") Mover)",
        f"(move Swap Pieces {w.one('(last To)', '0')} {w.one('1', '2')})",
        f"(apply if:{w.condition('last To')} (and (remove (last To)) (moveAgain)))",
        f"(allCombinations {step} (move Select (from (sites Occupied by:Next))))",
        f"(do (move Select (from (sites Occupied by:Next))) next:{step})",
    )


def _threatened(w):
    piece = w.one("", '(id "Disc" Mover)', '(id "Disc" Next)', '(id "Ball" Mover)', '(id "Ball1")',
                  # The number of a piece that has a player.
                  f"(min {2 * w.players} (max 1 (what at:(last To))))")  # fmt: skip
    place = w.one("", "at:(last To)", "at:(last To)", "at:3", "at:(last From)", "in:(sites Occupied by:Mover)",
                  "in:(sites Occupied by:Next)", "in:(sites Empty)", 'at:(where "Disc" Mover)', "in:" + w.sites())  # fmt: skip
    if not piece:
        # Java fails on pieces that are nobody's.
        place = w.one("at:(last To)", 'at:(where "Disc" Mover)', "in:(sites Occupied by:Mover)", "in:(sites Occupied by:Next)")
    return f"(is Threatened {piece} {w.site_type()} {place} {w.maybe(0.4, _specific(w))})"


def question(w):
    return yes_or_no(_condition(w))


def _condition(w):
    moves = w.one("(forEach Piece)", "(forEach Piece Next)", _specific(w),
                  "(move Add (piece (id \"Ball\" Mover)) (to (sites Empty)))")  # fmt: skip
    left = [] if w.style == "together" else [f"(no Moves {w.one('Next', 'Next', 'Next', 'Mover', 'P1', 'Prev')})"] * 2
    return w.one(
        *[_threatened(w)] * 5,
        *left,
        *[f"(can Move {moves})"] * 2,
        *[f"(is Repeat {repetition(w)})"] * 2,
        w.one("(is Cycle)", "(is Pending)", "(is Visited (max 0 (last To)))", "(is Visited 2)", "(all Passed)", "(was Pass)"),
        lines.condition(w),
    )  # fmt: skip
