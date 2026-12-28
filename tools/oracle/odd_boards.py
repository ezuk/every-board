#!/usr/bin/env python3
"""Writes random equipment, one per line: boards that no game has, mostly small and often strange.

Usage: tools/oracle/odd_boards.py [count] [seed]

It uses every board construct that the games use, with sizes that are too small, empty or negative,
operators inside one another, outlines in either direction, and tracks, hands and dice beside them.
tools/oracle/boards.sh odd has Java build each line, and ludii check boards odd compares.
"""

import random
import sys

SITES = ["Cell", "Vertex", "Edge"]
DIAGONALS = ["Implied", "Solid", "SolidNoSplit", "Alternating", "Concentric", "Radiating"]


class Boards:
    def __init__(self, seed):
        self.random = random.Random(seed)

    def pick(self, *options):
        """One of some texts, or of some ways to make one."""
        option = self.random.choice(options)
        return option() if callable(option) else option

    def chance(self, share):
        return self.random.random() < share

    def some(self, make, low, high, between=" "):
        return between.join(make() for _ in range(self.random.randint(low, high)))

    def maybe(self, text, share=0.5):
        """A text with a space before it, or nothing."""
        return " " + (text() if callable(text) else text) if self.chance(share) else ""

    # Numbers

    def size(self, low=1, high=4):
        """A size, now and then too small or written as a sum."""
        if self.chance(0.03):
            return str(self.random.randint(-2, 0))
        size = self.random.randint(low, high)
        if self.chance(0.1):
            part = self.random.randint(0, 3)
            return self.pick(f"(+ {size - part} {part})", f"(- {size + part} {part})", f"(* {{1 {size} 1}})",
                             f"(/ {size * 2 + 1} 2)", f"(^ {size} 1)", f"(min {size} {size + part})")
        return str(size)

    def whole(self, low, high):
        """A size where a sum is not allowed."""
        return str(self.random.randint(-2, 0) if self.chance(0.03) else self.random.randint(low, high))

    def amount(self):
        """A number with a fraction."""
        if self.chance(0.1):
            return self.pick("(/ 1 3)", "(* .5 .5)", "(+ {.1 .2 .3})", "(- 1.0 .25)")
        return self.random.choice(["0", "1", "2", "-1", ".5", "-.5", ".25", "1.5", ".1", ".01", ".333", "-2.75", "3"])

    def degrees(self):
        return self.random.choice(["0", "30", "45", "60", "90", "180", "-90", "15", "37.5", "360", "720", "1"])

    def flag(self):
        return self.random.choice(["True", "False"])

    def sides(self):
        return "{" + self.some(lambda: str(self.random.choice([1, 1, 2, 2, 3, 4, -1, -2, 0])), 1, 8) + "}"

    def outline(self):
        low, high = self.random.choice([(-1, 4), (0, 3), (-3, 3), (0, 6)])
        whole = self.chance(0.5)

        def number():
            value = self.random.uniform(low, high)
            return str(round(value)) if whole else f"{value:.{self.random.randint(1, 2)}f}"

        if self.chance(0.4):
            a, b, c, d = (number() for _ in range(4))
            corners = [f"{{{a} {b}}}", f"{{{a} {d}}}", f"{{{c} {d}}}", f"{{{c} {b}}}"]
            if self.chance(0.3):
                corners.reverse()
        else:
            corners = [f"{{{number()} {number()}}}" for _ in range(self.random.randint(1, 7))]
        turns = self.maybe(lambda: f"rotns:{self.random.randint(-3, 6)}", 0.15)
        return f"(poly {{{' '.join(corners)}}}{turns})"

    # Boards made from a size or an outline

    def square(self):
        diagonals = self.random.choice(DIAGONALS)
        if self.chance(0.3):
            outline = self.pick(self.outline, self.sides)
            return f"(square {outline}{self.maybe('diagonals:' + diagonals, 0.4)})"
        shape = self.maybe(lambda: self.random.choice(["Square", "Diamond", "Limping"]), 0.5)
        how = self.pick("", "", f" diagonals:{diagonals}", f" diagonals:{diagonals}", f" pyramidal:{self.flag()}")
        return f"(square{shape} {self.size()}{how})"

    def rectangle(self):
        diagonals = self.maybe("diagonals:" + self.random.choice(DIAGONALS), 0.4)
        return f"(rectangle {self.size()}{self.maybe(self.size, 0.7)}{diagonals})"

    def hex(self):
        if self.chance(0.35):
            return f"(hex {self.pick(self.outline, self.sides)})"
        shapes = ["Hexagon", "Triangle", "Diamond", "Prism", "Star", "Limping", "Square", "Rectangle"]
        shape = self.random.choice(shapes)
        size = self.size(1, 2 if shape == "Star" else 3)
        return f"(hex{self.pick('', ' ' + shape)} {size}{self.maybe(self.size, 0.3)})"

    def tri(self):
        if self.chance(0.35):
            return f"(tri {self.pick(self.outline, self.sides)})"
        shapes = ["Hexagon", "Triangle", "Diamond", "Prism", "Star", "Limping", "Square", "Rectangle"]
        shape = self.random.choice(shapes)
        size = self.size(1, 2 if shape == "Star" else 4)
        return f"(tri{self.pick('', ' ' + shape)} {size}{self.maybe(self.size, 0.3)})"

    def brick(self):
        shape = self.random.choice(["Square", "Rectangle", "Limping", "Diamond", "Prism", "Spiral"])
        trim = self.maybe(lambda: f"trim:{self.flag()}", 0.4)
        return f"(brick{self.maybe(shape, 0.8)} {self.size(1, 3)}{self.maybe(lambda: self.size(1, 3), 0.3)}{trim})"

    def celtic(self):
        return self.pick(lambda: f"(celtic {self.size()}{self.maybe(self.size)})",
                         lambda: f"(celtic {self.pick(self.outline, self.sides)})")

    def quadhex(self):
        return f"(quadhex {self.size()}{self.maybe(lambda: 'thirds:' + self.flag())})"

    def tiling(self):
        kind = self.random.choice(["T31212", "T333333_33434", "T33336", "T33344", "T33434", "T3464", "T3636",
                                   "T4612", "T488"])
        if self.chance(0.1) and kind in ["T31212", "T333333_33434", "T33336", "T33434", "T4612"]:
            return f"(tiling {kind} {self.pick(self.outline, self.sides)})"
        second = self.maybe(lambda: self.size(1, 3), 0.3 if kind != "T3464" else 0)
        return f"(tiling {kind} {self.size(1, 2 if kind in ['T4612', 'T31212'] else 3)}{second})"

    def regular(self):
        return f"(regular{self.maybe('Star', 0.3)} {self.size(1, 9)})"

    def repeat(self):
        def pair():
            return f"{{{self.random.choice(['1', '1.5', '2', '0', '-1'])} {self.amount()}}}"

        polygons = self.pick(self.outline, lambda: "{" + self.some(self.outline, 1, 2) + "}")
        return f"(repeat {self.size(1, 3)} {self.size(1, 3)} step:{{{pair()} {pair()}}} {polygons})"

    def spiral(self):
        clockwise = self.maybe(lambda: "clockwise:" + self.flag(), 0.4)
        return f"(spiral turns:{self.size(1, 5)} sites:{self.size(1, 60)}{clockwise})"

    def wedge(self):
        return f"(wedge {self.size(1, 5)}{self.maybe(lambda: self.size(1, 5))})"

    def concentric(self):
        parts = ["midpoints", "joinMidpoints", "joinCorners"]
        flags = "".join(self.maybe(lambda part=part: f"{part}:{self.flag()}", 0.3) for part in parts)
        if self.chance(0.4):
            cells = "{" + self.some(lambda: str(self.random.choice([0, 1, 2, 3, 4, 4, 6, 8, 8, 12, 16])), 1, 5) + "}"
            return f"(concentric {cells}{self.maybe(lambda: 'stagger:' + self.flag(), 0.4)})"
        what = self.pick("Square", "Triangle", "Hexagon", lambda: f"sides:{self.size(3, 8)}")
        return f"(concentric {what} rings:{self.size()}{flags})"

    def literal(self):
        """Points joined by number."""
        count = self.random.randint(1, 8)
        points = [f"{{{self.random.randint(0, 3)}{self.pick('', '', '.5')} {self.random.randint(0, 3)}"
                  f"{self.maybe(self.amount, 0.05)}}}" for _ in range(count)]
        if self.chance(0.8):
            points = list(dict.fromkeys(points))
        last = len(points) - 1 + (1 if self.chance(0.05) else 0)
        edges = self.some(lambda: f"{{{self.random.randint(0, last)} {self.random.randint(0, last)}}}", 0, 10)
        joined = self.maybe(f"edges:{{{edges}}}", 0.9)
        return f"(graph vertices:{{{' '.join(points)}}}{joined})"

    def layered(self):
        """Lines above one another, some too close in height to be told apart."""
        height = self.random.choice([1, 0.2, 0.05])
        heights = [round(self.random.randint(0, 6) * height, 2) for _ in range(self.random.randint(2, 6))]
        places = [self.random.randint(0, 1) for _ in heights]
        points = " ".join(f"{{{x} 0 {z}}} {{{x} 1 {z}}}" for x, z in zip(places, heights))
        lines = " ".join(f"{{{2 * n} {2 * n + 1}}}" for n in range(len(heights)))
        return f"(graph vertices:{{{points}}} edges:{{{lines}}})"

    def round(self):
        """A round board without some of its points, often without its centre."""
        base = self.pick(self.spiral, lambda: f"(concentric {{{self.some(lambda: str(self.random.choice([1, 4, 8])), 1, 3)}}})")
        base = self.pick(base, f"(renumber {base})")
        gone = self.pick("0", "0 0", lambda: self.some(lambda: str(self.random.randint(0, 9)), 1, 8))
        return f"(remove {base} vertices:{{{gone}}})"

    def simple(self):
        return self.pick(self.layered, self.round, self.square, self.square, self.square, self.rectangle, self.hex,
                         self.tri, self.brick, self.celtic, self.quadhex, self.tiling, self.tiling, self.regular,
                         self.repeat, self.spiral, self.wedge, self.concentric, self.concentric, self.literal, self.literal)

    # Boards made from other boards

    def point(self, height=0.0):
        def number():
            return self.random.choice([str(self.random.randint(-1, 5)), f"{self.random.randint(-1, 4)}.5",
                                       self.amount()])

        return f"{{{number()} {number()}{self.maybe(self.amount, height)}}}"

    def add(self, inside):
        def corners(low, high):
            return "{" + self.some(self.point, low, high) + "}"

        def numbers(low, high):
            return "{" + self.some(lambda: str(self.random.randint(0, 9)), low, high) + "}"

        def curve():
            return f"{{{self.point()} {self.point()} {self.point()} {self.point()}}}"

        parts = [inside if self.chance(0.9) else ""]
        if self.chance(0.4):
            parts.append(f"vertices:{{{self.some(lambda: self.point(0.05), 1, 4)}}}")
        if self.chance(0.4):
            edges = self.pick(lambda: self.some(lambda: corners(2, 2), 1, 3), lambda: self.some(lambda: numbers(2, 2), 1, 3))
            parts.append(f"edges:{{{edges}}}")
        if self.chance(0.2):
            parts.append(f"edgesCurved:{{{self.some(curve, 1, 2)}}}")
        if self.chance(0.4):
            # Cells by vertex number are left out. Random ones miss an edge, which is an error in the
            # engine, while Java can go on with half a cell.
            parts.append(f"cells:{{{self.some(lambda: corners(3, 5), 1, 2)}}}")
        if self.chance(0.3):
            parts.append(f"connect:{self.flag()}")
        return f"(add {' '.join(part for part in parts if part)})"

    def remove(self, inside):
        if self.chance(0.2):
            return f"(remove {inside} {self.outline()}{self.maybe(lambda: 'trimEdges:' + self.flag(), 0.4)})"

        def numbers(low, high):
            return "{" + self.some(lambda: str(self.random.randint(0, 12)), low, high) + "}"

        def corners(low, high):
            return "{" + self.some(self.point, low, high) + "}"

        parts = [inside]
        if self.chance(0.5):
            cells = self.pick(lambda: numbers(1, 4), lambda: numbers(1, 4), lambda: "{" + corners(3, 4) + "}")
            parts.append(f"cells:{cells}")
        if self.chance(0.4):
            edges = self.pick(lambda: self.some(lambda: numbers(2, 2), 1, 4), lambda: self.some(lambda: corners(2, 2), 1, 4))
            parts.append(f"edges:{{{edges}}}")
        if self.chance(0.5):
            parts.append(f"vertices:{self.pick(lambda: numbers(1, 4), lambda: corners(1, 3))}")
        if self.chance(0.3):
            parts.append(f"trimEdges:{self.flag()}")
        return f"(remove {' '.join(parts)})"

    def several(self, name, depth):
        connect = self.maybe(lambda: "connect:" + self.flag(), 0.3) if name != "intersect" else ""
        if self.chance(0.7):
            return f"({name} {self.graph(depth - 1)} {self.graph(depth - 1)}{connect})"
        graphs = self.some(lambda: self.graph(depth - 1), 1, 3)
        return f"({name} {{{graphs}}}{connect})"

    def operator(self, depth):
        name = self.random.choice(["add", "add", "remove", "remove", "union", "merge", "intersect", "clip", "keep", "hole",
                                   "trim", "dual", "subdivide", "splitCrossings", "complete", "makeFaces",
                                   "renumber", "rotate", "scale", "shift", "shift", "skew"])
        if name in ["union", "merge", "intersect"]:
            return self.several(name, depth)
        inside = self.graph(depth - 1)
        if name in ["add", "remove"]:
            return getattr(self, name)(inside)
        if name in ["clip", "keep", "hole"]:
            return f"({name} {inside} {self.outline()})"
        if name == "subdivide":
            return f"(subdivide {inside}{self.maybe(lambda: 'min:' + self.size(1, 5))})"
        if name == "complete":
            return f"(complete {inside}{self.maybe(lambda: 'eachCell:' + self.flag())})"
        if name == "renumber":
            kinds = self.random.sample(SITES, self.random.randint(0, 3))
            return f"(renumber {' '.join(kinds + [inside])})"
        if name == "rotate":
            return f"(rotate {self.degrees()} {inside})"
        if name == "scale":
            return f"(scale {self.amount()}{self.maybe(self.amount)}{self.maybe(self.amount, 0.05)} {inside})"
        if name == "shift":
            return f"(shift {self.amount()} {self.amount()}{self.maybe(self.amount, 0.15)} {inside})"
        if name == "skew":
            return f"(skew {self.random.choice(['.25', '.5', '-.5', '1', '0', '-.1'])} {inside})"
        return f"({name} {inside})"

    def graph(self, depth):
        return self.operator(depth) if depth > 0 and self.chance(0.75) else self.simple()

    # What goes round a board

    def track(self):
        def stop():
            return str(self.random.randint(0, 12))

        def step():
            way = self.random.choice(["N", "E", "S", "W", "N", "E", "S", "W", "NE", "SW", "NW", "SE"])
            return self.pick(way, f"{way}{self.random.randint(1, 3)}", stop)

        if self.chance(0.5):
            route = "{" + self.some(lambda: self.pick(stop, stop, stop, stop, "End"), 2, 8) + "}"
        else:
            route = f'"{stop()},{self.some(step, 1, 4, ",")}{self.pick("", ",End")}"'
        owner = self.maybe(lambda: self.random.choice(["P1", "P2", "Neutral", "Shared", "All", "Each"]), 0.4)
        loop, directed = (self.maybe(lambda word=word: f"{word}:{self.flag()}", 0.4) for word in ["loop", "directed"])
        return f'(track "T{self.random.randint(1, 3)}"{route and " " + route}{loop}{owner}{directed})'

    def tracks(self):
        return self.pick(self.track, lambda: "{" + self.some(self.track, 1, 3) + "}")

    def board(self):
        chance = self.random.random()
        if chance < 0.02:
            tiling = self.random.choice(["Square", "Hexagonal", "Triangular"])
            return f"(boardless {tiling}{self.maybe(lambda: self.size(1, 9), 0.9)})"
        if chance < 0.05:
            store = self.maybe(lambda: "store:" + self.random.choice(["None", "Outer", "Inner"]))
            stores = self.maybe(lambda: f"numStores:{self.random.randint(0, 3)}", 0.1)
            return f"(mancalaBoard {self.whole(1, 7)} {self.whole(1, 7)}{store}{stores}{self.maybe(self.tracks, 0.3)})"
        if chance < 0.08:
            inside = self.pick(self.square, self.rectangle, self.tri, lambda: f"(square {self.size(3, 7)})",
                               lambda: f"(tri Triangle {self.size(3, 7)})", self.simple)
            loops, start = (self.maybe(lambda word=word: f"{word}:{self.whole(0, 3)}", 0.4) for word in ["loops", "from"])
            return f"(surakartaBoard {inside}{loops}{start})"
        graph = self.graph(self.random.choice([0, 1, 1, 2, 2, 3]))
        use = self.maybe(lambda: f"use:{self.random.choice(['Vertex', 'Vertex', 'Edge', 'Cell'])}", 0.55)
        return f"(board {graph}{self.maybe(self.tracks, 0.1)}{use})"

    def beside(self):
        """A hand, dice, a deck or pieces."""
        def faces(low, high):
            return "{" + self.some(lambda: str(self.random.randint(0, 6)), low, high) + "}"

        def dice():
            count = self.random.randint(1, 4)
            sides = self.random.choice([2, 3, 4, 6, 6, 8])
            how = self.pick("", f" d:{sides}", f" d:{sides} from:{self.random.randint(0, 2)}",
                            f" d:{sides} faces:{{{' '.join(str(self.random.randint(0, 9)) for _ in range(sides))}}}",
                            lambda: f" facesByDie:{{{' '.join(faces(2, 6) for _ in range(count))}}}")
            return f"(dice{how}{self.maybe(lambda: self.random.choice(['P1', 'P2', 'Shared', 'Each']), 0.2)} num:{count})"

        roles = ["P1", "P2", "Each", "Shared", "Neutral", "All"]
        return self.pick(lambda: f"(hand {self.random.choice(roles)}{self.maybe(lambda: f'size:{self.random.randint(1, 9)}')})",
                         dice, "(deck)", lambda: f"(dominoes{self.maybe(lambda: f'upTo:{self.random.randint(0, 5)}')})",
                         lambda: f'(piece "Ball{self.maybe("3", 0.1).strip()}" {self.random.choice(roles)}'
                                 f'{self.maybe(lambda: self.random.choice(["N", "SE"]), 0.3)})',
                         lambda: f'(tile "Tile" {self.random.choice(roles)} '
                                 f'{{{" ".join(self.random.choice("FFLR") for _ in range(self.random.randint(1, 5)))}}})',
                         lambda: f'(tile "Tile" {self.random.choice(roles)} numSides:{self.random.choice([3, 4, 6])})')

    def equipment(self):
        others = self.random.choice([0, 0, 0, 1, 2, 3])
        return " ".join([self.board()] + [self.beside() for _ in range(others)])


def main():
    count, seed = (int(text) for text in (sys.argv[1:] + ["1000", "1"][len(sys.argv) - 1:])[:2])
    boards, seen = Boards(seed), set()
    while len(seen) < count:
        text = boards.equipment()
        if text not in seen:
            seen.add(text)
            print(text)


if __name__ == "__main__":
    main()
