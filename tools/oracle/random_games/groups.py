"""Random questions about groups, connections, shapes and territory, after every piece that is placed."""

from words import STYLES, ask, placing_game, yes_or_no

__all__ = ["STYLES", "write"]


def write(w, name):
    """The text of a game."""
    # Java stops at some questions about hands and stacks, so games with those ask less.
    count = 4 if w.style in ("hand", "stack") else 12
    questions = [_number(w) if w.chance.random() < 0.5 else yes_or_no(_condition(w)) for _ in range(count)]
    if w.is_pyramid:
        top = "(sites Group at:(last To) isVisible:True)"
        questions.append(yes_or_no(f"(is Freedom {top} (last To))"))
        questions.append(yes_or_no("(is PyramidCorners froms:(sites Occupied by:Mover))"))
    rules = ask(questions)
    # Leaves the places changed before the first question.
    rules.insert(0, "(if (all Groups of:(is Occupied (to)) if:(= 0 1)) (pass))")
    if w.chance.random() < 0.5:
        rules.insert(w.chance.randrange(len(rules)), _each_group(w))
    owned = [
        "(regions P1 {(sites Side N) (sites Side S)})",
        "(regions P2 {(sites Side E) (sites Side W)})",
        "(regions P3 {(sites Side N) (sites Side E)})",
        "(regions P4 (sites Corners))",
    ]
    return placing_game(w, name, rules, " ".join(owned[: w.players]))


def _each_group(w):
    size = "(+ (* 100 (from)) (+ (to) (count Sites in:(sites))))"
    count = f'(set Var "groups" (+ (* 1000 (var "groups")) {size}))'
    return f"(forEach Group {w.site_type()} {w.directions()} {_if(w, 0.6)} {count})"


def _if(w, share):
    return w.maybe(share, "if:" + w.condition())


def _visible(w):
    return w.maybe(0.5, "isVisible:True") if w.is_pyramid else ""


def _number(w):
    kind, directions = w.site_type(), w.directions()
    visible = _visible(w)
    biggest = w.maybe(0.4, w.sites()) + " " + _if(w, 0.6)
    of = w.one("", w.one("Mover", "Next", "P1", "P2", "All", "Shared", "Each", "Neutral"),
               "of:" + w.number(), "if:" + w.condition())  # fmt: skip
    sizes = f"(sizes Group {kind} {directions} {of} {w.maybe(0.3, 'min:' + w.number())} {visible})"
    spread = w.one("", "", "Orthogonal", "All", "Diagonal")
    return w.one(
        f"(size Group {kind} at:{w.site()} {directions} {_if(w, 0.5)})",
        f"(count Liberties {kind} {w.maybe(0.6, 'at:' + w.site())} {directions} {_if(w, 0.4)})",
        f"(count Groups {kind} {directions} {_if(w, 0.6)} {w.maybe(0.4, 'min:' + w.number())})",
        f"(count SizeBiggestGroup {kind} {directions} {visible or biggest})",
        f"(size Territory {kind} {w.role()} {spread})",
        w.one("(size Array {})", "(max {})", "(min {})").format(sizes),
        f"(count Sites in:(sites Group {kind} at:{w.site()} {directions} {_if(w, 0.5)} {visible}))",
        f"(count Sites in:(sites Group {kind} from:{w.sites()} {directions} {_if(w, 0.5)} {visible}))",
        w.one("(from)", "(to)", "(site)", "(count Sites in:(sites))",
              "(max (array (union (sites Group at:(last To)) (sites Corners))))"),
    )  # fmt: skip


def _regions(w, *words):
    """What has to be connected: a word, the regions of a player, or a list."""
    listed = "{" + " ".join(w.sites() for _ in range(w.chance.randint(1, 3))) + "}"
    owner = w.one("Mover", "Next", "P1", "P2", "Prev")
    return w.one(w.one(*words), owner, listed, listed)


def _condition(w):
    kind, directions = w.site_type(), w.directions()
    least = w.maybe(0.5, w.one("1", "2", "3", "(mover)", "(next)"))
    sides = _regions(w, "Sides", "SidesNoCorners", "Corners")
    connected = f"(is Connected {least} {kind} {w.maybe(0.4, 'at:' + w.site())} {directions} {sides})"
    # Java goes through the sides of a board in an order that changes from run to run.
    blocked = f"(is Blocked {w.maybe(0.5, w.number())} {kind} {directions} {_regions(w, 'Corners')})"
    around = w.one("", "", "surround:" + w.player(), "{P1 Neutral}", "{Mover Next}", "surround:Neutral")
    colour = w.one("", "(mover)", "(next)", "1")
    loop = f"(is Loop {kind} {around} {directions} {colour} {w.maybe(0.2, w.site())})"
    big = w.one("(< 1 (count Sites in:(sites)))", "(is In (last To) (sites))", "(is Odd (from))",
                "(> 5 (count Sites in:(sites)))")  # fmt: skip
    options = [
        connected,
        connected,
        blocked,
        loop,
        loop,
        f"(all Groups {kind} {directions} {w.maybe(0.6, 'of:' + w.condition())} if:{big})",
        f"(all Different {w.sites()} if:{w.condition('site')})",
    ]
    owner = w.one("Mover", "Next", "P1", "P2")
    start = w.maybe(0.3, "from:" + w.site())
    if w.is_pyramid:
        options.append(f"(is PyramidCorners froms:{w.sites()})")
    if w.kind == "Vertex":
        options.append(f"(is Path Vertex {start} {owner} length:{w.range()})")
    if w.kind == "Edge":
        tree = w.one("Mover", "Next", "P1", "P2", "Neutral", "(player 1)", "(player 2)")
        degree = w.one("", "k:1", "k:2", "odd:True", "even:True")
        options += [
            f"(is Tree {tree})",
            f"(is SpanningTree {tree})",
            f"(is RegularGraph {tree} {degree})",
            f"(is Path Edge {start} {owner} length:{w.range()} {w.maybe(0.4, 'closed:True')})",
        ]
    return w.one(*options)
