#!/usr/bin/env python3
"""Draws the five piece pictures of our own as outlines, the form that `ludii art` reads.

Each picture is a list of parts in a square of 100 by 100:
  body    a closed shape in the colour of the piece, with a line around it
  line    an open line
  solid   a closed shape in the colour of the lines
A number after a part is the width of its line.
Usage: python3 -m venv venv && venv/bin/pip install skia-pathops && venv/bin/python art/outline.py
"""

import math
import pathlib
import re

import pathops

WIDTH = 4.4


def ellipse(x, y, rx, ry, turn=0):
    """An ellipse, turned clockwise by some degrees."""
    k = 0.5523
    points = [(1, 0), (1, k), (k, 1), (0, 1), (-k, 1), (-1, k), (-1, 0),
              (-1, -k), (-k, -1), (0, -1), (k, -1), (1, -k), (1, 0)]
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    at = [f"{x + px * rx * c - py * ry * s:.3f} {y + px * rx * s + py * ry * c:.3f}"
          for px, py in points]
    return f"M{at[0]}" + "".join("C" + " ".join(at[i:i + 3]) for i in (1, 4, 7, 10)) + "Z"


def mirrored(d):
    """The same path on the other side of the middle."""
    numbers = iter(range(10 ** 6))
    return re.sub(r"-?[\d.]+", lambda m: f"{100 - float(m[0]):.3f}" if next(numbers) % 2 == 0
                  else m[0], d)


def both(kind, d, *width):
    return [(kind, d, *width), (kind, mirrored(d), *width)]


PICTURES = {
    # Seen from above, walking up.
    "ant": [
        ("body", ellipse(50, 22, 10.5, 9)),
        ("body", ellipse(50, 43, 7.5, 11)),
        ("body", ellipse(50, 75, 14, 20)),
        *both("line", "M55 13C57 8 60 7 65 8L72 2", 3.4),
        *both("line", "M57 38L71 32L80 17"),
        *both("line", "M58 44L77 46L92 38"),
        *both("line", "M57 50L74 59L83 78"),
        *both("solid", ellipse(55.6, 20, 1.9, 2.3)),
        ("line", "M39 71C45 75 55 75 61 71", 3.2),
        ("line", "M39.5 81C45 85 55 85 60.5 81", 3.2),
    ],
    # Seen from the side, looking left, ready to jump.
    "grasshopper": [
        ("body", "M8 52C8 43 14 38 22 38C27 38 31 40 34 42L88 57C94 59 95 64 89 65"
                 "C70 68 50 68 34 66C28 69 22 69 17 67C11 64 8 59 8 52Z"),
        ("line", "M33 42C29 50 29 59 33 66", 3.4),
        ("solid", ellipse(17.5, 49, 2.6, 3.1)),
        ("line", "M20 38C24 24 36 17 52 18", 3.2),
        ("line", "M27 68L22 78L15 82"),
        ("line", "M39 67L40 78L34 83"),
        ("body", "M46 62C42 58 44 53 49 50L72 25C76 21 82 25 79 30L58 60C55 65 50 66 46 62Z"),
        ("line", "M77 27L90 83L81 83"),
    ],
    # The leaf of an oak on its stem.
    "leaf": [
        ("body", "M50 82C44 84 38 81 38 76C30 79 22 74 24 66C25 62 29 60 33 60"
                 "C24 60 17 54 19 46C21 40 27 39 32 41C26 37 24 30 29 25C33 21 39 23 41 27"
                 "C40 17 43 8 50 4C57 8 60 17 59 27C61 23 67 21 71 25C76 30 74 37 68 41"
                 "C73 39 79 40 81 46C83 54 76 60 67 60C71 60 75 62 76 66C78 74 70 79 62 76"
                 "C62 81 56 84 50 82Z"),
        ("line", "M50 20L50 97"),
        *both("line", "M50 45L63 33", 3.4),
        *both("line", "M50 60L70 50", 3.4),
        *both("line", "M50 73L66 68", 3.4),
    ],
    # Looking left, with its shell on its back.
    "snail": [
        ("body", "M9 86C5 86 5 81 8 79C15 74 16 66 14 57C12 48 16 41 23 41C31 41 34 48 33 56"
                 "C32 66 35 72 43 74L86 78C92 79 96 82 97 86Z"),
        ("body", ellipse(62, 49, 28, 27)),
        ("line", "M35 45C35 58 46 67 59 65C73 63 78 49 71 40C64 32 51 35 49 45"
                 "C49 52 58 55 62 48"),
        ("line", "M20 42L15 25"),
        ("line", "M27 42L31 25"),
        ("solid", ellipse(14, 22, 4, 4)),
        ("solid", ellipse(32, 22, 4, 4)),
    ],
    # A long beard under a hat whose tip has fallen over.
    "wizard": [
        ("body", "M30 52C28 68 34 88 50 97C66 88 72 68 70 52Z"),
        ("body", "M31 43C34 28 40 14 52 6C60 1 74 4 80 14C82 18 78 21 74 19C70 16 66 17 64 20"
                 "C64 28 67 36 69 43Z"),
        ("body", "M8 50C8 45 18 42 31 42L69 42C82 42 92 45 92 50C92 55 74 58 50 58"
                 "C26 58 8 55 8 50Z"),
        ("line", "M36 76C40 70 46 70 50 74C54 70 60 70 64 76", 3.6),
        *both("solid", ellipse(42, 65, 2, 2.4)),
        ("line", "M50 82L50 88", 3.2),
        ("line", "M36 34C46 38 56 38 66.5 34", 3.4),
        ("solid", ellipse(82.5, 20, 3.2, 3.2)),
    ],
}


def path_of(d):
    path = pathops.Path()
    for command, rest in re.findall(r"([MLCZ])([^MLCZ]*)", d):
        numbers = [float(n) for n in rest.split()]
        step = {"M": 2, "L": 2, "C": 6}.get(command, 0)
        if command == "Z":
            path.close()
        for i in range(0, len(numbers), step or 1):
            draw = {"M": path.moveTo, "L": path.lineTo, "C": path.cubicTo}[command]
            draw(*numbers[i:i + step])
    return path


def stroked(d, width=WIDTH):
    path = path_of(d)
    path.stroke(width, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    path.convertConicsToQuads(0.02)
    return path


def united(paths):
    whole = pathops.Path()
    for path in paths:
        whole = pathops.op(whole, path, pathops.PathOp.UNION, fix_winding=True)
    return whole


def lines_of(parts):
    """What is in the colour of the lines. A body covers the lines of the bodies before it."""
    whole = pathops.Path()
    for kind, d, *width in parts:
        if kind == "body":
            whole = pathops.op(whole, path_of(d), pathops.PathOp.DIFFERENCE, fix_winding=True)
        drawn = path_of(d) if kind == "solid" else stroked(d, *width)
        whole = united([whole, drawn])
    return whole


def written(path):
    """The outline as text, its largest part first. The last close is left out, as readers do."""
    parts, part = [], []
    for verb, points in path.segments:
        name = {"moveTo": "M", "lineTo": "L", "curveTo": "C", "qCurveTo": "Q"}.get(verb)
        if name is None:
            parts.append(part)
            part = []
            continue
        if name == "Q" and len(points) > 2:
            # Points between two control points are left out of the list.
            for i, control in enumerate(points[:-1]):
                last = i == len(points) - 2
                after = points[i + 1]
                end = after if last else tuple((a + b) / 2 for a, b in zip(control, after))
                part.append(("Q", (control, end)))
        else:
            part.append((name, points))

    def size(part):
        ends = [points[-1] for _, points in part]
        return max(x for x, _ in ends) - min(x for x, _ in ends)

    parts.sort(key=size, reverse=True)
    text = lambda part: "".join(
        name + " ".join(f"{x:.2f} {y:.2f}" for x, y in points) for name, points in part)
    return "Z\n".join(text(part) for part in parts) + "Z"


for name, parts in PICTURES.items():
    file = pathlib.Path(__file__).with_name(f"{name}.svg")
    file.write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">\n'
        f'<path d="{written(lines_of(parts))}"/>\n</svg>\n')
    print(name, file.stat().st_size)
