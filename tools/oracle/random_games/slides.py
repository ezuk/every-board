"""Random games of pieces that step, slide, leap and shoot, and of the rules that pick among such moves."""

from words import STYLES, alone, ask, yes_or_no

__all__ = ["STYLES", "write"]

# Boards with room to move: what they are made from, the kind of site in use, and the number of those sites.
BOARDS = [
    ("(square 5)", "Cell", 25),
    ("(square 4)", "Cell", 16),
    ("(square 4 diagonals:Alternating)", "Vertex", 16),
    ("(square 4)", "Edge", 24),
    ("(rectangle 2 7)", "Cell", 14),
    ("(rectangle 1 9)", "Cell", 9),
    ("(hex 3)", "Cell", 19),
    ("(hex Triangle 5)", "Cell", 15),
    ("(tri 4)", "Vertex", 10),
    ("(tiling T488 2)", "Cell", 5),
    ("(tiling T3636 2)", "Vertex", 30),
    ("(square 4 pyramidal:True)", "Vertex", 30),
    ("(concentric {4 8})", "Vertex", 12),
    ("(concentric {8 8 8})", "Cell", 24),
    ("(remove (square 5) cells:{6 12 17})", "Cell", 22),
]
FACINGS = "N E S W NE SE SW NW NNE ENE ESE SSE SSW WSW WNW NNW".split()
RELATIVE = (
    "Forward Backward Leftward Rightward Forwards Backwards Leftwards Rightwards "
    "FL FLL FLLL FR FRR FRRR BL BLL BLLL BR BRR BRRR"
).split()
ABSOLUTE = "N E S W NE SE SW NW NNE SSE U D UNE DSW CW CCW In Out".split()
# Java crashes in some rules when the last move was a pass, which has no place.
LAST_TO, LAST_FROM = "(max 0 (last To))", "(max 0 (last From))"
FAMILIES = "Orthogonal Diagonal Adjacent All OffDiagonal Rotational SameLayer Upward Downward".split()


def write(w, name):
    """The text of a game."""
    graph, w.kind, w.size = w.one(*BOARDS)
    # Java throws dice from its clock when it looks ahead, so games with luck do not look ahead.
    w.luck = w.chance.random() < 0.15
    w.dice = w.luck and w.chance.random() < 0.6
    # Whether rules may draw by chance. After a roll Java does that on a copy.
    w.draws = w.luck and not w.dice
    # Whether a turn goes on until all dice are used.
    w.every_die = w.dice and w.chance.random() < 0.5
    use = "" if w.kind == "Cell" else f"use:{w.kind}"
    questions = [] if w.luck else [_question(w) for _ in range(w.one(0, 1, 2))]
    again = "(if (not (all DiceUsed)) (moveAgain))" if w.every_die else ""
    after = " ".join([*ask(questions), _refill(w), w.maybe(0.3, _after(w)), again])
    main, spare = _main(w), _spare(w)
    both = w.one(f"(priority {{ {main} {spare} }}", f"(or {{ {main} {spare} }}", f"(or {main} {spare}")
    rest = w.maybe(0 if w.luck else 0.2, "(if (no Moves Next) (result Mover Win))")
    text = f"""(game "{name}" (players {_players(w)})
 (equipment {{ (board {graph} {{ {" ".join(_tracks(w))} }} {use})
  (regions "AllTracks" {{0}}) {"(hand Each size:2)" if w.style == "hand" else ""} {"(dice d:4 num:2)" if w.dice else ""}
  {_pieces(w)} }})
 (rules (meta {{ (passEnd NoEnd) {_meta(w, main + after)} }}) (start {{ {_start(w)} }})
  (play {both} (then (and {{ {after} }}))))
  (end {{ (if (>= (count Moves) 150) (result Mover Win)) {rest} }})))
"""
    return alone(text) if w.players == 1 else text


# ---------------------------------------------------------------------- what the game is made from


def _players(w):
    """The number of players, or players who face somewhere, which turns all their pieces."""
    if w.chance.random() < 0.7:
        return w.players
    return "{" + " ".join(f"(player {w.one(*FACINGS[:8])})" for _ in range(w.players)) + "}"


def _tracks(w):
    """A closed track, one that crosses itself, one for each player and one with bumps."""
    ring = w.chance.sample(range(w.size), min(w.size, 8))
    yield f'(track "Ring" {{ {_list(ring)} }} loop:True)'
    crossed = [*ring[:3], ring[0], *ring[4:]]
    yield f'(track "Crossed" {{ {_list(crossed)} }} {w.maybe(0.5, "directed:True")})'
    for player in range(1, w.players + 1):
        own = w.chance.sample(range(w.size), min(w.size, 6))
        yield f'(track "Own{player}" {{ {_list(own)} }} P{player})'
    if w.size > 5:
        yield f'(track "Bumps" {{ {_list([ring[0], ring[1], ring[1], *ring[2:5], ring[4]])} }} loop:True)'


def _list(numbers):
    return " ".join(map(str, numbers))


def _pieces(w):
    """Pieces that carry their own rules, some of which face somewhere."""
    disc, ball = _own_rule(w), _own_rule(w)
    if w.chance.random() < 0.5 and w.players > 1:
        faces = [w.one(*FACINGS[:8]) for _ in range(w.players)]
        discs = " ".join(f'(piece "Disc" P{player} {face} {disc})' for player, face in enumerate(faces, 1))
    else:
        discs = f'(piece "Disc" Each {w.maybe(0.6, w.one(*FACINGS))} {disc})'
    star = f'(piece "Star" Shared {w.maybe(0.5, "N")} {_own_rule(w)})'
    return f'{discs} (piece "Ball" Each {ball}) (piece "Rock" Neutral {w.maybe(0.3, _own_rule(w))}) {star}'


def _own_rule(w):
    return _motion(w, _here, 2)


def _start(w):
    """Some pieces for everyone, a few of them turned or in some state."""
    free = w.chance.sample(range(w.size), w.size)
    rules = []
    for player in range(1, w.players + 1):
        for piece in ("Disc", "Ball"):
            for _ in range(1 if w.size < 13 else 2):
                if len(free) > w.size // 3:
                    rules.append(f'(place "{piece}{player}" {free.pop()} {_condition_of_piece(w)})')
    rules.append(f'(place "Rock0" {free.pop()})')
    if free and w.chance.random() < 0.4:
        rules.append(f'(place "Star" {free.pop()} {_condition_of_piece(w)})')
    if w.style == "stack":
        for _ in range(2):
            items = " ".join(f'"{w.one("Disc", "Ball")}{w.chance.randint(1, w.players)}"' for _ in range(3))
            rules.append(f"(place Stack items:{{ {items} }} {free.pop() if free else 0})")
    elif w.style == "hand":
        for player in (1, 2):
            rules.append(f'(place "Disc{player}" (handSite P{player}) count:3)')
            rules.append(f'(place "Ball{player}" (handSite P{player} 1) count:2)')
    elif w.style == "team":
        first, second = w.one(("P1 P3", "P2 P4"), ("P1 P4", "P2 P3"))
        rules.append(f"(set Team 1 {{{first}}}) (set Team 2 {{{second}}})")
    return " ".join(rules)


def _condition_of_piece(w):
    return " ".join([w.maybe(0.2, "state:1"), w.maybe(0.3, f"rotation:{w.chance.randint(0, 7)}")])


def _meta(w, rules):
    if w.style == "swap":
        return "(swap)"
    if "allCombinations" in rules:
        # Java shares parts of these moves. Trying them out one after the other changes its position.
        return ""
    repeat = w.one("Positional", "PositionalInTurn", "Situational", "SituationalInTurn", "")
    return "" if w.luck else w.maybe(0.2, f"(no Repeat {repeat})")


def _refill(w):
    """Keeps the board from running empty, or full, and stacks from growing without end."""
    return """(if (< 24 (count Pieces All)) (remove (sites Occupied by:Next) count:2))
   (if (> 2 (count Pieces Next)) (add (piece (id "Disc" Next)) (to (max (array (sites Empty))))))
   (if (> 3 (count Sites in:(sites Empty))) (remove (sites Occupied by:Neutral)))
   (if (> 2 (count Sites in:(sites Empty))) (remove (sites Occupied by:Next)))"""


# ---------------------------------------------------------------------- which moves there are


def _mine(w):
    """The sites of the mover's pieces. Java crashes when a piece slides from a hand."""
    return f"(sites Occupied by:Mover {'container:0' if w.style == 'hand' else ''})"


def _spare(w):
    """What is left when the pieces cannot move."""
    mine, some = _mine(w), w.maybe(0.5, f"if:(= 0 (% (to) {w.one(3, 5)}))")
    return w.one(
        f"(move (from {mine}) (to (sites Empty) {some}))",
        f'(move Add (piece (id "{w.one("Disc", "Ball")}" Mover)) (to (sites Empty) {some}))',
        f"(move Select (from {mine}) (then (set Rotation (to (last To)) next:True)))",
    )


def _main(w):
    if w.dice:
        first = "(if (or (all DiceUsed) (not (is Prev Mover))) (roll))" if w.every_die else "(roll)"
        return f"(do {first} next:{_picked(w, _each_die, w.one(0, 0, 1))})"
    if w.chance.random() < 0.15:
        return _motion(w, _there, 2)
    return _picked(w, _each_piece, w.one(0, 1, 1, 2))


def _on_a_copy(w, rule):
    """A rule that Java plays on a copy, where all chance comes from outside the game."""
    draws, w.draws = w.draws, False
    text = rule()
    w.draws = draws
    return text


def _picked(w, rule, depth):
    """A rule that picks among the moves of others. `rule` writes those."""
    if depth == 0:
        return rule(w)

    def inner():
        return _picked(w, rule, depth - 1)

    then = w.maybe(0.3, _then(w))
    rules = [
        lambda: f"(or {inner()} {inner()} {then})",
        lambda: f"(and {{ {inner()} {inner()} {inner()} }} {then})",
        lambda: f"(if {w.condition('last To')} {inner()} {w.maybe(0.7, inner())} {then})",
        lambda: f"(priority {inner()} {inner()} {then})",
        lambda: f"(priority {{ {inner()} {inner()} {inner()} }} {then})",
        lambda: f"(firstMoveOnTrack {_track(w)} {_on_track(w)} {then})",
        lambda: f"(allCombinations {inner()} {_quiet(w)} {then})",
        lambda: f"(allCombinations {inner()} {_effect(w, _at_last, 1)} {then})",
        lambda: f"(append {inner()} {then})",
        lambda: _on_a_copy(w, lambda: f"(seq {{ {_quiet(w)} {inner()} }})"),
        lambda: f"(forEach Site {w.sites()} {_motion(w, _at_site, 1)} {w.maybe(0.5, 'noMoveYet:' + inner())} {then})",
        lambda: f"(forEach Value {w.one('min:1 max:3', '(values Remembered)', '(array {2 1 2})')} "
        f"{_motion(w, _by_value, 1)} {then})",
        lambda: f"(forEach Player (forEach Piece {w.maybe(0.5, _motion(w, _here, 1))} (player (player))) {then})",
        lambda: f"(forEach (players {w.one('All', 'NonMover', 'Ally', 'Enemy')}) "
        f"(forEach Piece (player (player))) {then})",
        lambda: f"(forEach Team (forEach (team) (forEach Piece (player (player)))) {then})",
        lambda: f"(forEach Level {w.maybe(0.3, w.kind)} {w.site()} {w.one('', 'FromTop', 'FromBottom')} "
        f"{_motion(w, _at_level, 1)} {then})",
        lambda: f"(forEach Group {w.maybe(0.2, w.kind)} {w.maybe(0.5, w.one(*FAMILIES[:4]))} "
        f"{w.maybe(0.7, 'if:' + w.condition('to'))} {_motion(w, _in_group, 1)} {then})",
        lambda: f"(forEach Direction {_from_last(w)} {_ways(w)} {_looking(w)} {then})",
    ]
    if not w.luck:
        rules += [lambda: f"{_looking_ahead(w, inner)} {then})"] * 12
    return w.one(*rules)()


def _looking_ahead(w, inner):
    """A rule that tries moves out before it allows them, up to what follows from it."""
    after = "ifAfterwards:" + w.one(
        "(is Even (count Pieces Mover))",
        "(is Odd (last To))",
        "(not (is Threatened (last To)))",
        "(!= (count Pieces Next) 2)",
        "(can Move (forEach Piece))",
        "(is Empty 0)",
    )
    by_value = w.one("", "", "withValue:True", "withValue:False", "withValue:(is Mover P1)")
    # A player alone always has the next turn, so Java would try out the whole rest of the game.
    longest = "Moves" if w.players > 1 else "Captures"
    return w.one(
        lambda: f"(max {longest} {by_value} {inner()}",
        lambda: f"(max Captures {by_value} {inner()}",
        lambda: f"(max Distance {w.maybe(0.6, _track(w))} {inner()}",
        lambda: f"(do {inner()} {after}",
        lambda: f"(do {_quiet(w)} next:{inner()} {w.maybe(0.5, after)}",
        lambda: f"(avoidStoredState {inner()}",
    )()


def _track(w):
    """The name of a track, and whose it is."""
    return w.one('"Ring"', '"Crossed"', '"Own" Mover', '"Own1" P1', '"Own1"', '"Own2" P2', '"Own" Next')


def _on_track(w):
    return w.one(
        _motion(w, _at_site, 1),
        "(if (is Mover (who at:(site))) (move Select (from (site))))",
        f"(if (is Mover (who at:(site))) {_motion(w, _at_site, 1)})",
    )


def _each_die(w):
    """`(forEach Die ...)` in one of its forms. The dice say how far pieces go, or which can."""
    far = "(between (exact (pips)) if:True)"
    rule = w.one(
        f"(forEach Piece (move Slide {w.maybe(0.5, _ways(w))} {far} {_to(w, 1)}))",
        f"(forEach Piece (move Slide {w.one('"Ring"', '"Crossed"', '"Own1"')} {far} {_to(w, 1)}))",
        f"(forEach Piece (if (is Even (pips)) {_motion(w, _here, 1)} {w.maybe(0.5, _motion(w, _here, 1))}))",
        f"(move (from {_mine(w)}) (to (sites Empty) if:(is Odd (+ (to) (pips)))) {w.maybe(0.3, _then(w))})",
    )
    test = w.one("(!= (pips) 0)", "(!= (pips) 0)", "(is Even (pips))")
    combined = w.maybe(0.4, w.one("combined:True", "combined:True", "combined:(is Mover P1)"))
    double = w.maybe(0.4, w.one("replayDouble:True", "replayDouble:True", "replayDouble:(is Mover P1)"))
    return f"(forEach Die {w.maybe(0.2, '0')} {combined} {double} if:{test} {rule} {w.maybe(0.3, _then(w))})"


def _each_piece(w):
    """`(forEach Piece ...)` in one of its forms."""
    if w.style == "hand" and w.chance.random() < 0.25:
        hand = w.one("container:(mover)", "container:(mover)", "container:1", '{"Disc" "Ball"} "Hand2"')
        goal = f"(move (from) (to (sites Empty)) {w.maybe(0.3, _then(w))})"
        return f"(forEach Piece {hand} {w.one(goal, goal, '(move Step (to if:True))')})"
    kind = w.maybe(0.2, f"on:{w.kind}")
    item = w.maybe(0.3, w.one('"Disc"', '"Ball"', '{"Ball" "Disc"}', '{"Rock"}', '"Star"'))
    box = w.one("container:0", "container:0", '"Board"' if item else "container:0")
    box = w.maybe(0.95 if w.style == "hand" else 0.1, box)
    rule = w.maybe(0.35, _motion(w, _here, 2))
    who = w.maybe(0.35, w.one("Mover", "Next", "Prev", "P1", "P2", "Neutral", "Shared", "All", "Each",
                              "(player (next))", "(player 1)", "(player (mover))"))  # fmt: skip
    top = w.maybe(0.5 if w.style == "stack" else 0.1, w.one("top:True", "top:True", "top:False"))
    return f"(forEach Piece {kind} {item} {box} {rule} {who} {top} {w.maybe(0.2, _then(w))})"


def _looking(w):
    """The last arguments of `(forEach Direction ...)`: how far it looks and what it does there."""
    reach = w.maybe(0.6, _between(w, w.maybe(0.6, "if:" + _over(w)), alone=True))
    goal = w.one(
        f"(to if:{_where(w, 'to')} (apply (set Var \"v6\" (+ (* 100 (var \"v6\")) (to)))))",
        "(move Select (from (to)))",
        f"(move (from) (to (to) if:{_where(w, 'to')}))",
        _motion(w, _to_from, 1),
    )
    return f"{reach} {goal}"


# ---------------------------------------------------------------------- how a piece moves


def _motion(w, start, depth):
    """A rule for the moves of a piece. `start` writes where it stands."""
    if depth > 1 and w.chance.random() < 0.25:
        first, second = _motion(w, start, depth - 1), _motion(w, start, depth - 1)
        return w.one(
            f"(or {first} {second} {w.maybe(0.3, _then(w))})",
            f"(or {{ {first} {second} {_motion(w, start, 1)} }})",
            f"(and {first} {second})",
            f"(if {w.condition('from')} {first} {second} {w.maybe(0.3, _then(w))})",
            f"(priority {{ {first} {second} }})",
            f"(append (or {first} {second}))",
        )
    return "(move " + _travel(w, start, depth, chosen=True) + ")"


def _effect(w, start, depth):
    """The same as a consequence."""
    text = _travel(w, start, depth, chosen=False)
    return f"({text[0].lower()}{text[1:]})"


def _travel(w, start, depth, chosen):
    kinds = [_step, _step, _slide, _slide, _slide, _leap, _leap, _shoot]
    then = w.maybe(0.35 if depth > 0 else 0, _then(w, depth))
    return f"{w.one(*kinds)(w, start(w), depth)} {then}"


def _step(w, start, depth):
    if w.chance.random() < 0.1:
        start = f"(from {_mine(w)} {w.maybe(0.5, 'if:' + w.condition('from'))})"
    return f"Step {start} {w.maybe(0.8, _ways(w))} {_to(w, depth, needed=True)} {_stack(w)}"


def _slide(w, start, depth):
    way = w.one('"Ring"', '"Crossed"', '"Own1"', '"Bumps"', '"AllTracks"') if w.chance.random() < 0.25 else ""
    way = way or w.maybe(0.8, _ways(w))
    between = w.maybe(0.6, _between(w, w.maybe(0.5, "if:" + _over(w))))
    return f"Slide {start} {way} {between} {w.maybe(0.6, _to(w, depth))} {_stack(w)}"


def _leap(w, start, depth):
    walks = ["{F F R F}", "{F F L F}", "{F}", "{F F}", "{F R F}", "{L F F}", "{R F L F}", "{F F F L F}", "{L}"]
    walk = " ".join(w.chance.sample(walks, w.one(1, 2, 2, 3)))
    forward = w.maybe(0.3, w.one("forward:True", "forward:(is Mover P1)", "forward:False"))
    turned = w.maybe(0.3, w.one("rotations:False", "rotations:(is Even (from))", "rotations:True"))
    return f"Leap {start} {{ {walk} }} {forward} {turned} {_to(w, depth, needed=True)}"


def _shoot(w, start, depth):
    what = w.one('(piece "Rock0")', '(piece (id "Rock0"))', "(piece (mover))", '(piece "Ball1" state:1)')
    way = w.maybe(0.7, w.one(*ABSOLUTE, *FAMILIES))
    between = w.maybe(0.2, _between(w, "if:" + _over(w)))
    onto = w.maybe(0.7 if w.kind == "Cell" else 1, _to(w, depth, needed=True))
    return f"Shoot {what} {start} {way} {between} {onto}"


def _stack(w):
    return w.maybe(0.35 if w.style == "stack" else 0.03, w.one("stack:True", "stack:True", "stack:False"))


# Where a piece starts, for the rules that say it in different ways.


def _here(w):
    kind = w.maybe(0.2, w.kind)
    level = w.one("level:(level)", "level:0", "level:1", "level:(- 0 1)", "level:(- 0 2)")
    test = f"if:{w.condition('from')}"
    return w.one(
        "", "", "", f"(from {kind})", f"(from {kind} {test})",
        f"(from {kind} (from) {test})",
        f"(from {level})" if w.style == "stack" else "",
        f"(from {level} {test})" if w.style == "stack" else "",
    )  # fmt: skip


def _there(w):
    site = w.one("(last To)", f"(max (array {_mine(w)}))", "0", "(last From)")
    return w.one(f"(from {site})", f"(from {site} if:{w.condition('from')})")


def _at_site(w):
    return w.one("(from (site))", "(from (site) if:(is Mover (who at:(from))))", "(from (to))")


def _by_value(w):
    return w.one("(from (value))", f"(from (max (array {_mine(w)})) if:(is Odd (value)))")


def _at_level(w):
    return w.one(f"(from {LAST_TO} level:(level))", f"(from {LAST_TO} level:(level) if:(is Even (level)))")


def _in_group(w):
    return w.one("(from (max (array (sites))))", "(from (regionSite (sites) index:0) if:(> (count Sites in:(sites)) 1))")


def _at_last(w):
    return w.one("(from (last To))", "(from (last To))", "(from (to))", "(from (last From))")


def _to_from(w):
    return w.one("(from (to))", "(from (from))")


def _from_last(w):
    return w.one("", f"(from {LAST_TO})", f"(from {LAST_TO})", f"(from {w.kind} {LAST_TO})")


def _ways(w, depth=2):
    """Directions in one of their forms."""
    if depth > 0 and w.chance.random() < 0.2:
        first, second = _ways(w, depth - 1), _ways(w, 0)
        by_chance = f"(directions Random {first} num:{w.one(1, 2, 9)})"
        return w.one(
            f"(union {first} {second})",
            f"(difference {first} {second})",
            f"(if {w.condition('from')} {first} {second})",
            by_chance if w.draws else f"(union {second} {first})",
        )
    of = w.maybe(0.4, "of:" + w.one("Orthogonal", "Adjacent", "All", "Diagonal", "OffDiagonal"))
    by_site = w.maybe(0.2, w.one("bySite:True", "bySite:True", "bySite:False"))
    several = " ".join(w.chance.sample(RELATIVE, 2))
    absolute = " ".join(w.chance.sample(ABSOLUTE + FAMILIES[:3], w.one(2, 3)))
    sites = w.one(f"from:{LAST_FROM} to:{LAST_TO}", f"from:(from) to:{LAST_TO}", f"from:0 to:{LAST_TO}")
    return w.one(
        w.one(*FAMILIES),
        w.one(*FAMILIES[:4]),
        w.one(*ABSOLUTE),
        w.one(*RELATIVE),
        w.one(*RELATIVE[:4]),
        w.one("SameDirection", "OppositeDirection"),
        f"(directions {{ {absolute} }})",
        f"(directions {{ {several} }} {of} {by_site})",
        f"(directions {w.one(*RELATIVE, 'SameDirection', 'OppositeDirection')} {of} {by_site})",
        f"(directions {of or 'of:Orthogonal'} {by_site})",
        f"(directions {w.kind} {sites})",
    )


def _range(w):
    if w.draws and w.chance.random() < 0.3:
        return w.one("(exact (value Random (range 1 3)))", "(range (value Random (range 0 2)) 3)")
    return w.one("(range 1 2)", "(range 2 3)", "(exact 1)", "(exact 2)", "(min 2)", "(max 2)", "(max 1)",
                 "(exact (mover))", "(range 1 (count Pieces Mover))", "(range 0 1)")  # fmt: skip


def _between(w, test, alone=False):
    reach = w.maybe(0.7, _range(w))
    if alone:
        return f"(between {reach} {test})"
    trail = w.maybe(0.15, "trail:" + w.one("(mover)", "(what at:(from))", '(id "Rock0")'))
    effect = w.maybe(0.25, w.one(
        "(apply (remove (between)))",
        "(apply if:(is Enemy (who at:(between))) (remove (between)))",
        "(apply (set Var \"v4\" (+ (* 100 (between)) (to))))",
        "(apply if:(is Occupied (between)) (set State at:(between) 1))",
    ))  # fmt: skip
    # Java pays no attention to what is before and after.
    return f"(between {w.maybe(0.05, 'before:1')} {reach} {w.maybe(0.05, 'after:1')} {test} {trail} {effect})"


def _over(w):
    """What a slide may pass over."""
    return w.one(
        "(is Empty (between))",
        "(not (is Mover (who at:(between))))",
        "(or (is Empty (between)) (is Enemy (who at:(between))))",
        "(is Even (between))",
        "(!= (between) (to))",
        "(is In (between) (sites Board))",
        "(or (= (between) (from)) (is In (between) (sites Empty)))",
    )


def _where(w, about):
    """Where a move may end. Mostly on empty sites, so that pieces are left to play with."""
    site = f"({about})"
    return w.one(
        f"(is Empty {site})",
        f"(is Empty {site})",
        f"(or (is Empty {site}) (is Enemy (who at:{site})))",
        f"(is Enemy (who at:{site}))",
        f"(not (is Friend (who at:{site})))",
        "True",
        w.condition(about),
    )


def _to(w, depth, needed=False):
    """`(to ...)`. Java needs its condition in most rules."""
    test = f"if:{_where(w, 'to')}" if needed or w.chance.random() < 0.8 else ""
    # Java pays no attention to these.
    unused = w.one("(last To)", "level:1", "(rotations N)", "(sites Empty) level:(level) (rotations {N E})")
    test = f"{w.maybe(0.05, unused)} {test}"
    if depth == 0 or w.chance.random() < 0.4:
        return f"(to {test} (apply (remove (to))))" if w.chance.random() < 0.3 else f"(to {test})"
    return f"(to {test} (apply {w.maybe(0.5, 'if:' + _where(w, 'to'))} {_side_effect(w, depth)}))"


def _side_effect(w, depth):
    return w.one(
        "(remove (to))",
        "(remove (to))",
        "(remove (from))" if w.style == "stack" else "(remove (to))",
        '(add (piece (id "Rock0")) (to (from)))',
        "(set State at:(from) (% (+ 1 (from)) 3))",
        "(set Var \"v2\" (+ (* 100 (from)) (to)))",
        "(and (remove (to)) (set Var \"v3\" (between)))",
        "(moveAgain)",
        _effect(w, lambda w: "(from (to))", 0),
        "(forEach Direction (from (to)) Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to)))))",
    )


def _then(w, depth=1):
    return f"(then {_after(w, depth)} {w.maybe(0.05, 'applyAfterAllMoves:True')})"


def _after(w, depth=1):
    """What follows from a move."""
    again = f"(if (and {w.condition('last To')} (< (count MovesThisTurn) {w.one(1, 2)})) (moveAgain))"
    return w.one(
        again,
        again,
        "(set Var \"v1\" (+ (* 100 (from)) (to)))",
        "(set Var \"v1\" (+ (* 100 (last From)) (+ (last To) (level))))",
        "(set Rotation (to (last To)) next:True)",
        "(set Rotation (to (last To)) previous:True)",
        "(set State at:(last To) (- 1 (% (state at:(last To)) 2)))",
        "(remember State)",
        "(remember Value (last To))",
        _effect(w, _at_last, 0) if depth > 0 else "(set Counter)",
        _on_a_copy(w, lambda: f"(do (set Counter) next:{_effect(w, _at_last, 0)})") if depth > 0 else "(set Counter)",
        _on_a_copy(w, lambda: f"(seq {{ {_quiet(w)} {_quiet(w)} }})") if depth > 0 else "(set Counter)",
        "(while (< 3 (count Pieces Next)) (remove (max (array (sites Occupied by:Next)))))",
    )


def _quiet(w):
    """Moves of the first part of a turn that touch little."""
    return w.one(
        "(set Counter)",
        "(set Var \"v5\" (count Moves))",
        "(remove (last To))",
        "(set State at:(last To) 1)",
        _effect(w, _at_last, 0),
    )


# ---------------------------------------------------------------------- questions


def _question(w):
    """A question whose answer Java finds without listing all moves."""
    threat = w.one("", '(id "Disc" Mover)', "(what at:(last To))")
    where = w.one(f"at:{LAST_TO}", f"at:{LAST_TO}", f"in:{_mine(w)}")
    one = _motion(w, _at_last, 1)
    few = f"(forEach Piece {w.one('"Star"', '"Ball"', 'on:' + w.kind)} {_motion(w, _here, 1)})"
    rule = w.one(_each_piece(w), _picked(w, _each_piece, 1), one, one, few, f"(if {w.condition('last To')} {few})")
    return yes_or_no(w.one(
        f"(can Move {rule})",
        f"(can Move {rule})",
        f"(is Threatened {threat} {where} {w.maybe(0.5, _each_piece(w))})",
        f"(is Threatened {threat} {where} {few})",
        "(no Moves Next)",
        "(no Moves Mover)",
    ))  # fmt: skip
