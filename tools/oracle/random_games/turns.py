"""Random rules about turns: who moves next, phases, how games end, who drops out, bets, votes and matches."""

from words import alone, ask, yes_or_no

# many: 5 to 8 players. together: everyone moves at the same time. vote: with bets, proposals and votes.
STYLES = ("plain", "many", "team", "phases", "together", "solo", "swap", "vote", "match")

EVENTS = ("Fire", "Flood")
TEXTS = ("End", "Go On", "Trade")
PHASES = ("Opening", "Middle", "Late")

# Java only knows a text if the words before it are on the same line of its own layout, or if it is in the equipment.
KNOWN = " ".join(f'(regions "{text}" {{0}})' for text in (*EVENTS, *TEXTS, "x", "c"))


# Short games, some with an option.
ROUNDS = (
    '"Tic-Tac-Toe"', '"Tic-Tac-Toe"', '"Notakto"', '"Tapatan"', '"Nine Holes"', '"Greater"', '"Tic-Tac-Mo"',
    '"Three Men\'s Morris" "Version/Small Merels"', '"Dodgem" "Board Size/3x3"', '"Picaria" "Board/13 Sites"',
)  # fmt: skip


def write(w, name):
    """The text of a game."""
    if w.style == "match":
        return _match(w, name)
    w.players, w.asked, w.payoffs = _players(w), 0, w.chance.random() < 0.15
    # Java forgets a variable of -1 when it takes back a move that it tries out, and keeps its notes.
    w.events, w.texts = EVENTS[: w.one(1, 1, 2)], TEXTS[: w.one(1, 2, 3)]
    w.runs_itself = w.style in ("solo", "plain") and w.chance.random() < 0.15
    w.takes_back = w.style != "together" and not w.runs_itself and w.chance.random() < 0.15
    w.forced = w.takes_back and w.style != "swap" and w.chance.random() < 0.3
    mode = "(mode Simultaneous)" if w.style == "together" else "(mode Simulation)" if w.runs_itself else ""
    meta = _meta(w)
    rules = _phases(w) if w.style == "phases" or w.chance.random() < 0.15 else f"(play {_play(w)})"
    text = f"""(game "{name}" (players {_facing(w)}) {mode}
 (equipment {{ {w.board} (piece "Disc" Each) (piece "Rock" Neutral) {KNOWN} }})
 (rules {meta} {_start(w)}
  {rules}
  {w.maybe(0.8, _end(w)) if "phases:" in rules else _end(w)}))
"""
    # The next player is a number, which cannot be written as a role.
    return alone(text).replace("NextPlayer P1", "NextPlayer (player 1)") if w.players == 1 else text


def _players(w):
    numbers = {"many": (5, 6, 7, 8, 8, 12, 16), "team": (3, 4, 4, 5, 6), "solo": (1,), "together": (2, 2, 3, 4)}
    return w.one(*numbers.get(w.style, (2, 2, 3, 3, 4)))


def _facing(w):
    """How many players there are, or where each of them looks."""
    if w.players == 1 or w.chance.random() < 0.85:
        return w.players
    return "{" + " ".join(f"(player {w.one('N', 'E', 'S', 'W')})" for _ in range(w.players)) + "}"


def _meta(w):
    rules = [
        w.maybe(1.0 if w.style == "swap" and w.chance.random() < 0.5 else 0.05, "(swap)"),
        w.maybe(0.15, f"(passEnd {w.one('NoEnd', 'NoEnd', 'Draw')})"),
        "(automove)" if w.forced else _no_repeat(w) if w.takes_back else "",
    ]
    rules = [rule for rule in rules if rule and w.style != "together"]
    return f"(meta {{ {' '.join(rules)} }})" if rules else ""


def _no_repeat(w):
    return f"(no Repeat {w.one('Positional', 'Situational', 'PositionalInTurn', 'SituationalInTurn')})"


def _start(w):
    rules = []
    if w.style == "team":
        teams = {}
        for player in range(1, w.players + 1):
            teams.setdefault(w.one(1, 1, 2, 2, 3), []).append(f"P{player}")
        rules += [f"(set Team {team} {{{' '.join(players)}}})" for team, players in teams.items()]
        rules.append(w.maybe(0.3, f"(forEach Team (forEach (team) (set Score Player {w.one(1, 4)})))"))
    rules += [w.maybe(0.3, f"(set Score {_numbered(w)} {w.one(1, 3, -2)})"), w.maybe(0.2, "(set Score Each 2)")]
    rules += [w.maybe(0.2, f'(place "Rock0" {w.one(0, 1)})'), w.maybe(0.1, "(forEach Player (set Score Player 3))")]
    if w.style == "vote":
        rules.append(w.maybe(0.5, f"(set Amount {w.one('', _numbered(w))} 5)"))
    rules = [rule for rule in rules if rule]
    return f"(start {{ {' '.join(rules)} }})" if rules else ""


def _numbered(w):
    return f"P{w.chance.randint(1, w.players)}"


def _one_player(w):
    """A role that means one player."""
    teams = ["TeamMover"] if w.style == "team" else []
    return w.one("Mover", "Mover", "Next", "Prev", _numbered(w), _numbered(w), *teams)


def _role(w):
    """Any role, with those that mean nobody or everybody."""
    teams = ["TeamMover", "Team1", "Team2", "Team3"] if w.style == "team" else []
    return w.one(
        _one_player(w), _one_player(w), _one_player(w), "All", "Each", "Shared", "Neutral", "NonMover", "Enemy",
        "Friend", "Ally", *teams,
    )  # fmt: skip


def _stranger(w):
    """A player who does not play, or nobody because no rule looks at each player."""
    return w.one(f"P{w.players + 1}", "Player") if w.players < 16 else "Player"


def _index(w):
    """The number of a player, who may not exist."""
    return w.one("(mover)", "(next)", "(prev)", str(w.chance.randint(1, w.players)), _around(w), _around(w))


def _around(w):
    """One player after the other."""
    return f"(+ 1 (% (count Moves) {w.players}))"


def _any_index(w):
    return w.one(_index(w), _index(w), _index(w), "0", str(w.players + 1), "(prev MoverLastTurn)", "-1")


def _amount(w):
    return w.one("1", "2", "3", "-1", "0", "(count Moves)", "(mover)", "(counter)", "(% (count Moves) 3)")


def _every(w):
    """True every few moves."""
    size = w.chance.randint(2, 6)
    return f"(= {w.chance.randrange(size)} (% (count {w.one('Moves', 'Moves', 'Turns')}) {size}))"


def _after(w, first=4, last=40):
    return f"({w.one('=', '=', '>=')} (count Moves) {w.chance.randint(first, last)})"


def _test(w, player=None):
    """A condition that is about turns, votes, scores or players. `player` can name one who is looked at."""
    who = player or _one_player(w)
    index = w.one(_any_index(w), _any_index(w), player or _role(w), player or _role(w), player or _stranger(w))
    # Java works out once and for all what (not ...) or (and ...) makes of a friend whose number is fixed.
    other = player or w.one("Mover", "Next", "Prev", "(next)", _around(w), "(prev MoverLastTurn)")
    options = [
        _every(w), _every(w), _every(w),
        f"(is Active {index})",
        f"(not (is Active {index}))",
        f"(is Mover {index})",
        f"(is Next {index})",
        f"(is Prev {index})",
        f"(is Enemy {other})",
        f"(is Friend {other})",
        f'(is Triggered "{w.one(*w.events)}" {index})',
        f'(is Triggered "{w.one(*w.events)}" {index})',
        f"(no Moves {player or _role(w)})",
        "(all Passed)",
        "(and (> (count Moves) 0) (was Pass))",
        "(is Pending)",
        "(is Cycle)",
        f"(is Repeat {w.one('Positional', 'Situational', 'PositionalInTurn', 'SituationalInTurn', '')})",
        f"(> (score {who}) {w.one(2, 4, 8)})",
        f"(= (score {who}) (score {_one_player(w)}))",
        f"(= {w.chance.randint(1, w.players)} (count Active))",
        "(is Even (counter))",
        f"(< (count Pieces {who}) {w.chance.randint(2, 5)})",
        f"(= (value Player {who}) 1)",
        "(< 1 (count MovesThisTurn))",
        f'(= (var "x") {w.one(0, 1, 2)})',
    ]  # fmt: skip
    if w.style == "vote":
        options += [f'(is Decided "{w.one(*w.texts)}")', f'(is Proposed "{w.one(*w.texts)}")'] * 3
        options += [f"(> (amount {who}) 1)", "(> (pot) 3)"]
    return w.one(*options)


def _question(w):
    number = w.one(
        "(mover)", "(next)", "(prev)", f"(prev {w.one('Mover', 'MoverLastTurn')})", "(counter)", "(pot)", "(var)",
        '(var "x")', "(value Pending)", "(value TurnLimit)", "(value MoveLimit)", f"(score {_one_player(w)})",
        f"(score (player {_index(w)}))", f"(value Player {_one_player(w)})", f"(value Player {_index(w)})",
        f"(count {w.one('Active', 'Players', 'Moves', 'Turns', 'MovesThisTurn')})",
        f"(id {_role(w)})", f"(amount {_one_player(w)})", f"(amount (player {_index(w)}))",
        f"(count Pieces {_role(w)})", f"(matchScore {_numbered(w)})",
        *[f"(+ (* 100 (size Array {players})) (max {players}))" for players in [_several(w)] * 3],
    )  # fmt: skip
    return w.one(f"(+ 2 {number})" if w.takes_back else number, yes_or_no(_test(w)))


def _several(w):
    """A list of players."""
    condition = w.maybe(0.4, f"if:{_test(w, 'Player')}")
    team = [f"(players Team{w.chance.randint(1, 3)} {condition})"] if w.style == "team" else []
    of = w.maybe(0.5, f"of:{_any_index(w)}")
    return w.one(
        f"(players {w.one('All', 'NonMover', 'Enemy', 'Friend', 'Ally')} {of} {condition})",
        "(array {" + " ".join(_any_index(w) for _ in range(w.chance.randint(1, 3))) + "})",
        *team,
    )


def _effect(w):
    """Something that follows from a move."""
    then = w.maybe(0.15, f"(then {w.one('(moveAgain)', '(addScore Mover 1)', '(set Counter 0)')})")
    options = [
        f"(moveAgain {then})",
        f"(moveAgain {then})",
        f"(set NextPlayer (player {_any_index(w)}) {then})",
        f"(set NextPlayer (player {_index(w)}))",
        f"(set NextPlayer {_several(w)})",
        f"(addScore {_role(w)} {_amount(w)} {then})",
        f"(addScore (player {_index(w)}) {_amount(w)})",
        f"(addScore {{{_role(w)} {_role(w)}}} {{{_amount(w)} {_amount(w)}}})",
        f"(addScore {{{_index(w)} {_index(w)}}} {{{_amount(w)} {_amount(w)}}})",
        f"(set Score {_role(w)} {_amount(w)} {then})",
        f"(set Score (player {_index(w)}) {_amount(w)})",
        f"(set Value {_one_player(w)} {_amount(w)} {then})",
        f"(set Value (player {_any_index(w)}) {_amount(w)})",
        f"(set Counter {w.maybe(0.7, _amount(w))} {then})",
        f"(set Var {w.maybe(0.7, _amount(w))} {then})",
        f'(set Var "x" {"(count Moves)" if w.takes_back else w.maybe(0.8, _amount(w))} {then})',
        f"(set Pot {_amount(w)} {then})",
        # Java stops when nobody in particular is triggered.
        f'(trigger "{w.one(*w.events)}" {_index(w)} {then})',
        f'(trigger "{w.one(*w.events)}" {_one_player(w)} {then})',
        f'(trigger "{w.one(*w.events)}" {_one_player(w)})',
        _note(w),
        _for_each(w),
        f"(set Pending {w.one('', _amount(w), '(sites Occupied by:Mover)')} {then})",
        f"(pass {then})",
        "(remember State)",
        "(remove (max (array (sites Occupied by:Next))))",
        "(remove (sites Occupied by:Mover))",
    ]  # fmt: skip
    if w.style == "team":
        options += [f"(forEach Team {_for_team(w)} {then})"] * 2
    if w.style == "swap":
        options += [f"(swap Players {_seat(w)} {_seat(w)} {then})"] * 5
    if w.style == "vote":
        options += [f"({w.one('propose', 'vote')} {_said(w)} {then})"] * 3
        options += [f"(bet {_one_player(w)} (range 0 {w.one(1, 2)}))", f"(set Pot (+ (pot) (amount {_one_player(w)})))"]
    kept_out = ("(note",) * w.takes_back + ("(remove",) * w.forced
    return w.one(*[option for option in options if not option.startswith(kept_out)])


def _for_each(w):
    """An effect for each player, or for each of a list."""
    who = w.one("Player", _several(w))
    note = "(addScore Player 2)" if w.takes_back else "(note (player) to:Player)"
    inner = w.one(
        f"(addScore Player {_amount(w)})", "(set Value Player (player))", f"(set Score (player (player)) {_amount(w)})",
        f"(if {_test(w, 'Player')} (addScore Player 1))", f'(trigger "{w.one(*w.events)}" (player))',
        "(set NextPlayer (player (player)))", note,
    )  # fmt: skip
    return f"(forEach {who} {inner})"


def _for_team(w):
    """An effect for each player of a team, or for the whole team."""
    score = f"(addScore Player {_amount(w)})"
    inner = w.one(score, "(set Value Player (size Array (team)))", f"(if {_test(w, 'Player')} {score})")
    return w.one(f"(forEach (team) {inner})", f"(forEach (team) {inner})", f"(addScore {_role(w)} (size Array (team)))")


def _note(w):
    message = w.one(
        '"Well played"', _amount(w), "(mover)", f"(= 1 {_amount(w)})", _float(w), f"(range {_amount(w)} {_amount(w)})",
        "(sites Occupied by:Mover)", "(sites Empty)", w.one("N", "Orthogonal", "Forward", "Adjacent", "(directions {N SE})"),
    )  # fmt: skip
    to = w.one("", f"to:{_one_player(w)}", f"to:(player {_any_index(w)})", "to:All")
    sender = w.maybe(0.4, f"player:{w.one(_one_player(w), _index(w))}")
    return f"(note {sender} {message} {to})"


def _float(w, depth=2):
    """A number with a fraction."""
    if not depth or w.chance.random() < 0.3:
        return w.one("0.5", "2.25", "-1.75", "100.0", f"(toFloat {_amount(w)})", f"(toFloat {_every(w)})")
    one, other = _float(w, depth - 1), _float(w, depth - 1)
    # Java stops when it divides by 0, or looks for the root or the logarithm of a number that has none.
    return w.one(
        f"(+ {one} {other})", f"(- {one} {other})", f"(* {one} {other})", f"(max {one} {other})",
        f"(min {one} {other})", f"(/ {one} (+ 0.5 (abs {other})))", f"(sqrt (abs {one}))", f"(sin {one})",
        f"(cos {one})", f"(tan {one})", f"(exp {one})", f"(log (+ 1.0 (abs {one})))", f"(^ (abs {one}) 1.5)",
        f"(log10 (+ 1.0 (abs {one})))",
    )  # fmt: skip


def _seat(w):
    return w.one(_one_player(w), _index(w))


def _said(w):
    texts = w.chance.sample(w.texts, min(len(w.texts), w.one(1, 1, 2)))
    listed = " ".join(f'"{text}"' for text in texts)
    return listed if len(texts) == 1 else f"{{{listed}}}"


def _then(w):
    """What follows from a move: some effects, and the questions."""
    effects = [
        f"(if {_test(w)} {_effect(w)}{w.maybe(0.2, ' ' + _effect(w))})" for _ in range(w.chance.randint(1, 4))
    ]
    rules = ask([_question(w) for _ in range(3)], w.asked)
    w.asked += 3
    late = w.maybe(0.4, "applyAfterAllMoves:True") if w.style == "together" else ""
    if w.chance.random() < 0.5:
        # The questions are about what the effects have made of the position.
        return f"(then (and {{ {' '.join(effects)} }} (then (and {{ {' '.join(rules)} }}))) {late})"
    split = w.chance.randrange(len(effects) + 1)
    return f"(then (and {{ {' '.join(effects[:split] + rules + effects[split:])} }}) {late})"


def _place(w):
    if w.runs_itself:
        # Nobody makes a move, and Java only knows then what to add to one site.
        site = "(% (count Moves) (count Sites in:(sites Board)))"
        return f'(if (is Empty {site}) (move Add (piece (id "Rock" Neutral)) (to {site}) {_then(w)}))'
    return f'(move Add (piece (id "Disc" Mover)) (to (sites Empty)) {_then(w)})'


def _step(w):
    around = "(to (sites Around (from)) if:(is Empty (to)))"
    if w.kind == "Edge":
        around = "(to (sites Empty Edge))"
    return f"(move (from (sites Occupied by:Mover)) {around} {_then(w)})"


def _choice(w):
    """Something to choose that leaves the pieces alone."""
    options = [f"(move Pass {_then(w)})"] * 3 + [
        f"(move Set NextPlayer (player {_index(w)}))",
        f"(move Set NextPlayer {_several(w)})",
        f"(move Select (from (sites Occupied by:Mover)) {_then(w)})",
    ]
    if w.style == "swap":
        options += [f"(move Swap Players {_seat(w)} {_seat(w)} {_then(w)})"] * 5
    if w.style == "vote":
        options += [
            f"(move Propose {_said(w)} {_then(w)})",
            f"(move Vote {_said(w)} {_then(w)})",
            f'(if (is Proposed "{w.one(*w.texts)}") (move Vote {_said(w)} {_then(w)}))',
            f"(move Bet {w.one(_one_player(w), f'(player {_index(w)})')} (range {w.one(0, 1)} {w.one(1, 3)}) {_then(w)})",
        ] * 2
    return w.one(*options)


def _play(w):
    """The moves of a game or a phase."""
    if w.style == "together":
        return _together(w)
    place = _place(w)
    if w.forced:
        # Java goes on without end if a forced move leads to the same one again.
        return w.one(place, f"(if (not {_test(w)}) {place})")
    return w.one(
        place,
        f"(or {place} {_choice(w)})",
        f"(or {{{place} {_choice(w)} {_choice(w)}}})",
        f"(or {place} {_step(w)})",
        f"(or {place} (avoidStoredState {_step(w)}))",
        f"(if {_test(w)} {_choice(w)} {place})",
        f"(if (not (is Mover {_numbered(w)})) {place})",
        f"(if (not {_every(w)}) {place})",
        f"(if (not {_test(w)}) {place})",
        f"(if (not {_test(w)}) (or {place} {_choice(w)}))",
    )


def _together(w):
    """A few moves for each player, who do not know what the others choose."""
    moves = []
    for player in range(1, w.players + 1):
        role = f"P{player}"
        for _ in range(w.one(1, 1, 2)):
            moves.append(w.one(
                f"(move Bet {role} (range 0 {w.one(1, 2)}) {_then(w)})",
                f"(move Select (from {player - 1}) {role} {_then(w)})",
                f"(move Select (from (sites Empty)) {role} {_then(w)})",
            ))  # fmt: skip
        if w.chance.random() < 0.2:
            moves[-1] = f"(if {_test(w)} {moves[-1]})"
    return f"(or {{{' '.join(moves)}}})"


def _phases(w):
    names = PHASES[: w.one(2, 3, 3)]
    # A phase that belongs to one player leaves the others in need of another.
    owned = w.chance.random() < 0.3
    texts = []
    for number, name in enumerate(names):
        owner = f"P{number + 1}" if owned and number + 1 < len(names) else w.maybe(0.2, "Shared")
        ways = [_next_phase(w, names) for _ in range(w.one(0, 1, 1, 1, 2, 3))]
        leads = f"{{ {' '.join(ways)} }}" if len(ways) > 1 else " ".join(ways)
        texts.append(f'(phase "{name}" {owner} (play {_play(w)}) {w.maybe(0.3, _end(w))} {leads})')
    shared = w.maybe(0.2, f"(play {_place(w)})")
    return f"{shared} phases:{{ {' '.join(texts)} }}"


def _next_phase(w, names):
    who = w.one("", "", "Mover", "Mover", _one_player(w), "All", f"(player {_index(w)})")
    condition = w.maybe(0.85, _test(w))
    to = w.maybe(0.7, f'"{w.one(*names)}"')
    return f"(nextPhase {who} {condition} {to})"


def _end(w):
    rules = [_end_rule(w) for _ in range(w.chance.randint(1, 4))]
    return f"(end {{ {' '.join(rules)} }})" if len(rules) > 1 else f"(end {rules[0]})"


def _result(w):
    """What a rule decides."""
    if w.chance.random() < 0.15:
        scores = [f"(score {_numbered(w)} {_amount(w)})" for _ in range(w.one(1, 2))]
        return f"(byScore {w.maybe(0.4, '{ ' + ' '.join(scores) + ' }')} {w.maybe(0.3, f'misere:{_test(w)}')})"
    if w.payoffs and w.chance.random() < 0.6:
        paid = [f"(payoff {_numbered(w)} {_float(w)})" for _ in range(w.one(1, 2, w.players))]
        return f"(payoffs {{ {' '.join(paid)} }})"
    return _verdict(w)


def _verdict(w, player=None):
    """A result for a player, a team or everyone. `player` is the word for the one who is looked at."""
    verdict = w.one("Win", "Win", "Win", "Loss", "Loss", "Loss", "Loss", "Draw", "Tie", "Abandon", "Crash")
    who = player if player and w.chance.random() < 0.7 else w.one(*[_one_player(w)] * 5, *[_role(w)] * 3, _stranger(w))
    return f"(result {who} {verdict})"


def _rare(w, player=None):
    """A condition that does not hold on the first moves, and seldom after them."""
    test = _test(w, player)
    return w.one(f"(and {_after(w)} {test})", _after(w), f"(and (> (count Moves) {w.one(4, 8, 12)}) {test})")


def _end_rule(w):
    kind = w.chance.random()
    if kind < 0.35:
        role = w.one("", "Player", "NonMover", "NonMover", "Mover", "All", _numbered(w))
        return f"(forEach {role} if:{_rare(w, 'Player')} {_verdict(w, 'Player')})"
    if kind < 0.6:
        cases = [f"(if {_test(w)} {_result(w)})" for _ in range(w.one(1, 2, 2))]
        inner = f"{{ {' '.join(cases)} }}" if len(cases) > 1 else cases[0]
        return f"(if {_rare(w)} {inner} {_result(w)})"
    return f"(if {_rare(w)} {_result(w)})"


def _match(w, name):
    """A match of short games for two."""
    w.players = w.one(2, 2, 2, 2, 2, 3, 1)
    count = w.one(1, 2, 2, 3)
    games = []
    for _ in range(count):
        after = w.maybe(0.5, f"next:{w.one(w.chance.randrange(count), f'(% (count Trials) {count})')}")
        game = w.one(*ROUNDS)
        worth = w.maybe(0.5, f"result:{_worth(w, game)}")
        games.append(f"(subgame {game} {after} {worth})")
    listed = f"{{ {' '.join(games)} }}" if count > 1 or w.chance.random() < 0.5 else games[0]
    rules = [_match_rule(w) for _ in range(w.chance.randint(1, 4))]
    rules.append(f"(if (>= (count Trials) {w.one(4, 6)}) (result P1 Win))")
    players = f"(players {w.players})" if w.players != 2 or w.chance.random() < 0.7 else ""
    return f"""(match "{name}" {players}
 (games {listed})
 (end {{ {' '.join(rules)} }}))
"""


def _worth(w, game):
    """What winning a round is worth. Java loses the way to the match once it has played the game before."""
    scores = ["(score Mover)", "(+ 1 (score P2))"] * 3 if game == '"Greater"' else []
    return w.one("1", "2", "3", "-1", "0", "(count Moves)", "(mover)", *scores)


def _match_rule(w):
    player, other = f"P{w.chance.randint(1, w.players)}", f"P{w.chance.randint(1, w.players)}"
    ahead = f"(> ({w.one('matchScore', 'score')} {player}) ({w.one('matchScore', 'score')} {other}))"
    rounds = f"({w.one('=', '>=')} (count Trials) {w.chance.randint(1, 4)})"
    worth = f"(>= (matchScore {player}) {w.chance.randint(1, 4)})"
    test = w.one(
        ahead, worth, worth, f"(and {rounds} {ahead})", rounds, f"(and {rounds} {_every(w)})", f"(is Active {player})",
        f"(and {rounds} (= {w.players} (count Active)))", f"(and {rounds} (is Mover {player}))",
    )  # fmt: skip
    if w.chance.random() < 0.2:
        looked = f"(>= (score Player) {w.chance.randint(1, 4)})"
        return f"(forEach {w.one('', 'NonMover')} if:{looked} {_match_result(w, 'Player')})"
    inner = w.maybe(0.15, f"(if {ahead} {_match_result(w, other)})")
    return f"(if {test} {inner} {_match_result(w, player)})"


def _match_result(w, player):
    """Most matches are won, but Java also knows what to do with the other results."""
    if w.chance.random() < 0.1:
        return w.one("(byScore)", f"(byScore misere:{_every(w)})", f"(byScore {{ (score P1 {_amount(w)}) }})")
    if w.players == 1:
        return "(result P1 Win)"
    if w.chance.random() < 0.2:
        who = w.one(player, "All", "Each") if player != "Player" else w.one(player, "All")
        return f"(result {who} {w.one('Loss', 'Draw', 'Draw', 'Tie', 'Abandon', 'Crash')})"
    return f"(result {w.one(player, player, player, 'Mover', 'Next', 'Prev')} Win)"
