"""Random games of sowing, of racing along tracks with dice and hands, and questions about tracks."""

import re

from words import alone, ask, placing_game, yes_or_no

__all__ = ["STYLES", "write"]

# What a game is about. In `cross` the tracks cross themselves and pieces can stand on each other.
STYLES = ("sow", "race", "cross", "dice", "ask", "slide")

# Boards, the kind of their sites, how many there are, and a way round them.
RINGS = [
    ("(rectangle 1 6)", "Cell", 6, [*range(6)]),
    ("(square 3)", "Cell", 9, [0, 1, 2, 5, 8, 7, 6, 3]),
    ("(square 4)", "Vertex", 16, [0, 1, 2, 3, 7, 11, 15, 14, 13, 12, 8, 4, 5, 6, 10, 9]),
    ("(rectangle 2 5)", "Vertex", 10, [0, 1, 2, 3, 4, 9, 8, 7, 6, 5]),
    ("(hex 2)", "Cell", 7, [0, 1, 4, 6, 5, 2, 3]),
    ("(tri 4)", "Vertex", 10, [0, 1, 2, 3, 6, 8, 9, 7, 4]),
    ("(rectangle 3 4)", "Cell", 12, [0, 1, 2, 3, 7, 11, 10, 9, 8, 4]),
    ("(square 3)", "Edge", 12, [0, 1, 4, 6, 9, 11, 8, 3]),
]

WITH_DICE = ("race", "cross", "dice")

NAMES = ("Track", "Track1", "Track2", "Other")


def write(w, name):
    """The text of a game."""
    game = {
        "sow": _sowing_game,
        "race": _racing_game,
        "cross": _racing_game,
        "dice": _dice_game,
        "ask": _asking_game,
        "slide": _sliding_game,
    }[w.style]
    return game(w, name)


# ---------------------------------------------------------------------- boards and tracks


class Course:
    """A board with tracks."""

    def __init__(self, w, crossing=0.3, stores=False, ending=0.1, hands=False):
        self.w = w
        self.ending = ending
        self.ends = False
        if stores and w.chance.random() < 0.7:
            self._mancala(w)
        else:
            # Java cannot start with dice on a board of triangles.
            rings = [ring for ring in RINGS if "tri" not in ring[0] or w.style not in WITH_DICE]
            shape, self.kind, self.sites, self.ring = w.one(*rings)
            self.board = f"(board {shape} %s use:{self.kind})"
            self.stores = (self.ring[0], self.ring[len(self.ring) // 2])
        # The first site of each hand, which has two.
        self.hands = [self.sites + 2 * player for player in range(w.players)] if hands else []
        self.names = []
        self.owners = []
        self.crossing = crossing
        self.tracks = [self._track(number) for number in range(w.one(1, 2, 2, 3))]
        listed = self.tracks[0] if len(self.tracks) == 1 else "{" + " ".join(self.tracks) + "}"
        self.board = self.board % listed
        self.name = self.names[0]

    def _mancala(self, w):
        rows, columns = w.one(2, 2, 2, 3, 4, 5, 6), w.one(3, 4, 5)
        large = w.maybe(0.1, "largeStack:True")
        self.kind = "Vertex"
        odd = w.maybe(0.1, w.one("store:Inner", "numStores:1", "store:None numStores:0"))
        if odd:
            # Java draws a square with this many rows then.
            last = rows * (rows - 1)
            sides = range(rows), range(2 * rows - 1, last, rows), range(rows * rows - 1, last, -1), range(last, 0, -rows)
            self.sites = rows * rows
            self.ring = [site for side in sides for site in side]
            self.stores = (0, self.sites - 1)
            self.board = f"(mancalaBoard {rows} {columns} {odd} {large} %s)"
            return
        has_stores = w.chance.random() < 0.7
        first = 1 if has_stores else 0
        bottom = [first + column for column in range(columns)]
        top = [first + (rows - 1) * columns + column for column in range(columns)]
        self.sites = rows * columns + 2 * first
        self.ring = bottom + top[::-1]
        self.stores = (0, self.sites - 1)
        if has_stores and w.chance.random() < 0.7:
            self.ring = [*bottom, self.sites - 1, *top[::-1], 0]
        self.board = f"(mancalaBoard {rows} {columns} {'' if has_stores else 'store:None'} {large} %s)"

    def _route(self):
        """A track that is written as steps in some directions."""
        w = self.w
        first, second = w.chance.sample(self.ring, 2)
        ways = ["E", "W", "E1", "W1", "E2", "W3"]
        if "mancala" not in self.board and "1 6" not in self.board:
            ways += ["N", "S", "N1", "S1", "N2", "S3"]
        steps = [str(first), w.one(*ways), str(second)]
        for _ in range(w.one(1, 2, 3, 5)):
            steps.append(w.one(*ways, *ways, str(w.one(*self.ring))))
        return '"' + ",".join(steps) + '"'

    def _way(self, looped):
        """The stops of a track, one after the other."""
        w = self.w
        way = list(self.ring)
        if w.chance.random() < 0.5:
            way.reverse()
        turn = w.chance.randrange(len(way))
        way = way[turn:] + way[:turn]
        if w.chance.random() < 0.2:
            way = way[: max(3, len(way) // 2)]
        if w.chance.random() < 0.1:
            w.chance.shuffle(way)
        crosses = w.chance.random() < self.crossing
        for _ in range(w.one(1, 1, 2, 3) if crosses else 0):
            way.insert(w.chance.randrange(len(way) + 1), w.one(*way))
        if w.chance.random() < 0.1:
            bump = w.chance.randrange(len(way))
            way.insert(bump, way[bump])
        if self.hands and w.chance.random() < 0.3:
            way.insert(0, w.one(*self.hands))
        if w.chance.random() < self.ending * (0.1 if looped else 1):
            way.append("End")
            self.ends = True
        return "{" + " ".join(map(str, way)) + "}"

    def _track(self, number):
        w = self.w
        looped = w.chance.random() < 0.5
        straight = "rectangle" in self.board or "square" in self.board or "mancala" in self.board
        if straight and self.kind != "Edge" and w.chance.random() < 0.15:
            stops = self._route()
        else:
            stops = self._way(looped)
        name = w.one("Track", "Track", *NAMES) if number else w.one(*NAMES)
        owner = w.one("", "", f"P{1 + number % 2}", f"P{1 + number % 2}", "Shared", "2")
        self.names.append(name)
        self.owners.append(owner)
        loop = "loop:True" if looped else w.maybe(0.2, "loop:False")
        return f'(track "{name}" {stops} {loop} {owner} {w.maybe(0.3, "directed:True")})'

    def site(self):
        """The number of a site, most often one on a track."""
        w = self.w
        return w.one(str(w.one(*self.ring)), str(w.one(*self.ring)), str(w.chance.randrange(self.sites)))

    def named(self):
        """The name of a track, a part of it, or that of no track."""
        part = self.names[0][1:]
        return '"' + self.w.one(*self.names, *self.names, *self.names, part, "Board") + '"'

    def sure(self):
        """A name, and most often an owner, that some track has. Java remembers wrong moves without."""
        number = self.w.chance.randrange(len(self.names))
        owner = self.owners[number]
        role = {"P1": "P1", "P2": "P2", "2": "P2" if self.w.players > 1 else ""}.get(owner, "")
        return f'"{self.names[number]}" {self.w.maybe(0.6, role)}'


# ---------------------------------------------------------------------- questions about tracks


def _place(w, course):
    """A site a rule is about."""
    return w.one("(last To)", "(last To)", "(last From)", "(from)", "(to)", "(site)", course.site(), course.site(),
                 "(max (array (sites Occupied by:Mover)))", "End", "Off",
                 f"(trackSite Move from:{course.site()} P1 steps:1)")  # fmt: skip


def _whose(w, course):
    """The words that pick a track."""
    return w.one("", "", w.player(), w.player(), "Neutral", "Shared", "(player 1)", "(player (mover))",
                 course.named(), course.named())  # fmt: skip


def _whose_and_name(w, course):
    return f"{w.one('', w.player(), w.player(), 'Neutral', '(player (next))')} {w.maybe(0.5, course.named())}"


def _steps(w):
    return w.one("1", "1", "2", "3", "0", "7", "20", "-1", "(mover)", "(count Moves)", "(count at:(last To))")


def _next_site(w, course, start="", steps=None):
    whose = _whose(w, course)
    return f"(trackSite Move {start and 'from:' + start} {whose} steps:{steps or _steps(w)})"


def _first_site(w, course):
    test = w.one("", "if:" + _about(w, course), "if:" + _about(w, course), "if:(= 1 1)")
    start = w.maybe(0.6, "from:" + _place(w, course))
    # Java works some of these out before there are any moves, and stops when they ask for one.
    if "last" in start and ("is" not in test and "at" not in test):
        start = ""
    return f"(trackSite FirstSite {_whose_and_name(w, course)} {start} {test})"


def _on_track(w, course):
    """Some of the sites of a track. Java stops when the end of the track is among them."""
    if course.ends:
        return f"(sites Track {_whose_and_name(w, course)} to:{w.one(*course.ring)})"
    start = w.maybe(0.5, "from:" + _place(w, course))
    end = w.maybe(0.5, "to:" + _place(w, course))
    return f"(sites Track {_whose_and_name(w, course)} {start} {end})"


def _between(w, course):
    return f"(count StepsOnTrack {_whose(w, course)} {_place(w, course)} {_place(w, course)})"


def _number(w, course):
    """A question about a track whose answer is a number."""
    sites = _on_track(w, course)
    number = w.one(
        _next_site(w, course, w.maybe(0.8, _place(w, course))),
        _next_site(w, course, w.maybe(0.8, _place(w, course))),
        _first_site(w, course),
        f"(trackSite EndSite {_whose_and_name(w, course)})",
        _between(w, course),
        _between(w, course),
        f"(count Sites in:{sites})",
        f"(max (array {sites}))",
        f"(min (array {sites}))",
        yes_or_no(f"(is In {_place(w, course)} {sites})"),
        # Java can still be looking at these after a rule has ended.
        w.one("(site)", "(value)", "(pips)", "(level)", "(between)", "(player)", "(track)"),
    )
    return w.one(number, number, number, f"(+ {number} 100)", yes_or_no(f"(= {number} {_place(w, course)})"))


def _about(w, course, about="to"):
    """A condition for a site that rules look at."""
    site = f"({about})"
    return w.one(
        f"(= (count at:{site}) 1)",
        f"(> (count at:{site}) 1)",
        f"(is Even (count at:{site}))",
        f"(is Odd {site})",
        f"(is Occupied {site})",
        f"(is Empty {site})",
        f"(= {site} (mapEntry (mover)))",
        f"(= {site} (mapEntry (next)))",
        f"(is In {site} (sites Mover))",
        f"(is In {site} (sites Next))",
        f"(= {site} {course.site()})",
        f"(!= {site} (last From))",
        f"(is In {site} {_on_track(w, course)})",
        f"(< 0 {_next_site(w, course, site)})",
        f"(> 3 (count StepsOnTrack {_whose(w, course)} (last From) {site}))",
    )


def _equipment(course, *more):
    """The board, the halves that belong to the players and where they keep what they win."""
    half = course.sites // 2
    first, second = course.stores
    return " ".join(
        [
            course.board,
            f"(regions P1 (sites {{0..{half - 1}}}))",
            f"(regions P2 (sites {{{half}..{course.sites - 1}}}))",
            f"(map {{(pair 1 {second}) (pair 2 {first})}})",
            *more,
        ]
    )


def _game(w, name, equipment, start, plays, end):
    """A game whose players go on from one way to play to the next, if there are several."""
    meta = w.one(*[""] * 8, "(meta (no Repeat Positional))", "(meta (no Repeat Situational))",
                 "(meta (no Repeat PositionalInTurn))", "(meta (passEnd NoEnd))")  # fmt: skip
    # Java tries each move for repeats, and takes chance again after each, until its stack is full.
    if "Repeat" in meta and re.search(r"\(dice|Random", " ".join([equipment, *plays])):
        meta = ""
    play = f"(play {plays[0]})" if len(plays) == 1 else _phases(w, plays)
    text = f"""(game "{name}" (players {w.players})
 (equipment {{ {equipment} }})
 (rules {meta} {f"(start {{ {start} }})" if start else ""}
  {play}
  (end {end})))
"""
    return alone(text) if w.players == 1 else text


def _phases(w, plays):
    phases = []
    for number, play in enumerate(plays):
        test = w.one("(> (count Moves) 5)", "(is Even (count Turns))", "(is Odd (last To))", "(is Mover P1)",
                     "(= (from) (to))")  # fmt: skip
        follow = f'(nextPhase {w.one("", "Mover", "Next")} {test} "Part{(number + 1) % len(plays)}")'
        phases.append(f'(phase "Part{number}" (play {play}) {follow})')
    return f"phases:{{ {' '.join(phases)} }}"


def _ending(w, course):
    """An ending that is not reached soon."""
    late = "(if (>= (count Turns) 60) (result Mover Win))"
    everywhere = f"(is Occupied {_first_site(w, course)})"
    sites = _on_track(w, course)
    all_there = f"(= (count Sites in:{sites}) (count Sites in:(intersection {sites} (sites Empty))))"
    each = w.one(
        "",
        "",
        f"(forEach Track if:(and {everywhere} (>= (count Turns) 25)) (result P1 Win))",
        "(forEach Track if:(and (= (track) 1) (>= (count Turns) 25)) (result Mover Loss))",
        f"(forEach Track if:(and {all_there} (>= (count Turns) 5)) (result Mover Win))",
        f"(if (no Moves {w.one('Mover', 'Next')}) (result Mover Loss))",
        "(if (no Pieces Mover) (result Mover Win))",
    )
    return f"{{ {late} {each} }}" if each else late


# ---------------------------------------------------------------------- sowing


def _sowing_game(w, name):
    w.players = w.one(2, 2, 2, 1, 3)
    hands = w.chance.random() < 0.15
    course = Course(w, crossing=0.15, stores=True, hands=hands)
    owned = w.chance.random() < 0.25
    stacks = owned and w.chance.random() < 0.4
    pieces = '(piece "Seed" Each)' if owned else '(piece "Seed" Shared)'
    if owned:
        start = " ".join(
            f'(place {"Stack" if stacks else ""} "Seed{1 + number % w.players}" {site} count:{w.one(1, 2, 3)})'
            for number, site in enumerate(course.ring)
            if site not in course.stores
        )
        start = start.replace("Seed1", "Seed") if w.players == 1 else start
    else:
        start = w.one(
            f"(set Count {w.one(2, 3, 4)} to:(sites {{{' '.join(map(str, course.ring))}}}))",
            f"(set Count {w.one(2, 3)} to:(sites Track {w.one('', 'P1', 'P2')} to:{w.one(*course.ring)}))",
            f"(set Count {w.one(1, 2, 3)} to:(sites Board))",
            f'(place "Seed" (sites {{{" ".join(map(str, course.ring))}}}) counts:{{{w.one(2, 4)}}})',
        )
    equipment = _equipment(course, pieces, "(hand Each size:2)" if hands else "")
    plays = [_choice_of_hole(w, course) for _ in range(w.one(1, 1, 1, 1, 2))]
    return _game(w, name, equipment, start, plays, _ending(w, course))


def _choice_of_hole(w, course):
    """The seeds that a player can sow."""
    region = w.one("(sites Board)", "(sites Mover)", _on_track(w, course))
    asked = ask([_number(w, course) for _ in range(3)])
    if w.chance.random() < 0.15:
        sow = _sow(w, course, 0, asked, "(site)")
        play = f"(forEach Site {region} (if (> (count at:(site)) 0) {sow}))"
    else:
        choose = f"(from {region} if:(> (count at:(from)) {w.one(0, 0, 1)}))"
        target = w.maybe(0.2, "(to (sites Around (from)))")
        play = f"(move Select {choose} {target} (then {_sow(w, course, 0, asked)}))"
    return f"(or {play} (move Pass))" if w.chance.random() < 0.6 else play


def _sow(w, course, depth, then=(), start=None):
    """A rule that sows."""
    start = start or w.one("", "", "", "(last To)", "(last From)", "(to)", course.site())
    count = w.one("", "", "", "3", "1", "0", "7", "15", "(count at:(last To))", "(- (count at:(last To)) 1)", "(mover)")
    per_hole = w.one("", "", "", "2", "0", "(if (is Even (to)) 2 1)", "(count at:(to))", "(mover)", "(value)")
    follow = w.one("", "", course.named(), course.named())
    owner = w.maybe(0.3 if follow else 0.05, "owner:" + w.one("(mover)", "(next)", "1", "2", "0", "-1"))
    parts = [
        w.maybe(0.2, w.one(course.kind, course.kind, course.kind, course.kind, "Vertex")),
        start,
        count and f"count:{count}",
        per_hole and f"numPerHole:{per_hole}",
        follow,
        owner,
        w.maybe(0.6, "if:" + _about(w, course)),
        w.maybe(0.25, "sowEffect:" + _effect(w, course, depth + 1)),
        w.maybe(0.7, "apply:" + _effect(w, course, depth + 1)),
        w.maybe(0.35, "includeSelf:False"),
        w.maybe(0.3, "origin:" + w.one("True", "True", _about(w, course, "from"))),
        w.maybe(0.35, "skipIf:" + _about(w, course)),
        w.one("", "", "backtracking:" + _about(w, course), "forward:" + _about(w, course), "backtracking:True"),
    ]
    if then:
        parts.append(f"(then (and {{ {' '.join(then)} }}))")
    return f"(sow {' '.join(part for part in parts if part)})"


def _effect(w, course, depth):
    """Something that sowing does to a hole."""
    store = w.one("(mapEntry (mover))", "(mapEntry (mover))", course.site())
    options = [
        "(remove (to) count:(count at:(to)))",
        "(remove (to) count:1)",
        f"(fromTo (from (to)) (to {store}) count:(count at:(to)))",
        f"(fromTo (from (to)) (to {store}) count:1)",
        "(moveAgain)",
        '(set Var "s1" (+ (* 3 (var "s1")) (+ (to) (value))))',
        "(addScore Mover (count at:(to)))",
        f"(if {_about(w, course)} (moveAgain) (addScore Mover 1))",
        f"(and (addScore Next 1) (remove {_next_site(w, course, '(to)', '1')} count:1))",
    ]
    if depth < 3:
        options += [
            f"(if {_about(w, course)} {_effect(w, course, depth + 1)})",
            f"(if (> (count at:(to)) 1) (sow (to) count:(count at:(to)) {course.named()}))",
            f"(if (> (count at:(to)) 2) {_sow(w, course, depth + 1)})",
        ]
    return w.one(*options)


# ---------------------------------------------------------------------- racing


def _racing_game(w, name):
    """Pieces that go round by the throw of dice, from hands and off the end of the track."""
    crosses = w.style == "cross"
    w.players = w.one(2, 2, 2, 1, 3, 4)
    hands = w.chance.random() < 0.6
    course = Course(w, crossing=0.9 if crosses else 0.2, ending=0.5, hands=hands)
    stacks = w.chance.random() < (0.5 if crosses else 0.3)
    dice = _dice(w)
    counts = not stacks and w.chance.random() < 0.4
    start = []
    for player in range(1, w.players + 1):
        piece = '"Disc"' if w.players == 1 else f'"Disc{player}"'
        if hands:
            start.append(f"(place {piece} (handSite P{player}) count:{w.one(2, 3)})")
        many = f"count:{w.one(2, 3)}" if stacks or counts else ""
        for _ in range(w.one(0, 1, 2) if hands else w.one(1, 2, 3)):
            site = w.chance.randrange(player - 1, course.sites, w.players)
            start.append(f"(place {'Stack' if stacks and many else ''} {piece} {site} {many})")
    if stacks and all("Stack" not in rule for rule in start):
        stacks = False
    plays = [_race(w, course, stacks, counts, dice) for _ in range(w.one(1, 1, 1, 1, 2))]
    more = [
        '(piece "Disc" Each)',
        "(hand Each size:2)" if hands else "",
        dice,
    ]
    return _game(w, name, _equipment(course, *more), " ".join(start), plays, _ending(w, course))


def _race(w, course, stacks, counts, dice):
    """What a player can do in a turn."""
    options = [_run(w, course, stacks, counts, dice) for _ in range(w.one(1, 2))]
    if course.hands:
        options.append(_enter(w, course, stacks, dice))
    if course.ends or "loop:True" not in course.board:
        options.append(_leave(w, course, stacks, dice))
    moves = options[0] if len(options) == 1 else f"({w.one('or', 'or', 'priority')} {{ {' '.join(options)} }})"
    # Java looks through whole turns here, which takes long when they can go on.
    if "moveAgain" not in moves and w.players > 1 and w.chance.random() < 0.3:
        moves = f"(max Distance {w.maybe(0.7, course.sure())} {moves})"
    if not dice:
        return moves
    roll = w.one("(roll)", "(roll)", "(if (!= (mover) (prev)) (roll))")
    return f"(do {roll} next:{_each_die(w, moves)})"


def _throw(w, dice):
    """How far to go."""
    if not dice:
        return w.one("1", "1", "2", "3", "(mover)", "(count at:(from))", "(count Pieces Mover)")
    return w.one("(pips)", "(pips)", "(pips)", "(count Pips)", "(- (pips) 1)", "(+ 1 (count Pips Shared))")


def _landing(w, course, start, stacks, dice, effect=""):
    """Where a piece goes, and what happens to a piece that is there."""
    to = _next_site(w, course, start, _throw(w, dice))
    test = w.one("", "if:" + _about(w, course), "if:(not (is Friend (who at:(to))))")
    hit = w.one("", "", "(apply (remove (to)))", "(apply if:(is Enemy (who at:(to))) (remove (to)))",
                "(apply (if (is Enemy (who at:(to))) (fromTo (from (to)) (to 0))))")  # fmt: skip
    return to, f"(to {to} {test} {hit}{effect})"


def _after(w, course, stacks, dice):
    """What follows a move."""
    again = "(if (not (all DiceUsed)) (moveAgain))" if dice else "(if (is Even (count Moves)) (moveAgain))"
    rules = ask([_number(w, course) for _ in range(w.one(1, 2, 4))])
    if w.chance.random() < 0.5:
        rules.append(again)
    if w.chance.random() < 0.15:
        rules.append("(if (is Even (count Moves)) (remove (max (array (sites Occupied by:Next)))))")
    if w.chance.random() < 0.35:
        rules.insert(0, f"(if (< (count Moves) 40) {_disturbance(w, course, stacks)})")
    return f"(then (and {{ {' '.join(rules)} }}))"


def _disturbance(w, course, stacks):
    """Something else that changes which pieces stand where on the tracks."""
    here = w.one("(last To)", "(last To)", "(max (array (sites Occupied by:Next)))", course.site())
    there = w.one("(last From)", "(min (array (sites Occupied by:Mover)))", course.site())
    disc = '(piece "Disc" Next)'
    on_board = f"(if (is Empty {there}) %s)"
    options = [
        f"(swap Pieces {here} {there})",
        f"(promote {here} {disc.replace(' Next', '')} Next)",
        f"(remove {here})",
        f"(fromTo (from {here}) (to {there}))",
        on_board % f'(add (piece (mover)) (to {there}))',
        on_board % f"(fromTo (from {here}) (to {there}) copy:True)",
        f"(set State at:{here} 1)",
        f"(set Count at:{here} {w.one(0, 1, 2)})",
    ]
    if stacks:
        options += [
            f"(remove {here} level:0)",
            f"(fromTo (from {here} level:0) (to {there}))",
            f"(fromTo (from {here}) (to {there} level:0))",
            f"(fromTo (from {here} level:0) (to {there} level:0))",
            f"(fromTo (from {here}) (to {there}) stack:True)",
            f"(add (piece (next)) (to {there} level:0))",
            f"(add (piece (next)) (to {there}) stack:True)",
            f"(add (piece (mover)) (to {there}) count:2 stack:True)",
        ]
    return w.one(*options)


def _run(w, course, stacks, counts, dice):
    """Pieces that move along the track."""
    then = _after(w, course, stacks, dice)
    to, landing = _landing(w, course, w.one("", "(from)"), stacks, dice)
    level = w.one("", "", "level:0", "level:(level)") if stacks else ""
    count = w.maybe(0.3, "count:1") if counts else ""
    mine = w.one("(sites Occupied by:Mover)", "(sites Occupied by:Mover)", "(intersection (sites Occupied by:Mover) (sites Board))",
                 f"(intersection (sites Occupied by:Mover) {_on_track(w, course)})",
                 # After `(do (roll) ...)` Java takes chance that does not belong to the game.
                 *([] if dice else [f"(sites Random (sites Occupied by:Mover) num:{w.one(1, 2)})"]))  # fmt: skip
    stack = w.maybe(0.2, "stack:True") if stacks else ""
    if w.chance.random() < 0.25:
        kind = w.maybe(0.2, '"Disc"')
        place = w.maybe(0.3, "container:(mover)") if course.hands else ""
        whose = w.one("", "", "Next", "All")
        top = w.maybe(0.3, "top:True")
        return f"(forEach Piece {kind} {place} (move (from {level}) {landing} {count} {stack} {then}) {whose} {top})"
    move = f"(move (from {mine} {level} if:(<= 0 {to})) {landing} {count} {stack} {then})"
    if w.chance.random() < 0.3:
        at = to.replace("(from)", "(site)").replace("Move  ", "Move from:(site) ")
        there = landing.replace(to, at)
        inner = f"(if (<= 0 {at}) (move (from (site)) {there} {count} {then}))"
        inner = inner.replace("(count at:(from))", "(count at:(site))")
        return w.one(
            f"(forEach Site {mine} {inner})",
            f"(firstMoveOnTrack {w.maybe(0.6, course.sure())} "
            f"(if (is Mover (who at:(site))) {inner}))",
        )
    return move


def _enter(w, course, stacks, dice):
    """Pieces that come from a hand."""
    then = _after(w, course, stacks, dice)
    place = w.one("(handSite Mover)", "(sites Hand Mover)")
    to = w.one(_next_site(w, course, course.site(), _throw(w, dice)), _first_site(w, course), course.site())
    test = w.one("", "if:" + _about(w, course))
    return (
        f"(if (and (is Occupied (handSite Mover)) (<= 0 {to})) "
        f"(move (from {place}) (to {to} {test}) {w.maybe(0.2, 'count:1')} {then}))"
    )


def _leave(w, course, stacks, dice):
    """Pieces that go off the end of the track."""
    then = _after(w, course, stacks, dice)
    to = _next_site(w, course, "(site)", _throw(w, dice)).replace("(from)", "(site)")
    off = w.one(f"(= {to} End)", f"(= {to} Off)", f"(> 0 {to})")
    return f"(forEach Site (intersection (sites Occupied by:Mover) (sites Board)) (if {off} (move Remove (site) {then})))"


# ---------------------------------------------------------------------- dice


def _die(w):
    """One set of dice."""
    number = w.one(1, 1, 2, 2, 3, 4)
    faces = w.one(
        "",
        "",
        "d:2",
        "d:4",
        "d:3 from:0",
        "from:2",
        "faces:{1 1 2 5}",
        "faces:{0 2 4}",
        "faces:{3 1}",
        "facesByDie:{" + " ".join(w.one("{1 2 3}", "{0 5 1}", "{4 4 2}") for _ in range(number)) + "}",
        "d:12",
        "d:3 from:5",
    )
    # Java often stops on dice that belong to a player.
    owner = w.one("", "", "", "Shared") if w.chance.random() < 0.95 else w.one("P1", "P2")
    biased = w.maybe(0.1, "biased:{1 2 3 4 5 6}") if faces == "" else ""
    return f"(dice {faces} {owner} num:{number} {biased})"


def _dice(w):
    return "" if w.chance.random() < 0.3 else _die(w)


def _each_die(w, moves):
    """A rule for each die."""
    index = w.maybe(0.1, "0")
    combined = w.maybe(0.35, "combined:" + w.one("True", "(is Mover P1)", "(is Even (count Moves))"))
    double = w.maybe(0.35, "replayDouble:" + w.one("True", "True", "(is Mover P1)"))
    test = w.one("if:(!= (pips) 0)", "if:(!= (pips) 0)", "", "if:(is Odd (pips))", "if:(is AnyDie (pips))")
    then = w.one("", "", '(then (if (not (all DiceUsed)) (moveAgain)))', '(then (set Var "u1" (count Pips)))')
    if w.chance.random() < 0.04:
        moves = _each_die(w, moves)
    return f"(forEach Die {index} {combined} {double} {test} {moves} {then})"


def _dice_game(w, name):
    """Placing pieces where the dice say."""
    w.players = w.one(2, 2, 1, 3)
    course = Course(w)
    sets = [_die(w) for _ in range(w.one(1, 1, 1, 2, 3))]
    hands = w.maybe(0.3, "(hand Each size:2)")
    first = course.sites + (2 * w.players if hands else 0)
    count = sum(int(number) for number in re.findall(r"num:(\d)", " ".join(sets)))
    equipment = _equipment(course, '(piece "Disc" Each)', hands, *sets)
    plays = [_dice_play(w, course, first, count) for _ in range(w.one(1, 1, 1, 1, 2))]
    return _game(w, name, equipment, "", plays, _ending(w, course))


def _dice_play(w, course, first, count):
    """A turn with dice, which stand on the sites from `first` on, most often."""
    asked = [_dice_question(w, first, count) for _ in range(6)]
    again = w.one("", "(if (not (all DiceUsed)) (moveAgain))", "(if (all DiceEqual) (moveAgain))")
    then = f"(then (and {{ {' '.join(ask(asked))} {again} }}))"
    site = w.one("(% (+ (pips) (count Moves)) {0})", "(% (* (pips) (mover)) {0})").format(course.sites)
    place = w.one(
        f"(move Add (to {site} if:(is Empty (to))) {then})",
        f"(if (is Empty {site}) (move Add (to {site}) {then}) (move Remove {site} {then}))",
        f"(move Select (from (sites Empty) if:(= (from) {site})) {then})",
        f"(move Add (to (sites Empty) if:(is In (to) {_on_track(w, course)})) {then})",
    )
    each = _each_die(w, place)
    if w.chance.random() < 0.3:
        each = f"(or {each} {_each_die(w, place)})"
    if w.chance.random() < 0.15:
        each = place.replace("(pips)", "(count Pips)")
    roll = w.one("(roll)", "(if (!= (mover) (prev)) (roll))", "(if (all DiceUsed) (roll))")
    rolled = f"(do {roll} next:{each})"
    return w.one(rolled, rolled, f"(or {each} (move Pass (then (roll))))")


def _dice_question(w, first, count):
    """A question about the dice."""
    die = first + w.chance.randrange(count)
    value = w.one("(pips)", "1", "2", "(count Pips)", "(last To)", f"(face {die})")
    owner = w.one("", "", "Shared", "P1", "P2", "Mover", "Next", "All", "Neutral", "of:1", "of:(mover)")
    return w.one(
        "(pips)",
        f"(count Pips {owner})",
        f"(count Pips {owner})",
        f"(face {die})",
        f"(face {w.chance.randrange(first + count)})",
        "(face (last To))",
        f"(state at:{die})",
        yes_or_no(f"(is AnyDie {value})"),
        yes_or_no(f"(is AnyDie {value})"),
        yes_or_no("(all DiceEqual)"),
        yes_or_no("(all DiceUsed)"),
        f"(what at:{die})",
    )


# ---------------------------------------------------------------------- questions and slides


def _asking_game(w, name):
    """Questions about tracks after every piece that is placed or moved."""
    style = w.one("plain", "plain", "hand", "stack", "solo")
    course = Course(w, crossing=0.5)
    w.style, w.board, w.kind = style, course.board, course.kind
    w.players = {"hand": 2, "solo": 1}.get(style) or w.one(2, 2, 3)
    regions = _equipment(course).replace(course.board, "")
    return placing_game(w, name, ask([_number(w, course) for _ in range(10)]), regions)


def _sliding_game(w, name):
    """Pieces that slide along a track."""
    w.players = w.one(2, 2, 1, 3)
    course = Course(w, crossing=0.3)
    track = w.one('"AllTracks"', course.named(), course.named(), course.named())
    if track == '"AllTracks"' and w.chance.random() < 0.8:
        course.board = _with_bumps(w, course)
    stacks = w.chance.random() < 0.3

    def slide(starts):
        between = w.one(
            "",
            "",
            f"(between if:{_about(w, course, 'between')})",
            f"(between {w.range()} if:(or (is Empty (between)) (is Mover (who at:(between)))))",
            "(between if:True)",
        )
        to = w.one(
            "",
            "(to if:(or (is Empty (to)) (is Next (who at:(to)))) (apply (remove (to))))",
            f"(to if:{_about(w, course)})",
            "(to if:(not (is Mover (who at:(to)))) (apply if:(is Next (who at:(to))) (remove (to))))",
        )
        then = f"(then (and {{ {' '.join(ask([_number(w, course) for _ in range(2)]))} }}))"
        ways = w.maybe(0.1, "Orthogonal")
        return f"(move Slide {w.one(*starts)} {track} {ways} {between} {to} {w.maybe(0.1, 'stack:True')} {then})"

    moves = [slide(["", "", f"(from if:{_about(w, course, 'from')})"]) for _ in range(w.one(1, 2))]
    slides = moves[0] if len(moves) == 1 else f"(or {' '.join(moves)})"
    piece = f'(piece "Disc" Each {slides})'

    def place(player):
        piece = f'"Disc{player if w.players > 1 else ""}"'
        sites = f"(sites {{{' '.join(map(str, range(player, course.sites, w.players + 2)))}}})"
        if stacks and w.chance.random() < 0.7:
            return f"(place Stack {piece} {sites} count:{w.one(1, 2, 3)})"
        return f"(place {piece} {sites})"

    start = " ".join(place(player) for player in range(1, w.players + 1))
    anywhere = slide([f"(from {_place(w, course)})", "(from (max (array (sites Occupied by:Mover))))"])
    play = w.one(
        "(forEach Piece)",
        "(or (forEach Piece) (move Pass))",
        f"(or (forEach Piece) {anywhere})",
        "(or (forEach Piece) (move Add (to (sites Empty))))",
        f"(firstMoveOnTrack {course.sure()} (forEach Piece (if (= (from) (site)) {slides})))",
        f"(max Distance {course.sure()} (forEach Piece))" if w.players > 1 else "(forEach Piece)",
    )
    return _game(w, name, _equipment(course, piece), start, [play], _ending(w, course))


def _with_bumps(w, course):
    """The board with some stops written twice."""

    def repeat(stops):
        words = []
        for stop in stops[1].split():
            words += [stop] * (2 if stop != "End" and w.chance.random() < 0.15 else 1)
        return "{" + " ".join(words) + "}"

    return re.sub(r"\{([^{}]*)\}", repeat, course.board)
