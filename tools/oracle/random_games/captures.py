"""Hops and captures with every kind of condition, number and effect, in turns that can go on.

Each game starts from a random position. Its moves are hops, other moves with effects, and pieces that are
added, so that there is always something left to take. After each move come captures around it, and questions
about what other captures and hops would do there.
"""

from words import BOARDS, STYLES, alone, ask, yes_or_no

__all__ = ["STYLES", "write"]

# Boards with longer lines than the usual ones.
LONGER = [
    ("(board (square 6))", "Cell"),
    ("(board (square 5) use:Vertex)", "Vertex"),
    ("(board (rectangle 3 7))", "Cell"),
    ("(board (rectangle 1 9))", "Cell"),
    ("(board (hex 4))", "Cell"),
    ("(board (tri 5) use:Vertex)", "Vertex"),
    ("(board (concentric {8 8 8}) use:Vertex)", "Vertex"),
    ("(board (tiling T33434 2) use:Vertex)", "Vertex"),
]


def write(w, name):
    """The text of a game."""
    w.board, w.kind = w.one(*BOARDS, *LONGER, *LONGER)
    # How often a kind of piece has two sides.
    w.flips = w.one(0, 0, 1)
    # How many effects the current one is inside of.
    w.depth = 0
    # Whether a kind of piece has moves of its own.
    w.own_moves = w.chance.random() < 0.2
    # Java has other chance where it looks ahead, so a game has either that or random directions.
    w.looks_ahead = w.chance.random() < 0.6
    # Java never comes back from trying the moves of a game with chance. Few changes are taken back in full.
    w.no_chance = w.looks_ahead and w.style != "stack" and w.chance.random() < 0.35
    w.has_dice = w.looks_ahead and not w.no_chance and w.style != "hand" and w.chance.random() < 0.15
    # Java crashes at most rules that look at a hand as if it was part of the board.
    w.on_board = w.maybe(0.85, "container:0") if w.style == "hand" else ""
    # Java needs very long to find the longest or farthest of long turns, and never ends the turn of a
    # single player.
    w.wants_longest = w.players > 1 and w.chance.random() < 0.3
    board = _with_track(w)
    questions = [_question(w) for _ in range(4 if w.style == "stack" else 7)]
    if w.no_chance:
        # Java forgets variables that are -1 when it takes back the moves it tried.
        questions = [f"(+ 2 {question})" for question in questions]
    rules = ask(questions)
    for _ in range(w.one(0, 1, 1, 2)):
        rules.insert(w.chance.randrange(len(rules)), _capture(w))
    if w.chance.random() < 0.4:
        most = 1 if w.wants_longest or w.has_track else w.one(3, 3, 5)
        again = w.one("(moveAgain)", "(moveAgain)", "(moveAgain)", "(set NextPlayer (player (mover)))")
        rules.append(f"(if (and (< (count MovesThisTurn) {most}) {_go_on(w)}) {again})")
    rules = f"(and {{ {' '.join(rules)} }})"
    # After a pass there is no last site, and Java crashes at most rules that need one.
    later = w.maybe(0.15, "applyAfterAllMoves:True")
    then = f"(then {w.one(rules, *[f'(if (is In (last To) (sites Board)) {rules})'] * 3)} {later})"
    play = _play(w, then)
    if w.has_dice:
        play = f"(do (roll) next:{play})"
    hand = "(hand Each size:2)" if w.style == "hand" else "(dice d:3 num:2)" if w.has_dice else ""
    disc = _piece(w, "Disc", _of_its_own(w, then) if w.own_moves else "")
    text = f"""(game "{name}" (players {w.players})
 (equipment {{ {board} {hand}
  {disc} {_piece(w, "Ball")} (piece "Rock" Neutral) }})
 (rules {_meta(w)} (start {{ {_start(w)} }})
  (play {play})
  (end (if {w.one("(is Even 1)", "(is Even 1)", "(no Pieces Next)", "(no Moves Next)")} (result Mover Win)))))
"""
    if w.no_chance:
        # Java does not take back all changes of the moves it tries, like these.
        text = text.replace(" at:EndOfTurn", "")
    return alone(text) if w.players == 1 else text


def _meta(w):
    """Rules about all moves."""
    rules = ["(swap)"] if w.style == "swap" else []
    if w.no_chance and w.chance.random() < 0.8:
        rules.append(f"(no Repeat {w.one('Positional', 'Situational', 'PositionalInTurn', 'SituationalInTurn')})")
    if w.is_pyramid and w.chance.random() < 0.4:
        rules.append(w.one("(gravity PyramidalDrop)", "(pin SupportMultiple)"))
    return f"(meta {{ {' '.join(rules)} }})" if rules else ""


def _with_track(w):
    """The board, sometimes with a track around it."""
    w.has_track = "pyramidal" not in w.board and w.chance.random() < 0.2
    if not w.has_track:
        return w.board
    end = w.board.rindex(" use:") if " use:" in w.board else len(w.board) - 1
    return f'{w.board[:end]} (track "Path" {{0 1 2 5 4 3}} {w.maybe(0.5, "loop:True")}){w.board[end:]}'


def _piece(w, name, moves=""):
    facing = w.maybe(0.2, w.one("N", "E", "S"))
    return f'(piece "{name}" Each {facing} {w.maybe(w.flips, "(flips 0 1)")} {moves})'


def _named(w, piece, player):
    """The name of a player's piece. It has no number when one player plays alone."""
    return piece if w.players == 1 else f"{piece}{player}"


def _start(w):
    """Pieces of everybody on random sites."""
    kind = "Edge" if w.kind == "Edge" else ""
    parts, free = [], w.chance.sample(range(9), 9)
    if w.style in ("plain", "swap") and w.kind != "Edge" and not w.no_chance and w.chance.random() < 0.15:
        counts = zip(("Disc1", "Disc1", "Ball2"), range(3))
        parts += [f'(place "{piece}" {site} count:{w.one(2, 3)})' for piece, site in counts]
    if w.style == "team":
        first, second = w.one(("P1 P3", "P2 P4"), ("P1 P4", "P2 P3"))
        parts += [f"(set Team 1 {{{first}}})", f"(set Team 2 {{{second}}})"]
    if w.style == "hand":
        parts += [f'(place "Disc{player}" (handSite P{player}) count:3)' for player in (1, 2)]
    for player in range(1, w.players + 1):
        for piece in ("Disc", "Ball"):
            count, value = w.one(1, 2, 3), w.maybe(0.4, f"value:{w.one(1, 2, 3)}")
            state = w.maybe(0.2, "state:1")
            name = _named(w, piece, player)
            if w.no_chance:
                sites = " ".join(str(free.pop()) for _ in range(count) if free)
                parts.append(f'(place "{name}" {kind} {{{sites}}} {state} {value})' if sites else "")
            else:
                parts.append(f'(place Random {{"{name}"}} count:{count} {state} {value} {kind})')
    if not w.no_chance and w.chance.random() < 0.4:
        parts.append(f'(place Random {{"Rock0"}} count:{w.one(1, 2, 3)} {kind})')
    if w.style == "stack":
        whos = " ".join(f'"Disc{player}" "Ball{player}"' for player in range(1, w.players + 1))
        parts += [f"(place Random {{{whos}}} {w.chance.randrange(7)} {kind})" for _ in range(3)]
    return " ".join(parts)


def _of_its_own(w, then):
    """The moves of a kind of piece."""
    return w.one(_hop(w, "move Hop", then=then), f"(or {_hop(w, 'move Hop', then=then)} {_other(w, then)})")


def _play(w, then):
    """What a player can do."""
    empty = "Edge (sites Empty Edge)" if w.kind == "Edge" else "(sites Empty)"
    added = w.one('(piece (id "Disc" Mover))', '(piece (id "Ball" Mover))', '(piece {"Disc1" "Ball2"})')
    if w.players == 1:
        added = '(piece "Disc")'
    stacked = w.maybe(0.5, "stack:True") if w.style == "stack" else ""
    add = f"(move Add {added} (to {empty} {_apply(w, 'to', 0.3)}) {stacked} {then})"
    hop = _hop(w, "move Hop", then=then)
    each = w.one("(forEach Piece {})", '(forEach Piece "Disc" {})', '(forEach Piece {{"Disc" "Ball"}} {})')
    each = each.format(w.on_board)
    aimed = _hop(w, "move Hop", start="(from (site))", then=then)
    counted = _hop(w, "move Hop", then=then, length="(exact (value))")
    at_once = f"(forEach Piece {w.on_board} {hop})"
    ahead = f"(do {_effect(w, 'last To')} next:{at_once})" if w.looks_ahead and not w.no_chance else at_once
    levels = [
        f"(forEach Level (last To) {w.one('', 'FromTop', 'FromBottom')} {_hop(w, 'move Hop', start='(from (site) level:(level))', then=then)})"
    ] if w.style == "stack" else []  # fmt: skip
    first = each if w.own_moves else w.one(
        f"(forEach Piece {w.on_board} {hop})",
        f"(forEach Piece {w.on_board} {hop})",
        f"(forEach Piece {w.on_board} {hop})",
        f"(forEach Piece {w.on_board} {hop} top:True)",
        f"(forEach Piece {w.on_board} (or {hop} {_other(w, then)}))",
        f"(forEach Piece {w.on_board} {_other(w, then)})",
        _hop(w, "move Hop", start=f"(from {w.one('0', '3', '(last To)')})", then=then),
        f"(forEach Site (sites Occupied by:Mover {w.on_board}) {aimed})",
        f"(forEach Piece {w.on_board} (forEach Value min:0 max:2 {counted}))",
        f"(forEach Piece {w.on_board} {hop} {w.one('Next', 'Neutral', 'Shared', 'All')})",
        f"(forEach Player (forEach Piece {w.on_board} {hop} Player))",
        f"(or {{ (forEach Piece {w.on_board} {hop}) (forEach Piece {w.on_board} {_other(w, then)}) }})",
        *levels,
        ahead,
    )  # fmt: skip
    first = _wrapped(w, first)
    if w.chance.random() < 0.35:
        again = _hop(w, "move Hop", start="(from (last To))", then=then)
        first = f"(if (is Prev Mover) {w.one(again, f'(or {again} (move Pass))', _wrapped(w, again))} {first})"
    return w.one(f"(or {first} {add})", f"(or {first} {add})", f"(priority {{ {first} {add} }})")


def _wrapped(w, moves):
    """The moves, or only the best of them."""
    if not w.looks_ahead:
        return moves
    value = w.maybe(0.5, "withValue:" + w.one("True", "True", "False", "(is Even (count Moves))", "(is Occupied 1)"))
    then = w.maybe(0.2, "(then (addScore Mover 1))")
    options = [
        moves,
        f"(max Captures {value} {moves} {then})",
        f"(max Captures {value} {moves} {then})",
        f"(do {moves} ifAfterwards:{w.condition('last To')})",
        f"(allCombinations {moves} {_effect(w, w.one('to', 'last To'))} {then})",
    ]
    if w.wants_longest:
        options = [f"(max Moves {value} {moves} {then})"]
    if w.has_track and w.players > 1:
        options += [f'(max Distance {w.one("", chr(34) + "Path" + chr(34))} {moves})'] * 2
    return w.one(*options)


def _hop(w, word, start=None, then="", length=None):
    """A hop. Most of them jump over something onto an empty site."""
    if start is None:
        level = w.one("level:0", "level:(topLevel at:(from))") if w.style == "stack" and w.chance.random() < 0.2 else ""
        start = w.one("", "", "", f"(from (from) {level} if:{w.condition('from')})", f"(from {level} if:{w.condition('from')})")
    between = ""
    if length or w.chance.random() < 0.92:
        before = w.maybe(0.3, f"before:{w.one(0, 1, 2, 3, '(mover)')}")
        after = w.maybe(0.3, f"after:{w.one(0, 1, 2, 3, 9, '(mover)')}")
        length = length or w.maybe(0.5, _length(w))
        over = w.maybe(0.97, "if:" + _target(w, "between"))
        trail = w.maybe(0.05, 'trail:(id "Rock0")')
        between = f"(between {before} {length} {after} {over} {trail} {_apply(w, 'between', 0.75)})"
    landing = w.one(
        "(is Empty (to))", "(is Empty (to))", "(is Empty (to))", "(not (is Friend (who at:(to))))",
        _target(w, "to"), w.condition("to"),
    )  # fmt: skip
    if w.chance.random() < 0.25:
        effect = w.one(_effect(w, "to"), "(remove (to))", "")
        to = f"(to if:{landing} (apply if:{_target(w, 'to')} {effect}))"
    else:
        to = f"(to if:{landing} {_apply(w, 'to', 0.2)})"
    stack = "stack:True" if w.style == "stack" and w.chance.random() < 0.5 else ""
    return f"({word} {start} {_ways(w)} {between} {to} {stack} {then})"


def _other(w, then):
    """Another move of a piece that has effects."""
    empty = "(to if:(is Empty (to)) {})"
    anywhere = "(to if:(not (is Friend (who at:(to)))) {})"
    to = w.one(empty, anywhere).format(_apply(w, "to", 0.8))
    passing = f"(between {w.maybe(0.3, _length(w))} if:{_target(w, 'between')} {_apply(w, 'between', 0.7)})"
    shot = f"(between {w.maybe(0.5, 'if:' + _target(w, 'between'))} {_apply(w, 'between', 0.4)})"
    trail = "" if w.style == "stack" else w.maybe(0.3, '(between if:(is Empty (between)) trail:(id "Rock0"))')
    region = w.one("(sites Empty)", "(sites Around (from))", "(sites Occupied by:Next)")
    there = w.one(f"(move (from) (to (to)) {then})", f"(to if:{_target(w, 'to')} (apply (fromTo (from) (to (to)) {then})))")
    on_track = [f'(move Slide "Path" {passing} {to} {then})'] * 2 if w.has_track else []
    return w.one(
        f"(move Step {_ways(w)} {to} {then})",
        f"(move Slide {_ways(w)} {w.one(passing, trail)} {to} {then})",
        f"(move Leap {{{{F F R F}} {{F F L F}}}} {to} {then})",
        f"(move (from) (to {region} {_apply(w, 'to', 0.8)}) {then})",
        f'(move Shoot (piece "Rock0") {w.maybe(0.5, "(from (from))")} {_way(w)} {w.maybe(0.7, shot)} {to} {then})',
        f"(move Select (from) (to (sites Around (from)) if:{w.condition()} {_apply(w, 'to', 0.8)}) {then})",
        f"(forEach Direction (from (from)) {_ways(w)} {passing} {there})",
        *on_track,
    )


def _length(w):
    """How many pieces are passed over."""
    if w.has_dice and w.chance.random() < 0.4:
        return w.one("(exact (count Pips))", "(range 1 (count Pips))", "(max (count Pips))")
    return w.one(
        "(exact 0)", "(exact 1)", "(exact 2)", "(range 0 1)", "(range 0 3)", "(range 1 2)", "(range 1 3)",
        "(range 2 3)", "(range 1 (mover))", "(max 2)", "(min 1)", "(range 2 1)",
    )  # fmt: skip


def _ways(w):
    """Which ways a rule looks."""
    chosen = f"(directions Random {w.directions() or 'All'} num:{w.one(1, 1, 2)})"
    at_random = [] if w.looks_ahead else [chosen, chosen]
    round_about = ["CW", "CCW", "In", "Out", "Rotational"] if "concentric" in w.board else []
    return w.one(
        "", "", "Orthogonal", "Orthogonal", "Adjacent", "Diagonal", "All", "N", "(directions {N E})",
        "(directions {N S E W})", "Forward", "Backward", "(directions {Forward Rightward})", "Forwards",
        "SameDirection", "OppositeDirection", "(directions Forward of:Orthogonal)",
        f"(directions {w.kind} from:(last From) to:(last To))", f"(directions {w.kind} from:(from) to:{_site(w)})",
        f'(directions {w.kind} from:(where "Disc" Mover) to:(last To))', "(directions Forward bySite:True)", *round_about, *at_random,
    )  # fmt: skip


def _way(w):
    """A direction that does not depend on the piece, for rules that take no others."""
    round_about = ["CW", "CCW", "In", "Out", "Rotational"] if "concentric" in w.board else []
    return w.one("", "", "Orthogonal", "Adjacent", "Diagonal", "All", "N", "E", "OffDiagonal", *round_about)


def _target(w, about):
    """A condition for a piece to be taken."""
    site = f"({about})"
    return w.one(
        f"(is Enemy (who at:{site}))",
        f"(is Enemy (who at:{site}))",
        f"(is Enemy (who at:{site}))",
        f"(is Occupied {site})",
        f"(is Friend (who at:{site}))",
        f"(not (is Friend (who at:{site})))",
        f"(or (is Empty {site}) (is Enemy (who at:{site})))",
        f"(is Next (who at:{site}))",
        f"(and (is Enemy (who at:{site})) (not (is In {site} (sites ToClear))))",
        f"(is In {site} (sites ToClear))",
        f"(is In {site} (last Between))",
        f"(> 2 (value Piece at:{site}))",
        "(is Pending)",
        f"(and (is Occupied {site}) (!= {site} (last To)))",
        w.condition(about),
    )


def _apply(w, about, share):
    """The effect on a site, in this share of all cases."""
    if w.chance.random() >= share:
        return ""
    return f"(apply {w.maybe(0.2, 'if:' + w.condition(about))} {_effect(w, about)})"


def _effect(w, about):
    """Something that happens to a site."""
    if w.depth > 1 or w.chance.random() < 0.7:
        return _simple_effect(w, about)
    w.depth += 1
    effect = _composed_effect(w, about)
    w.depth -= 1
    return effect


def _simple_effect(w, about):
    site = f"({about})"
    simple = [
        f"(remove {site})",
        f"(remove {site})",
        f"(remove {site} at:EndOfTurn)",
        f"(remove {site} at:EndOfTurn)",
        f"(remove {site} count:{w.one(1, 2)})",
        f"(remove (sites Around {site}))",
        f"(remove (sites Around {site}) at:EndOfTurn)",
        f"(set State at:{site} {w.one(0, 1)})",
        f"(fromTo (from {site}) (to (from)))",
        f"(fromTo (from {site}) (to (last To)))",
        "(addScore Mover 1)",
        f'(set Var "e1" (+ (* 100 {site}) (+ (* 10 (from)) (+ 2 (between)))))',
        f'(add (piece "Rock0") (to {site}))',
        f'(claim (piece "{w.one("Disc", "Ball") if w.players == 1 else "Ball2"}") (to {site}))',
        f"(remove {_site(w)} {w.maybe(0.6, 'at:EndOfTurn')})",
        f"(remove (sites Occupied by:Next) at:EndOfTurn count:{w.one(1, 2)})",
    ]
    if not w.no_chance:
        simple += [
            f"(set Value at:{site} {w.one(0, 1, 3)})",
            f"(set Pending (sites Around {site}))",
            f"(swap Pieces {site} (last To))",
            f'(promote {site} (piece "{w.one("Disc", "Ball")}") Mover)',
            f"(take Control of:Next by:Mover at:{site})",
            *([f"(flip {site})"] * 3 * w.flips),
        ]
    if w.style == "stack":
        simple += [
            f"(remove {site} level:{w.one(0, 1)})",
            f"(remove {site} level:(- (size Stack at:{site}) 1))",
            f"(remove {site} level:0 at:EndOfTurn)",
            f'(add (piece "Rock0") (to {site}) stack:True)',
            f"(fromTo (from {site}) (to (from)) stack:True)",
        ]
    return w.one(*simple)


def _composed_effect(w, about):
    if w.chance.random() < 0.3:
        return _capture(w, f"({about})")
    if w.chance.random() < 0.15:
        return _by_the_way(w)
    first, second = _effect(w, about), _effect(w, about)
    return w.one(
        f"(and {first} {second})",
        f"(and {first} {second})",
        f"(if {w.condition(about)} {first} {second})",
        f"(append (and {first} {second}))",
        f"(forEach Site (sites Around ({about})) (if {w.condition('site')} (remove (site))))",
        f"(priority {{ (if {w.condition(about)} {first}) {second} }})",
        f"(seq {{ {first} {second} }})",
        f"(allCombinations {first} {second})",
        f"(forEach Player (if (is In (player) (players Enemy)) {first}))",
        f"(do {first} next:{second})" if w.looks_ahead and not w.no_chance else second,
    )


def _by_the_way(w):
    """A move that nobody chooses."""
    move = _other(w, "")
    for word in ("Step", "Slide", "Leap", "Shoot", "Select"):
        move = move.replace(f"(move {word}", f"({word.lower()}")
    return move.replace("(move (from)", "(fromTo (from)")


def _capture(w, start=None):
    """A capture around a site."""
    inside = start is not None
    start = start or w.one("(last To)", "(last To)", "(last To)", "(from)", "(to)", _site(w))
    kind = w.one(w.kind, w.kind, w.kind, "Cell", "Vertex", "Edge")
    from_ = w.one("", "", f"(from {start})", f"(from {start})", f"(from {kind} {start})", "(from)")
    if inside:
        from_ = f"(from {start})"
    then = w.maybe(0.2, f"(then {_follow_up(w)})")
    taken = w.maybe(0.9, "if:" + _target(w, "between"))
    over = f"(between {w.maybe(0.4, _length(w))} {taken} {_apply(w, 'between', 0.4)})"
    friend = "(to if:" + w.one("(is Friend (who at:(to)))", "(is Mover (who at:(to)))", w.condition("to")) + ")"
    aimed = f"(to if:{_target(w, 'to')} {_apply(w, 'to', 0.5)})"
    neighbours = w.one("", "", "Orthogonal", "Adjacent", "Diagonal", "All")
    except_ = w.maybe(0.4, f"except:{w.number()}")
    with_ = w.maybe(0.3, "with:" + w.one(f'(piece "{_named(w, "Disc", 1)}")', f'(piece "{_named(w, "Ball", 1)}")', '(piece (id "Disc" Mover))'))
    ways = _ways(w)
    return w.one(
        f"(custodial {from_} {_way(w)} {over} {friend} {then})",
        f"(custodial {from_} {_way(w)} {over} {friend} {then})",
        f"(intervene {from_} {_way(w)} {w.maybe(0.4, f'(between {_length(w)})')} {aimed} {then})",
        f"(surround {from_} {neighbours} {over} {friend} {except_} {with_} {then})",
        f"(enclose {from_} {_ways(w)} {over} {w.maybe(0.3, 'numException:' + w.number())} {then})",
        f"(enclose {from_} {_ways(w)} {over} {then})",
        f"(directional (from (last To)) {_ways(w)} {aimed} {then})",
        f"(push {from_} {ways or 'N'} {then})",
        f"(attract {from_} {_way(w)} {then})",
        w.one("(custodial)", "(intervene)", "(surround)", "(enclose)", "(attract)", f"(enclose {w.kind})"),
    )


def _follow_up(w):
    """What comes after a capture."""
    simple = ["(addScore Mover 1)", '(set Var "f1" (+ (last To) (+ 2 (between))))', "(remove (last To))"]
    if w.depth > 1:
        return w.one(*simple)
    w.depth += 1
    capture, hop = _capture(w), _hop(w, "hop", start="(from (last To))")
    w.depth -= 1
    return w.one(*simple, capture, f"(if (can Move {hop}) (addScore Next 1))")


def _go_on(w):
    """When a turn goes on."""
    return w.one("(is Even (count Moves))", f"(can Move {_hop(w, 'hop', start='(from (last To))')})", "(is Odd (to))")


def _site(w):
    """A single site, which is seldom in a hand."""
    site = w.site()
    return "(last To)" if "handSite" in site and w.chance.random() < 0.8 else site


def _question(w):
    """A number that depends on hops and captures."""
    capture = w.one(_capture, _capture, lambda w: _hop(w, "hop", start=f"(from {_site(w)})"))(w)
    if w.own_moves:
        # Java never finishes to load a piece whose own moves look at the moves of all pieces.
        owner, hop = w.one("Mover", "Next"), _hop(w, "hop", start="(from (site))")
        hops = f"(forEach Site (sites Occupied by:{owner} {w.on_board}) {hop})"
    else:
        hops = f"(forEach Piece {w.on_board} {_hop(w, 'hop')})"
    what = w.one('(id "Disc" Mover)', "(id Mover)")
    threat = yes_or_no(f"(is Threatened {what} at:{_site(w)} {hops})")
    threats = [threat] if w.looks_ahead else []
    return w.one(
        f"(count Sites in:(sites Between {capture}))",
        f"(count Sites in:(sites Between {capture}))",
        f"(count Sites in:(sites To {capture}))",
        f"(max (array (sites To {capture})))",
        f"(max (array (sites From {capture})))",
        yes_or_no(f"(can Move {capture})"),
        yes_or_no(f"(can Move {hops})"),
        *threats,
        "(count Sites in:(sites ToClear))",
        "(count Sites in:(last Between))",
        "(max (array (sites ToClear)))",
        "(+ (* 100 (last From)) (last To))",
        "(count MovesThisTurn)",
        "(+ (count Pieces Mover) (* 10 (count Pieces Next)))",
    )
