"""Random questions about sets of sites and places near others, on every kind of board and of site."""

import itertools
import re

import words
from words import ask, placing_game, yes_or_no

__all__ = ["STYLES", "write"]

# Besides the shared styles: pieces that move, pieces on every kind of site, no fixed board, hidden pieces,
# edges that cross, tracks, and pieces that cover several sites.
STYLES = (*words.STYLES, "move", "mixed", "boardless", "hidden", "graph", "track", "large")

BOARDS = [
    ("(board (rectangle 1 9))", "Cell"),
    ("(board (rectangle 5 3))", "Cell"),
    ("(board (square 4) use:Vertex)", "Vertex"),
    ("(board (square 3))", "Cell"),
    ("(board (square Diamond 3))", "Cell"),
    ("(board (brick 3))", "Cell"),
    ("(board (quadhex 2))", "Cell"),
    ("(board (hex Star 2))", "Cell"),
    ("(board (hex Rectangle 3 4))", "Cell"),
    ("(board (tri Diamond 3))", "Cell"),
    ("(board (tri Hexagon 2) use:Vertex)", "Vertex"),
    ("(board (concentric Square rings:2) use:Vertex)", "Vertex"),
    ("(board (concentric {1 4 8}))", "Cell"),
    ("(board (wedge 4) use:Vertex)", "Vertex"),
    ("(board (remove (square 4) cells:{5 6}))", "Cell"),
    ("(board (rotate 45 (square 3)))", "Cell"),
    ("(board (merge (rectangle 1 3) (shift 1 1 (square 2))))", "Cell"),
    ("(board (dual (square 4)) use:Vertex)", "Vertex"),
    ("(board (tiling T33434 1) use:Edge)", "Edge"),
    ("(mancalaBoard 2 5)", "Vertex"),
    ("(board (square 4 pyramidal:True) use:Vertex)", "Vertex"),
    ("(board (square 5 pyramidal:True) use:Vertex)", "Vertex"),
    ("(board (spiral turns:3 sites:24) use:Vertex)", "Vertex"),
    ("(board (celtic 3))", "Cell"),
    ("(board (hex Limping 3))", "Cell"),
    ("(board (regular 6) use:Vertex)", "Vertex"),
    ("(board (tiling T3636 2))", "Cell"),
    ("(board (tiling T4612 1))", "Cell"),
    ("(board (tiling T333333_33434 1) use:Vertex)", "Vertex"),
    ("(board (subdivide (tiling T31212 1) min:4))", "Cell"),
    ("(board (skew 0.4 (square 4)))", "Cell"),
    ("(board (add (square 3) edges:{{{0 0} {1.5 -1}} {{1.5 -1} {3 0}}}))", "Cell"),
    ("(board (hole (square 5) (poly {{1.5 1.5} {1.5 3.5} {3.5 3.5} {3.5 1.5}})))", "Cell"),
]
ELEMENTS = ("Cell", "Vertex", "Edge")
RELATIONS = ("Orthogonal", "Adjacent", "Diagonal", "All", "OffDiagonal")
# Boards without cells.
OPEN = re.compile(r"concentric (Square|\{4 8)|wedge")
RELATIVE = ("Forward", "Backward", "Forwards", "FL", "Leftward", "BRR", "Rightwards")


def write(w, name):
    """The text of a game."""
    text = _text(w, name)
    # Java crashes in this set of sites if a game with a board can have pieces on corners or edges too.
    crowded = w.style != "boardless" and ("Vertex" in text or "Edge" in text)
    return text.replace("(sites Playable)", "(sites Empty)") if crowded else text


def _text(w, name):
    # Whether there are moves already, and whether the questions are part of one.
    w.begun = w.asking = True
    # Java tries winning moves with random numbers that nobody can repeat, so the ends of a game with
    # such questions do not draw any.
    w.winning = w.chance.random() < 0.4
    # Java crashes when a stack hides an empty site, so few games have both.
    w.levels = w.style != "hidden" or w.chance.random() < 0.2
    own = {"mixed": _mixed, "graph": _graph, "track": _track, "boardless": _boardless, "large": _large}
    if w.style in own:
        return _with_start(w, own[w.style](w, name))
    if w.chance.random() < 0.5:
        w.board, w.kind = w.one(*BOARDS)
    if w.style == "move":
        return _with_start(w, _moving(w, name))
    count = 5 if w.style in ("hand", "stack") else 10
    rules = _rules(w, count)
    text = placing_game(w, name, rules, _equipment(w))
    text = _with_more_ends(w, _with_more_moves(w, _with_start(w, text)))
    return words.alone(text) if w.players == 1 else text


def _rules(w, count):
    """What happens after a move: the marks that sets of sites read, and the questions."""
    questions = [yes_or_no(_condition(w)) if w.chance.random() < 0.25 else _number(w) for _ in range(count)]
    rules = ask(questions)
    marks = [f"(set Pending {_spot(w)})", f"(set Pending {_region(w)})", f"(set State at:(last To) {w.one(1, 2)})"]
    if w.style == "hidden":
        to, what = w.one("Mover", "Next", "P1", "P2", "All"), w.maybe(0.5, "What")
        marks += [f"(set Hidden {what} at:{_spot(w)} {w.maybe(0.7, w.one('True', 'False'))} to:{to})"] * 4
    rules.insert(0, w.one(*marks))
    if w.chance.random() < 0.3:
        rules.append(f"(if {w.one('(is Even (count Pieces All))', '(< (count MovesThisTurn) 2)', '(is Even (to))')} (moveAgain))")
    for _ in range(w.one(0, 1, 2)):
        rules.insert(w.chance.randrange(1, len(rules)), _loop(w))
    w.asking = False
    rules.append(f'(set Var "later" 0 (then (set Var "later" (+ (var "later") (+ (array {_region(w)}))))))')
    w.asking = True
    return rules


def _loop(w):
    """Adds up the sites that a rule goes through."""
    count = '(set Var "loop" (+ (* 3 (% (var "loop") 1000)) (+ (site) (to))))'
    return w.one(
        f"(forEach Site {_region(w)} {count})",
        f"(forEach Site {_region(w)} (if {_condition(w, 'site')} {count}))",
        f"(forEach Site {_region(w)} {count} noMoveYet:{count})",
    )


def _with_more_moves(w, text):
    """The game with some moves that go to a set of sites."""
    if w.kind == "Edge" or w.chance.random() < 0.5:
        return text
    w.asking = False
    more = w.one(
        f'(move Add (piece (id "Disc" Mover)) (to (intersection {_region(w)} (sites Empty))))',
        f'(move Add (piece (id "Disc" Mover)) (to (intersection {_region(w)} (sites Empty))))',
        f"(move (from (intersection {_region(w)} (sites Occupied by:Mover))) (to (intersection {_region(w)} (sites Empty))))",
        f"(move (from (sites Occupied by:Mover)) (to (intersection {_region(w)} (sites Empty))))",
        f"(forEach Piece (move Step (to if:(and (is Empty (to)) (is In (to) {_region(w, 1)})))))",
        f"(move Remove (intersection {_region(w)} (sites Occupied by:Next)))",
    )
    more = f"(if (< 3 (count Moves)) {more})"
    w.asking = True
    before, after = text.split("(play ", 1)
    moves, ends = after.split(")\n  (end", 1)
    return f"{before}(play (or {moves} {more}))\n  (end{ends}"


def _with_more_ends(w, text):
    """The game with a question at the end of each turn."""
    if w.chance.random() < 0.5:
        return text
    end = f"(if (and (< {w.one(15, 25)} (count Moves)) {_ending(w)}) (result Mover Win))"
    before, after = text.rsplit("(end ", 1)
    return f"{before}(end {{ {end} {after[:-4]} }})))\n"


def _ending(w):
    """A question at the end of a turn."""
    w.asking = False
    question = _condition(w)
    while w.winning and "Random" in question:
        question = _condition(w)
    w.asking = True
    return question


def _with_start(w, text):
    """The game with stones on a set of sites, and other costs and phases."""
    if w.chance.random() < 0.5:
        return text
    w.begun = False
    # Java does not prepare the sites of these rules, so most sets of sites crash in there.
    where = [f"at:{_some(w)}", "to:(sites {1 3 0})", "to:(sites Corners)", "to:(sites Outer)", f"to:(sites Around {_some(w)})"]
    rules = [
        f"(set {w.one('Cost', 'Phase')} {w.one(0, 1, 2, 5)} {w.one('', w.kind)} {w.one(*where)})"
        for _ in range(w.one(0, 1, 1, 2))
    ]
    if w.is_pyramid and w.style == "plain":
        rules += ['(place "Disc1" {0 1 4 5 6})', '(place "Disc2" {2 3 7})']
    elif w.kind != "Edge" and "(start" not in text:
        rules.append(f'(place "Rock0" {_inside(w, _region(w))})')
    w.begun = True
    if "(start { " in text:
        return text.replace("(start { ", f"(start {{ {' '.join(rules)} ", 1)
    return text.replace("\n  (play ", f"\n  (start {{ {' '.join(rules)} }})\n  (play ", 1) if rules else text


def _equipment(w):
    """Regions with and without owners, and maps."""
    w.begun = False
    listed = [f'(regions "Yard" {_named(w)})', f'(regions "Field" {{{_named(w)} {_on_board(w)}}})']
    for player in range(1, w.players + 1):
        listed.append(f'(regions "Home" P{player} {_named(w)})')
        listed.append(w.maybe(0.3, f'(regions "Home2" P{player} {{{_named(w)} {_on_board(w)}}})'))
    listed.append(w.maybe(0.3, f"(regions Neutral {_named(w)})"))
    pairs = " ".join(f"(pair {key} {_spot(w)})" for key in w.chance.sample(range(9), 4))
    owned = " ".join(f"(pair P{player} {_spot(w)})" for player in range(1, w.players + 1))
    maps = [f'(map "Goal" {{{pairs}}})', f'(map "Owned" {{{owned}}})', "(map {1 2 3} {4 5 6})"]
    w.chance.shuffle(maps)
    w.begun = True
    return " ".join([*listed, *maps])


def _named(w):
    """A set of sites for a named region. Java only takes those with sites that the board has."""
    return _on_board(w) if w.chance.random() < 0.4 else _inside(w, _region(w))


def _inside(w, several):
    """Those of the sites that the board has."""
    return f"(intersection {several} (sites Board))"


# Places.


def _spot(w):
    """A site on the board, or almost always."""
    if not w.begun:
        return _some(w)
    if w.style == "mixed":
        return _safe(w)
    return w.one("(last To)", "(last To)", "(last To)", "(to)", "(from)", _some(w), _some(w), "(centrePoint)")


def _safe(w):
    """A site that is sure to be on the board, for rules that crash in Java without one."""
    if not w.begun:
        return _some(w)
    if w.style == "mixed":
        # The last site can be of another kind, with a number that others do not have.
        return w.one("(% (last To) 4)", "(% (last To) 4)", "(max 0 (% (to) 4))", _some(w))
    return w.one("(max 0 (last To))", "(max 0 (last To))", "(last To)", "(max 0 (to))", _some(w))


def _some(w):
    """A site that every board has, of every kind."""
    return w.one("0", "1", "2", "3")


def _place(w):
    """A site that can also be in a hand or nowhere."""
    if not w.begun:
        return _spot(w)
    return w.one(
        _spot(w), _spot(w), w.site(), "(last From)", "(+ (last To) 1)", f"(ahead {_safe(w)} {_heading(w)})",
        f"(regionSite {_region(w, 0)} index:{w.one(0, 1, 2)})", '(where "Disc" Next)', '(where "Ball" Mover)',
    )  # fmt: skip


def _heading(w):
    """One direction. Java cannot turn round on rings."""
    relative = RELATIVE if w.begun and "concentric" not in w.board else ()
    return w.one("N", "E", "S", "W", "NE", "SW", "Orthogonal", "Diagonal", *relative)


def _onwards(w):
    """The site some steps further the way of the last move, or back. Java crashes if it went nowhere."""
    steps = w.maybe(0.6, "steps:" + w.one("0", "1", "2", "3"))
    ahead = f"(ahead {w.site_type()} {_safe(w)} {steps} {w.one('SameDirection', 'OppositeDirection')})"
    return f"(if (and (!= (last From) (last To)) (!= (from) (to))) {ahead} -2)"


def _directions(w):
    """Some directions."""
    own = ["(directions Forwards)", "(directions {FR FL})"] if w.style == "move" and w.begun else []
    return w.one(w.directions(), "Orthogonal", "Adjacent", "Diagonal", "OffDiagonal", "E", "NW", *own)


def _any_kind(w):
    """A kind of site. Conditions about sites of another kind can make Java crash, so most are of one."""
    others = ELEMENTS[1:] if OPEN.search(w.board) else ELEMENTS
    return w.one("", "", "", w.kind, w.kind, w.kind, *others)


def _corner(w):
    """A corner of the board."""
    return _some(w) if w.kind == "Edge" else _safe(w)


def _of_kind(w, kind):
    """A site of this kind."""
    return _safe(w) if kind in ("", w.kind) else _some(w)


def _step(w):
    """A step that says which sites are next to each other."""
    return w.one(
        "(step Orthogonal (to if:(is Empty (to))))",
        "(step (to if:(is Empty (to))))",
        "(step Adjacent (to if:True))",
        "(step Diagonal (to if:(is Even (to))))",
        "(step (directions {N E}) (to if:(!= (to) 3)))",
    )


def _walk(w):
    return "{" + " ".join(w.one("F", "F", "R", "L") for _ in range(w.one(1, 2, 3, 4))) + "}"


# Sets of sites.


def _region(w, deep=2):
    """A set of sites, made of others up to this depth."""
    if not deep:
        return _on_board(w) if w.chance.random() < 0.5 or not w.begun else w.sites()
    pick = w.one(_combined, _combined, _near, _near, _of_play, _of_play, None)
    return pick(w, _region(w, deep - 1)) if pick else _on_board(w)


def _combined(w, one):
    two, three = _region(w, 1 if w.chance.random() < 0.3 else 0), _region(w, 0)
    number = w.one("1", "2", "(mover)") if w.begun else "1"
    return w.one(
        f"(union {one} {two})",
        f"(union {{{one} {two} {three}}})",
        f"(intersection {one} {two})",
        f"(intersection {{{one} {two}}})",
        f"(difference {one} {two})",
        f"(difference {one} {_spot(w)})",
        f"(if {_condition(w, deep=0)} {one} {two})",
        f"(if {_condition(w, deep=0)} {one})",
        f"(expand {_inside(w, one)} {w.maybe(0.5, 'steps:' + number)} {w.one('', *RELATIONS[:4], 'N')} {w.site_type()})",
        f"(expand origin:{_safe(w)} {w.maybe(0.5, 'steps:' + number)} {w.one('', *RELATIONS[:4])})",
        f"(forEach {one} if:{_condition(w, 'site', deep=0)})",
        f"(forEach of:{one} (sites Around (site) {w.one('', 'Orthogonal', 'if:(!= (to) 3)')}))",
        f"(forEach (players All {w.maybe(0.5, 'if:(!= (player) 2)')}) (sites Occupied by:Player))",
    )


def _on_board(w):
    """Sites that depend on nothing but the board."""
    kind = _any_kind(w)
    row, column = f"(row {kind} of:{_some(w)})", f"(column {kind} of:{_some(w)})"
    # Java crashes if there is no such column, layer or phase.
    layers = ["0", f"(layer of:{_some(w)} {kind})"] if w.style != "boardless" else []
    words_ = ("Board", "Top", "Bottom", "Left", "Right", "Inner", "Outer", "Perimeter", "Corners", "Centre")
    return w.one(
        *[f"(sites {word} {kind})" for word in w.chance.sample(words_, 4)],
        f"(sites Row {kind} {w.one('0', '1', '2', '7', row)})",
        f"(sites Column {kind} {w.one('0', '1', column)})",
        f"(sites Phase {kind} {w.one('0', '1', f'(phase {kind} of:{_some(w)})')})",
        *[f"(sites Layer {kind} {layer})" for layer in layers],
        f"(sites Side {kind} {w.one('N', 'E', 'S', 'W', 'NE', 'SW')})",
        w.one('(sites {"A1" "B2"})', '(sites "A2")', f'(sites {kind} {{"A1" "B1"}})'),
        "(sites {0 3 1})",
        "(sites (array {5 2}))",
        f"(sites {{{_spot(w)} (coord row:1 column:1)}})",
    )


def _near(w, several):
    """Sites near others."""
    near = w.one("", "Own", "Enemy", "NotOwn", "NotEnemy", "Empty", "NotEmpty") if w.begun else ""
    distance = w.maybe(0.3, "distance:" + w.one("1", "2", "3", "(mover)" if w.begun else "2"))
    if_ = w.maybe(0.4, "if:" + _condition(w, deep=0))
    itself = w.maybe(0.3, w.one("includeSelf:True", "includeSelf:False"))
    ways = w.one("", *RELATIONS, "N", "SE")
    stop = w.maybe(0.4, "stop:" + _condition(w, deep=0) + w.maybe(0.5, " stopIncluded:True"))
    included = w.maybe(0.4, "included:True")
    relation = w.one("", *RELATIONS)
    ends = f"from:{_spot(w)} {w.maybe(0.3, 'fromIncluded:True')} to:{_spot(w)} {w.maybe(0.3, 'toIncluded:True')}"
    owner = w.maybe(0.5, w.one("Mover", "Next", "P1", "All")) if w.begun else ""
    return w.one(
        f"(sites Around {w.site_type()} {_spot(w)} {near} {distance} {ways} {if_} {itself})",
        f"(sites Around {w.site_type()} {_inside(w, several)} {near} {distance} {ways} {if_} {itself})",
        f"(sites Direction from:{_safe(w)} {_directions(w)} {included} {stop} {distance} {w.site_type()})",
        f"(sites Direction from:{_inside(w, several)} {_directions(w)} {included} {stop} {distance})",
        f"(sites LineOfSight {w.one('', 'Empty', 'Farthest', 'Piece')} at:{_safe(w)} {_directions(w)})",
        f"(sites Distance {w.site_type()} {relation} from:{_spot(w)} {_bounds(w)})",
        f"(sites Distance {_step(w)} {w.maybe(0.2, 'newRotation:1')} from:{_spot(w)} {w.range()})",
        f"(sites Between {_directions(w)} {w.site_type()} {ends} {w.maybe(0.3, 'cond:' + _condition(w, 'between', deep=0))})",
        _elsewhere(w, distance, ways, itself, included, relation),
        _incident(w, owner),
        f"(sites {w.site_type()} {_safe(w)} {{{_walk(w)} {_walk(w)}}} {w.maybe(0.4, w.one('rotations:True', 'rotations:False'))})",
        f"(sites {{(ahead {_safe(w)} {w.maybe(0.5, 'steps:2')} {_heading(w)})}})",
    )


def _bounds(w):
    """Numbers of steps up to a limit. Java counts to a billion if there is none."""
    return w.range().replace("(min 2)", "(range 2 9)")


def _elsewhere(w, distance, ways, itself, included, relation):
    """Sites near others of any kind, whether pieces go there or not."""
    kind = _any_kind(w)
    at, other = _of_kind(w, kind), _of_kind(w, kind)
    return w.one(
        f"(sites Around {kind} {at} {distance} {ways} {itself})",
        f"(sites Direction from:{at} {_directions(w)} {included} {distance} {kind})",
        f"(sites Distance {kind} {relation} from:{at} {_bounds(w)})",
        f"(sites Between {_directions(w)} {kind} from:{at} to:{other})",
        f"(expand origin:{at} {w.one('', *RELATIONS[:4])} {kind})",
        f"(sites {{(ahead {kind} {at} {_heading(w)}) {other}}})",
    )


def _incident(w, owner):
    """Sites that touch another, of any kinds."""
    of = _any_kind(w) or w.kind
    return f"(sites Incident {w.one(*ELEMENTS)} of:{of} at:{_of_kind(w, of)} {owner})"


def _of_play(w, others):
    """Sites that depend on the game in progress."""
    kind = w.site_type()
    options = [
        f"(sites Empty {kind})",
        '(sites "Yard")' if w.begun else "(sites Empty)",
        "(sites Occupied by:All)",
        f"(sites Occupied by:{w.role()} {_which(w)} {w.maybe(0.2, 'top:False')} {w.maybe(0.3, 'on:' + w.kind)})",
    ]
    if not w.begun:
        return w.one(*options)
    player = w.one("Mover", "Next", "P1", "P2", "Prev")
    special = {
        "hidden": f"(sites Hidden {w.maybe(0.4, 'What')} {w.site_type()} to:{w.one('Mover', 'Next', 'P1', 'P2')})",
        "track": _on_track(w),
        "boardless": w.one("(sites Playable)", "(sites LineOfPlay)", f"(sites Support {w.maybe(0.7, w.number())})"),
    }
    return w.one(
        *options,
        *[special.get(w.style, "(sites Pending)")] * 5,
        w.sites(),
        # Java never gets to the end of this question in what follows a move.
        "(sites LastTo)" if not w.asking else "(last Between)",
        "(last Between)",
        f"(sites State {w.one(0, 1, 2)})",
        f"(sites Random {w.maybe(0.8, others)} {w.maybe(0.5, 'num:2')})",
        f"(sites {player} {w.maybe(0.6, w.one(*NAMES[:2]))})",
        f"(sites {w.one(*NAMES)})",
        '(sites Start (piece (what at:(last To))))',
        f"(sites {w.one('From', 'To')} {_moves(w, others)})",
        "(sites Playable)" if w.kind == "Cell" and w.style != "mixed" else "(sites ToClear)",
        # Java crashes if the player is always the same.
        f"(sites Side {_any_kind(w)} {w.one('Mover', 'Next', '(player (next))') if w.players > 1 else 'Mover'})",
        _in_hand(w) if w.style == "hand" else "(sites ToClear)",
        f"(sites Support {w.maybe(0.7, w.number())})",
        f"(sites Winning {w.one('Mover', 'Next')} (add (to (sites Empty))))" if w.winning else "(last Between)",
        _pattern(w) if w.kind == "Cell" else "(sites Pending)",
        _levels(w) if w.levels else "(sites Pending)",
    )


def _which(w):
    """Which pieces a rule is about."""
    return w.one("", "", 'component:"Disc"', f"component:{PIECES}", 'components:{"Ball" "Disc"}')


def _in_hand(w):
    """Sites of hands."""
    hand = w.one("Hand", "Hand1", "Hand2")
    return w.one(
        f"(sites Hand {w.one('Mover', 'Next', 'P1', 'P2', 'Shared')})",
        f"(sites Occupied by:{w.role()} container:{w.one('(mover)', '1', '2', '0')} {_which(w)})",
        f'(sites Occupied by:{w.role()} container:"{hand}")',
        f"(sites Empty Cell {w.one('1', '(mover)')})",
        "(sites {(handSite Mover) (handSite Next 1) 2})",
    )


def _pattern(w):
    """Sites whose pieces make a pattern."""
    whats = w.maybe(0.4, w.one('what:(id "Disc" Mover)', f'whats:{{{PIECES} (id "Disc" Next)}}'))
    return f"(sites Pattern {_walk(w)} {w.maybe(0.6, 'from:' + _safe(w))} {whats})"


def _levels(w):
    """Levels of a stack."""
    at = "(handSite Mover)" if w.style == "hand" and w.chance.random() < 0.5 else _safe(w)
    return f"(forEach Level at:{at} {w.one('', 'FromTop', 'FromBottom')} {_level_if(w)})"


PIECES = '(id "Ball" Mover)'
NAMES = ('"Home"', '"Home2"', '"Yard"', '"Field"')


def _level_if(w):
    start = w.one("0", "1", f"(if {_fixed(w)} 1 0)")
    return w.maybe(0.6, f"if:{_level_test(w)}") + w.maybe(0.3, f" startAt:{start}")


def _level_test(w):
    """A question about the level."""
    return w.one("(= (who at:(last To) level:(level)) (mover))", "(is Even (level))", "(< (level) 2)")


def _moves(w, others):
    """Moves whose ends are a set of sites."""
    return w.one(
        f"(step (from {_spot(w)}) {w.one('', 'Orthogonal')} (to if:(is Empty (to))))",
        f"(forEach Piece (step (to if:{_condition(w, deep=0)})))",
        f"(slide (from {_spot(w)}))",
        f"(add (to {others}))",
        f"(hop (from {_safe(w)}) (between if:(is Occupied (between))) (to if:(is Empty (to))))",
    )


# Questions.


def _piece_test(w):
    """A question about the place of a piece that is counted. Java does not prepare these rules, so those that
    ask for some regions crash, and those that look for a piece look for it on a cell.
    """
    around = f"(sites Around {_some(w)} {w.one('', 'Own', 'Enemy', 'NotEmpty')})"
    piece = w.one(
        "(is Occupied (site))", "(= (who at:(site)) (mover))", "(= 1 (state at:(site)))", "(= (what at:(site)) (what at:0))",
        "(= 0 (size Array (array (forEach Level at:(site)))))", '(= (site) (where "Disc" Mover))',
    )  # fmt: skip
    return w.one(
        piece, piece,
        _fixed(w), _fixed(w), _fixed(w), "(is Even (site))", f"(!= (site) {_safe(w)})", f"(is In (site) {around})",
        "(is In (site) (sites Occupied by:Mover))", f"(< (row of:(site)) {w.one(1, 2)})", "(= 0 (phase of:(site)))",
        f"(< 1 (count Steps {_safe(w)} (site)))", f"(is Related Adjacent (site) {_safe(w)})",
    )  # fmt: skip


def _fixed(w):
    """A question that Java only answers once, when it compiles the game."""
    around = f"(sites Around {_some(w)} {w.one('Own', 'Enemy', 'NotEmpty')})"
    incident = f"(sites Incident {w.kind} of:{w.kind} at:{_some(w)} {w.one('P1', 'Next', 'Neutral')})"
    return w.one(
        "(is Enemy P1)", "(is Friend P2)", f"(is Visited {_some(w)})", f"(is In {_some(w)} {around})",
        f"(is In {_some(w)} {incident})", f"(< 1 (count Sites in:{around}))", f"(is Even (max (array {incident})))",
    )  # fmt: skip


def _condition(w, about="to", deep=1):
    """A yes or no question about the site that `about` names."""
    site = f"({about})"
    if not w.begun:
        return w.one(f"(is Even {site})", f"(!= {site} 3)", f"(is Empty {site})", f"(< {site} 7)",
                     f"(is In {site} (sites Corners))", f"(is Occupied {site})")  # fmt: skip
    last = _safe(w)
    simple = [
        w.condition(about).replace("(last To)", last),
        w.condition(about).replace("(last To)", last),
        f"(is In {site} {_region(w, 0) if deep else _on_board(w)})",
        f"(is In {site} (sites {w.one(*NAMES)}))",
        f"(is In {site} (sites {w.one('Mover', 'P1', 'Next')} {w.one('', *NAMES[:2])}))",
        f"(= 1 (value Random (range 1 {w.one(2, 3)})))",
        f"(< 1 (count Steps {last} {site}))",
        f"(= {w.one(0, 1)} (phase of:{site}))",
        f"(= (row of:{site}) (row of:{last}))",
        _fixed(w),
    ]
    if not deep:
        return w.one(*simple)
    one, two = _region(w, 1), _region(w, 1)
    return w.one(
        *simple,
        f"(is In {_place(w)} {one})",
        f"(is In {_place(w)} {one})",
        f"(= {one} {two})",
        f"(!= {one} {two})",
        f"(all Sites {one} if:{_condition(w, 'site', deep=0)})",
        f"(no Pieces Mover in:{one})",
        f"(is Related {w.one(*RELATIONS)} {_safe(w)} {_inside(w, one)})",
        f"(is Related {w.one(*RELATIONS)} {_safe(w)} {_safe(w)})",
    )


def _number(w):
    """A question whose answer is a number."""
    one = _region(w)
    if w.chance.random() < 0.55:
        return w.one(
            f"(+ (array {one}))",
            f"(+ (array {one}))",
            f"(count Sites in:{one})",
            f"(max (array {one}))",
            f"(size Array (array {one}))",
            f"(regionSite {one} index:{w.one(0, 1, 2, 3)})",
            f"({w.one('max', 'min', '+')} {_results(w, one)})",
        )
    return _of_place(w) if w.chance.random() < 0.6 else _count(w)


def _results(w, one):
    """The list of what a rule gives for pairs of sites."""
    rule = w.one("(+ (* 10 (from)) (to))", "(row of:(from))", "(what at:(to))", "(count Steps (from) (to))")
    return f"(results from:{one} to:{w.one(_spot(w), _region(w, 0))} {rule})"


def _of_place(w):
    """A number about places."""
    kind = _any_kind(w)
    count = w.maybe(0.5, "steps:" + w.one("0", "1", "2", "3", "(mover)"))
    line = w.one("row", "column", "phase")
    state = w.maybe(0.3, f"state:{w.one(0, 1)}")
    owner = w.one("Mover", "Next", "P1", "Neutral", "(mover)", "(next)")
    piece = w.one('"Disc"', '"Ball"')
    levels = f"at:{_safe(w)} {w.maybe(0.5, w.one('fromTop:True', 'fromTop:False'))}"
    if w.levels and w.chance.random() < (0.3 if w.style == "stack" else 0.1):
        return w.one(
            f"(where Level {piece} {owner} {levels})",
            f"(where Level (id {piece} {w.one('Mover', 'Next')}) {levels})",
            "(last LevelTo)",
        )
    return w.one(
        f"(ahead {w.site_type()} {_safe(w)} {count} {_heading(w)})",
        f"(ahead {_safe(w)} {count} {w.one(*RELATIONS)})",
        *[_onwards(w)] * (4 if w.style == "move" else 0),
        f"({line} {kind} of:{_of_kind(w, kind)})",
        f"(layer of:{_of_kind(w, kind)} {kind})",
        f"(centrePoint {kind})",
        f"(coord {kind} {w.one('row:1 column:2', 'row:0 column:(mover)')})",
        f'(coord {w.site_type()} "{w.one("A1", "B2", "C1", "Z9")}")',
        f"(mapEntry {w.maybe(0.6, w.one(*MAPS))} {w.one(_place(w), _place(w), 'Mover', 'Next', 'P1')})",
        f"(where {piece} {owner} {state} {w.site_type()})",
        f"(where (what at:{_spot(w)}))",
        f"(cost {w.kind} {w.one('at:' + _safe(w), 'in:' + _inside(w, _region(w, 1)))})",
        f"(regionSite {_region(w, 1)} index:{w.one('0', '1', '(mover)')})",
        f"(edge {_corner(w)} {_corner(w)})",
        f"(last {w.one('To', 'From')} {w.maybe(0.5, 'afterConsequence:True')})",
        f"(handSite {w.one('Mover', 'Next', 'P1')} {w.maybe(0.5, w.one('0', '1'))})" if w.style == "hand" else "(to)",
        f"(arrayValue (array {_region(w, 1)}) index:0)",
    )


MAPS = ('"Goal"', '"Owned"', '"Goal2"')


def _count(w):
    """Things that are counted."""
    relation = w.one("", *RELATIONS)
    kind = _any_kind(w)
    who = w.one("who:Mover", "who:P1", "who:All", "who:Next", 'what:(id "Disc" Mover)')
    if_ = w.maybe(0.5, "if:" + _piece_test(w))
    of = w.one("", "Mover", "Next", "P1", "All", "Neutral", "of:(next)")
    inside = w.maybe(0.6, f"in:{_region(w, 1)}")
    on_board = _region(w, 0)
    on_track = [f"(count StepsOnTrack {_whose_track(w)} {_spot(w)} {_spot(w)})"] * 5
    high = w.one("(max (array (sites Occupied by:All)))", "(max (array (sites Occupied by:Mover)))", _safe(w))
    return w.one(
        *(on_track if w.style == "track" else []),
        *([f"(count SitesPlatformBelow at:(max 0 {high}) {who})"] * 6 if w.is_pyramid else []),
        f"(count Steps {w.site_type()} {relation} {_spot(w)} {_spot(w)})",
        f"(count Steps {w.site_type()} {relation} {_spot(w)} {_region(w, 1)})",
        f"(count Steps {_step(w)} {w.maybe(0.2, 'newRotation:1')} {_spot(w)} {_spot(w)})",
        f"(count {w.one('Rows', 'Columns', 'Cells', 'Vertices')} {w.maybe(0.3, kind)})",
        f"(count Value {w.number()} in:{w.one(f'(array {on_board})', _results(w, on_board))})",
        f"(count {w.one('Turns', 'Moves', 'MovesThisTurn', 'Players', 'Active')})",
        f"(count Sites at:{'(- (mover) 1)' if w.style == 'hand' else '0'})",
        f"(count Orthogonal {kind} at:{_of_kind(w, kind)})",
        f"(count SitesPlatformBelow at:{_safe(w)} {who})" if w.kind != "Edge" else "(count Vertices)",
        f"(count Pieces {of} {w.maybe(0.3, '\"Disc\"')} {inside} {if_})",
        f"(count {w.site_type()} {w.one('at:' + _spot(w), 'in:' + _inside(w, _region(w, 1)))})",
        _stack(w) if w.levels else "(count Turns)",
    )


def _stack(w):
    """Pieces of stacks that are counted."""
    where = w.one(f"at:{_safe(w)}", f"to:{_inside(w, _region(w, 1))}")
    stop = w.maybe(0.3, f"stop:{_level_test(w)}")
    way = w.one("", "FromTop", "FromBottom")
    return f"(count Stack {way} {w.site_type()} {where} {w.maybe(0.6, 'if:' + w.one(w.condition(), _level_test(w)))} {stop})"


# Whole games of the other styles.


def _game(w, name, board, pieces, play, start="", more=""):
    """The text of a game with regions and maps."""
    end = f"(if (no Moves {'Next' if w.players > 1 else 'Mover'}) (result Mover Win))"
    if w.chance.random() < 0.5:
        end = f"(if (and (< {w.one(20, 40)} (count Moves)) {_ending(w)}) (result Mover Win)) {end}"
    text = f"""(game "{name}" (players {w.players})
 (equipment {{ {board} {_equipment(w)} {more}
  {pieces} }})
 (rules {f"(start {{ {start} }})" if start else ""}
  (play {play})
  (end {{ {end} }})))
"""
    return words.alone(text) if w.players == 1 else text


def _then(w, count, *more):
    return "(then (and { " + " ".join([*more, *_rules(w, count)]) + " }))"


def _moving(w, name):
    """Pieces that look different ways, and step, slide and hop about."""
    then = _then(w, 8)
    remove = w.one("(apply (remove (to)))", "(apply if:(is Enemy (who at:(to))) (remove (to)))")
    to = f"(to if:(not (is Friend (who at:(to)))) {remove})"
    ways = w.one("", "Orthogonal", "All", "Forwards", "(directions {Forward FL FR})", "Diagonal")
    single = w.maybe(0.5, w.one("(directions {Forward Backward})", "Orthogonal"))
    moves = w.chance.sample(
        [
            f"(move Step {ways} {to} {then})",
            f"(move Step {to} {then})",
            f"(move Slide {single} (between (exact 1) if:(is Empty (between))) (to if:(is Empty (to))) {then})",
            f"(move Slide {single} {to} {then})",
            f"(move Hop {single} (between if:(is Occupied (between)) (apply (remove (between)))) (to if:(is Empty (to))) {then})",
        ],
        3,
    )
    sides = ["N", "S", "E", "W"]
    w.chance.shuffle(sides)
    look = w.chance.random() < 0.5
    pieces = " ".join(
        f'(piece "Disc{player}" P{player} {"" if look else sides[player - 1]} (or {{ {" ".join(moves)} }}))'
        for player in range(1, w.players + 1)
    )
    pieces = f'{pieces} (piece "Ball" Each) (piece "Rock" Neutral)'
    more = f'(move Add (piece {w.one("(id \"Disc\" Mover)", "(id \"Ball\" Mover)")}) (to (sites Empty)) {then})'
    play = f"(if (< (count Moves) {w.one(6, 10)}) {more} (or (forEach Piece) (move Pass)))"
    text = _game(w, name, w.board, pieces, play)
    if look:
        facing = " ".join(f"(player {side})" for side in sides[: w.players])
        text = text.replace(f"(players {w.players})", f"(players {{{facing}}})", 1)
    return text


def _mixed(w, name):
    """Pieces on cells, corners and edges at the same time."""
    w.board = w.one("(board (square 3))", "(board (hex 2))", "(board (tri 3))", "(board (square 3) use:Vertex)")
    w.kind = "Vertex" if "Vertex" in w.board else "Cell"
    then = _then(w, 10)
    pieces = w.one('(piece (id "Disc" Mover))', '(piece {(id "Disc" Mover) (id "Ball" Next) (id "Rock0")})')
    moves = " ".join(f"(move Add {pieces} (to {kind} (sites Empty {kind})) {then})" for kind in ELEMENTS)
    return _game(w, name, w.board, DISCS, f"(or {{ {moves} }})")


DISCS = '(piece "Disc" Each) (piece "Ball" Each) (piece "Rock" Neutral)'


def _boardless(w, name):
    """Pieces that make the board as they are placed."""
    w.board, w.kind = f"(boardless {w.one('Square', 'Hexagonal', 'Triangular')} {w.one(9, 11)})", "Cell"
    pieces = w.one('(piece (id "Disc" Mover))', '(piece {(id "Disc" Mover) (id "Ball" Next)})')
    where = w.one("Playable", "Playable", "LineOfPlay")
    play = f"(move Add {pieces} (to (sites {where})) {_then(w, 8)})"
    start = w.maybe(0.3, '(place "Rock0" (centrePoint))')
    return _game(w, name, w.board, DISCS, play, start)


def _large(w, name):
    """Pieces that cover several cells."""
    w.board, w.kind = w.one(("(board (square 5))", "Cell"), ("(board (rectangle 4 6))", "Cell"), ("(board (hex 3))", "Cell"))
    shapes = w.chance.sample(["{F}", "{F F}", "{F R F}", "{F L F R F}", "{{F} {R F}}", "{{F F} {F R F}}"], 2)
    pieces = " ".join(f'(tile "{piece}" Each {shape})' for piece, shape in zip(("Disc", "Ball"), shapes, strict=True))
    state = w.maybe(0.6, f"state:{w.one('(% (count Moves) 4)', '1', '2')}")
    what = w.one('(id "Disc" Mover)', '(id "Ball" Mover)')
    play = f"(move Add (piece {what} {state}) (to (sites Empty)) {_then(w, 8, _covered(w))})"
    if w.chance.random() < 0.5:
        play = f"(or {play} (move Remove (sites Occupied by:Next) {_then(w, 4)}))"
    return _game(w, name, w.board, f'{pieces} (piece "Rock" Neutral)', play)


def _covered(w):
    """Adds up the sites that a piece covers."""
    at = w.one("(last To)", "(max 0 (last To))", "(max (array (sites Occupied by:Mover)))", _some(w))
    return f'(set Var "covered" (+ (* 3 (% (var "covered") 1000)) (+ (array (sites LargePiece at:{at})))))'


def _graph(w, name):
    """Edges that cross each other, drawn and rubbed out."""
    corners = "{0 0} {4 0} {5 3} {2 5} {-1 3}"
    pairs = list(itertools.combinations(range(5), 2))
    whole = f"(graph vertices:{{{corners}}} edges:{{{' '.join(f'{{{a} {b}}}' for a, b in pairs)}}})"
    w.board = w.one(f"(board {whole} use:Edge)", "(board (complete (hex 1)) use:Edge)", "(board (square 3) use:Edge)")
    w.kind = "Edge"
    then = _then(w, 6, *_crossing(w))
    pieces = w.one('(piece (id "Disc" Mover))', '(piece {(id "Disc" Mover) (id "Ball" Next) (id "Rock0")})')
    play = f"(move Add {pieces} (to Edge (sites Empty Edge)) {then})"
    if w.chance.random() < 0.5:
        play = f"(or {play} (move Remove Edge (sites Occupied by:{w.one('Next', 'Mover', 'All')} on:Edge) {then}))"
    return _game(w, name, w.board, DISCS, play)


def _crossing(w):
    who = w.one("Mover", "Next", "P1", "All", "Shared", "Neutral", "Each")
    crossing = f"(+ (array (sites Crossing at:(last To) {who})))"
    return [f'(set Var "crossing" (+ (* 3 (% (var "crossing") 1000)) {crossing}))']


def _track(w, name):
    """Pieces that run along tracks with dice."""
    w.players = 2
    ways = w.chance.sample(TRACKS, 2)
    closed = [w.maybe(0.5, "loop:True") for _ in range(3)]
    tracks = w.one(
        f'(track "Track" {ways[0]} {closed[0]})',
        f'{{(track "Track1" {ways[0]} {closed[0]} P1) (track "Track2" {ways[1]} {closed[1]} P2)}}',
        f'{{(track "Track" {ways[0]} {closed[0]}) (track "Track1" {ways[1]} {closed[1]} P1 directed:True) '
        f'(track "Track2" {ways[1]} {closed[2]} P2)}}',
    )
    w.board, w.kind = f"(board (square 4) {tracks})", "Cell"
    then = _then(w, 8)
    run = f"(move (from (sites Occupied by:Mover)) (to {_run(w)} (apply (remove (to)))) {then})"
    enter = f'(move Add (piece (id "Disc" Mover)) (to (sites Empty)) {then})'
    play = f"(do (roll) next:(or {run} {enter}))"
    text = _game(w, name, w.board, DISCS, play, more="(dice d:3 num:1)")
    if w.chance.random() < 0.5:
        few = f"(> 2 (count Pieces Mover in:{w.one('(sites Track)', '(sites Track Mover)', '(sites Track P1)')}))"
        each = f"(forEach Track if:(and (< 20 (count Moves)) {few}) (result Mover Loss))"
        text = text.replace("(end { ", f"(end {{ {each} ")
    return text


TRACKS = (
    '"0,E,N,W"', '"0,E,N1,W,N1,E,N1,W"', '"5,E1,N1,W1"', "{0 1 2 3 7 6 5 4}", "{0 1 2 6 5 1 4 8}", "{15 11 7 3}",
    "{3 2 1 0 1 2}", '"12,E,S"',
)  # fmt: skip


def _whose_track(w):
    return w.one("", "", "Mover", "Next", "P1", "P2", '"Track"', '"Track1"', '"Track2"', '"1"')


def _run(w):
    """The site some steps further on a track."""
    return f"(trackSite Move from:(from) {_whose_track(w)} steps:(count Pips))"


def _on_track(w):
    """Sites of a track, or of a part of it."""
    part = w.maybe(0.4, f"from:{_spot(w)}") + w.maybe(0.4, f" to:{_spot(w)}")
    whose = w.one(_whose_track(w), _whose_track(w), w.one("Mover", "P1", "P2") + ' "Track1"')
    return f"(sites Track {whose} {part})"
