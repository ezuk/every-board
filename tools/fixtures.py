#!/usr/bin/env python3
"""Copies a few recorded games, unchanged, from the Java checkout into fixtures/recordings.

With them the ordinary tests replay whole games without Java or its checkout.
Usage: tools/fixtures.py [ludii-checkout]   copies them and writes the register
       tools/fixtures.py --check            compares all fixtures with the register

fixtures/register.tsv lists every fixture: path, SHA-256, bytes, where it comes from.
"""
import hashlib
import pathlib
import shutil
import sys

FIXTURES = pathlib.Path(__file__).resolve().parent.parent / "fixtures"
REGISTER = FIXTURES / "register.tsv"

# One or two small games for each kind of play that the engine handles.
RECORDINGS = [
    "board/hunt/Wolf and Sheep",
    "board/race/escape/Dodgem",
    "board/race/score/Pasa",
    "board/space/blocking/Isolation",
    "board/space/blocking/Tron",
    "board/war/replacement/stalemate/Clobber",
    "experimental/Greater",
    "math/Iterated Prisoners Dilemma",
    "math/hand/Chopsticks",
    "math/nim/Nim",
    "puzzle/planning/Buttons And Lights",
    "puzzle/planning/Monty Hall Problem",
]

SOURCES = {
    "games": "Written for this project",
    "nasty": "Written for this project",
    "recordings": "Ludii, Player/res/random_trials, copied unchanged by tools/fixtures.py",
    "traces": "Written by Ludii itself through tools/oracle/golden.sh accept",
    "traces/puzzles": "Written by Ludii itself through tools/oracle/puzzles.py, shortened by ludii shorten",
    "saves": "Exported by the apps themselves",
    "state": "Written by Ludii itself through tools/oracle/StateProbe.java",
    "protocol": "Written by the tests of ludii-app with UPDATE_EXAMPLES=1",
    "scenes": "Written by ludii check scenes accept",
    "boards.tsv": "Written by ludii check boards accept",
    "odd-boards.tsv": "Written by ludii check boards odd accept, from tools/oracle/boards.sh odd",
    "inventory.tsv": "Written by ludii inventory accept",
    "checklist.tsv": "Written by ludii checklist accept",
    "scoreboard.tsv": "Written by ludii score accept",
    "endings": "Played by Ludii itself, kept by ludii endings keep",
    "endings.tsv": "Written for this project, checked by ludii check endings",
    "painting.txt": "Written by ludii paint sample accept",
    "no-computer.tsv": "Written by ludii opponents accept",
    "not-carried-out.tsv": "Written by tools/oracle/carried.py accept, with reasons by hand",
}


def rows():
    files = sorted(p for p in FIXTURES.rglob("*") if p.is_file() and p != REGISTER and p.name != ".DS_Store")
    for path in files:
        name = path.relative_to(FIXTURES)
        source = SOURCES.get("/".join(name.parts[:2]), SOURCES.get(name.parts[0]))
        if source is None:
            sys.exit(f"{name} has no known source. Add it to SOURCES.")
        data = path.read_bytes()
        yield f"{name.as_posix()}\t{hashlib.sha256(data).hexdigest()}\t{len(data)}\t{source}"


def write():
    lines = list(rows())
    REGISTER.write_text("# path, SHA-256, bytes, source. Written by tools/fixtures.py\n" + "\n".join(lines) + "\n")
    print(f"{len(lines)} fixtures")


def copy(checkout):
    source = checkout / "Player/res/random_trials"
    missing = [game for game in RECORDINGS if not (source / game / "RandomTrial_0.txt").is_file()]
    if missing:
        sys.exit(f"{checkout} has no recording of {', '.join(missing)}. Nothing was changed.")
    target = FIXTURES / "recordings"
    shutil.rmtree(target, ignore_errors=True)
    for game in RECORDINGS:
        (target / game).mkdir(parents=True)
        name = f"{game}/RandomTrial_0.txt"
        shutil.copyfile(source / name, target / name)
    write()


def check():
    listed = REGISTER.read_text().splitlines()[1:]
    differences = sorted(set(listed) ^ set(rows()))
    for line in differences:
        print("differs:", line)
    sys.exit(bool(differences))


if sys.argv[1:] == ["--check"]:
    check()
else:
    copy(pathlib.Path(sys.argv[1] if sys.argv[1:] else "/Users/ezuk/Documents/GitHub/Ludii"))
