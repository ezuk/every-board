#!/usr/bin/env python3
"""Finds out what this version of the engine leaves out, by trying every rule, argument and word
that no game uses. Writes support.json: what it says about each part that does not work.

Usage: tools/language/probe.py [--check] [--show]

It needs the engine: cargo build --release -p ludii-runner
"""
import json
import pathlib
import subprocess
import sys
import tempfile
import tomllib

from model import HERE, KINDS, Language
from table import ROOT

OUT = HERE / "support.json"
ENGINE = ROOT / "target/release/ludii"

# Something to write for each type of argument.
SAMPLES = {
    "condition": "(is Empty (to))", "number": "1", "size": "3", "decimal number": "0.5",
    "sites": "(sites Bottom)", "list of numbers": "{1 2}", "range": "(range 1 2)", "directions": "Orthogonal",
    "effect": "(remove (last To))", "moves": "(move Pass)", "board shape": "(square 4)",
    "start rule": '(place "Disc1" 1)', "result": "(result Mover Win)", "end rule": "(if (is Line 3) (result Mover Win))",
    "graphics": "(board Style Go)", "information": '(id "1")', "next phase": '(nextPhase "Movement")',
    "phase": '(phase "Movement" (play (move Pass)))', "equipment": '(piece "Ball" Each)', "board": "(board (square 5))",
    "rules": "(rules (play (move Pass)) (end (if (all Passed) (result Each Draw))))", "players": "(players 2)",
    "mode": "(mode Alternating)", "rule for every move": "(swap)",
    "java.lang.String": '"Disc"', "java.lang.Boolean": "True", "boolean": "True", "java.lang.Integer": "1",
    "int": "1", "java.lang.Float": "0.5", "float": "0.5",
    "game.util.moves.From": "(from)", "game.util.moves.To": "(to if:(is Empty (to)))", "game.util.moves.Between": "(between)",
    "game.util.moves.Player": "(player 1)", "game.util.moves.Piece": '(piece "Disc")',
    "game.rules.play.moves.nonDecision.effect.Then": "(then (moveAgain))",
    "game.rules.play.moves.nonDecision.effect.Apply": "(apply (remove (to)))",
    "game.util.directions.DirectionFacing": "N", "game.util.moves.Flips": "(flips 1 2)",
    "game.equipment.container.board.Track": '(track "Track" {0..3})',
    "game.util.math.Pair": "(pair 1 2)", "game.util.math.Count": '(count "Disc" 1)',
    "game.util.end.Score": "(score P1 1)", "game.util.end.Payoff": "(payoff P1 1.0)",
    "game.util.equipment.Hint": "(hint {0 1} 2)", "game.util.equipment.Values": "(values Cell (range 0 3))",
    "game.util.graph.Poly": "(poly {{0 0} {0 3} {3 3} {3 0}})",
    "metadata.graphics.util.colour.Colour": "(colour Red)", "game.functions.range.Range": "(range 1 2)",
    "game.players.Player": "(player N)", "game.equipment.component.tile.Path": "(path from:0 to:1 colour:1)",
    "game.util.equipment.Card": "(card Ace rank:1 value:1)", "game.match.Games": '(games {(subgame "Tic-Tac-Toe" next:0)})',
    "game.match.Subgame": '(subgame "Tic-Tac-Toe" next:0)', "game.rules.end.End": "(end (if (is Line 3) (result Mover Win)))",
    "game.rules.play.Play": "(play (move Pass))", "game.rules.start.Start": '(start (place "Disc1" 1))',
    "game.rules.meta.Meta": "(meta (swap))", "game.equipment.Equipment": '(equipment {(board (square 3)) (piece "Disc" Each)})',
    "metadata.info.Info": '(info (id "1"))', "metadata.graphics.Graphics": "(graphics (board Style Go))",
}  # fmt: skip
FIRST_WORDS = {
    "game.types.play.RoleType": "Mover", "game.types.board.SiteType": "Cell", "game.types.board.StepType": "F",
}  # fmt: skip


class Prober:
    """Makes up a text for each part of the language."""

    def __init__(self, language):
        self.language, self.read = language, set()
        self.given = tomllib.loads((HERE / "samples.toml").read_text())
        self.left_out = set(self.given.pop("left_out"))

    def value(self, parameter, word=None):
        name = parameter.type
        if word:
            text = word
        elif name in SAMPLES:
            text = SAMPLES[name]
        elif name in KINDS:
            text = SAMPLES[KINDS[name]]
        elif self.language.is_words(name):
            text = FIRST_WORDS.get(name) or self.language.words(name)[0]
        else:
            return None
        for _ in range(parameter.depth):
            text = f"{{{text} {text}}}" if parameter.depth > 1 or parameter.type != "game.types.board.StepType" else f"{{{text}}}"
        return f"{parameter.name}:{text}" if parameter.labelled else text

    def text(self, entry, shape, extra=None, word=None):
        """A call with what the form needs, and one more argument."""
        form = shape.form
        selector = self.language.selector(form)
        needed = [i for i, p in enumerate(form.parameters) if not p.optional]
        if entry.word and selector is not None and selector.optional:
            needed.insert(0, 0)
        for kind, detail in form.checks:
            if kind in ("exactly-one", "at-least-one"):
                names = detail.split(",")
                options = [i for i, p in enumerate(form.parameters) if p.name in names]
                if not set(options) & set(needed) and extra not in options:
                    needed.append(options[0])
        if extra is not None and extra not in needed:
            needed.append(extra)
        parts = [entry.name.split(" ")[0]]
        for index in sorted(needed):
            parameter = form.parameters[index]
            chosen = entry.word if parameter is selector else word if index == extra else None
            text = self.value(parameter, chosen)
            if text is None:
                return None
            parts.append(text)
        return f"({' '.join(parts)})"

    def samples(self, entry):
        """The texts of samples.toml for a rule."""
        for name in (entry.key, entry.title):
            if name in self.given:
                self.read.add(name)
                return self.given[name]
        return {}


def frame(entry):
    return {"effect": "consequence"}.get(entry.kind, entry.kind)


def attempt(pairs):
    """What the engine says about texts, and digests of the games played with them."""
    with tempfile.TemporaryDirectory() as folder:
        texts, results = pathlib.Path(folder) / "texts.json", pathlib.Path(folder) / "results.json"
        texts.write_text(json.dumps(pairs))
        subprocess.run([ENGINE, "check", "examples", "try", texts, results], check=True, stdout=subprocess.DEVNULL)
        return json.loads(results.read_text())


def parts(language, prober):
    """The key, the kind and a text for everything that no game uses."""
    for entry in language.entries:
        kind, given = frame(entry), prober.samples(entry)
        if entry.kind == "graphics":
            continue
        if entry.count + entry.chosen == 0:
            text = given.get("all") or next((t for s in entry.forms for t in s.examples), None)
            yield entry.key, kind, text or prober.text(entry, entry.forms[0])
            continue
        for number, shape in enumerate(entry.forms, 1):
            if not language.used(entry, shape):
                yield f"{entry.key}#{shape.form.index}", kind, given.get(str(number)) or prober.text(entry, shape)
                continue
            for index, parameter in enumerate(shape.form.parameters):
                if not language.used(entry, shape, index) and language.can_be_written(parameter):
                    name = f"{number}.{parameter.name}" if len(entry.forms) > 1 else parameter.name
                    text = given.get(f"{name}#{index}") or given.get(name)
                    text = text or prober.text(entry, shape, index)
                    yield f"{entry.key}#{shape.form.index}#{index}", kind, text


def words(language, prober):
    """The same for words of the sets that arguments take."""
    used = set()
    for line in (ROOT / "fixtures/checklist.tsv").read_text().splitlines():
        kind, *rest = line.split("\t")
        if kind == "word" and int(rest[1]) + int(rest[2]):
            used.add(rest[0])
    done = set()
    for entry in language.entries:
        if entry.kind == "graphics" or not entry.count + entry.chosen:
            continue
        for shape in entry.forms:
            for index, parameter in enumerate(shape.form.parameters):
                name = parameter.type
                if name in done or not language.is_words(name) or parameter is language.selector(shape.form):
                    continue
                if not language.used(entry, shape, index):
                    continue
                done.add(name)
                for word in language.words(name):
                    if f"{name} {word}" not in used:
                        text = prober.samples(entry).get(f"{parameter.name}={word}")
                        text = text or prober.text(entry, shape, index, word)
                        yield f"{name}={word}", frame(entry), text


def main():
    language = Language()
    prober = Prober(language)
    wanted = [*parts(language, prober), *words(language, prober)]
    if unknown := set(prober.given) - prober.read:
        sys.exit(f"samples.toml has texts for {unknown}")
    missing = [key for key, _, text in wanted if text is None]
    if missing:
        sys.exit(f"nothing to try for {missing}")
    results = attempt([[kind, text] for _, kind, text in wanted])
    found, unclear = {}, []
    for (key, kind, text), (problem, *_) in zip(wanted, results):
        if "does not support" in problem:
            found[key] = problem.partition("does not support ")[2]
        elif problem and key in prober.left_out:
            found[key] = problem.split(": ", 1)[1]
        elif problem:
            unclear.append(f"{key} | {kind} | {text} | {problem}")
    if "--show" in sys.argv:
        print("\n".join(unclear))
    print(f"{len(wanted)} parts tried, {len(found)} left out, {len(unclear)} not clear")
    text = json.dumps(found, indent=1, sort_keys=True) + "\n"
    if "--check" in sys.argv:
        sys.exit(OUT.read_text() != text or bool(unclear))
    OUT.write_text(text)


if __name__ == "__main__":
    main()
