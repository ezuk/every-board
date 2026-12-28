"""Compares many small random games with live Java, to try combinations of rules that no real game has.

Writes games full of questions about one family of rules, lets Java play them at random, and replays every
play with our engine: each position, each legal move with all its changes, and the ending. The answers to the
questions are variables, so they are part of the position. Prints the question behind each difference.

Every module in this folder except `words` and `language` is a family. It has `STYLES` and `write(words, name)`.

Usage: python3 tools/oracle/random_games [--style plain] [--games 100] [--plays 1] [--seed 1] family
Needs a built `ludii` (cargo build --release -p ludii-runner) and the reference (tools/oracle/survey.sh build).
"""

import argparse
import collections
import importlib
import os
import pathlib
import re
import subprocess
import sys
import time

from words import Words

REPO = pathlib.Path(__file__).resolve().parents[3]
ORACLE = pathlib.Path(os.environ.get("ORACLE", REPO / "target/oracle"))
RUNNER = pathlib.Path(os.environ.get("RUNNER", REPO / "target/release/ludii"))
# Java plays the games in this many programs at once.
PROGRAMS = int(os.environ.get("JOBS", "2"))
SHOWN = 30


def write_games(family, options, folder):
    """Writes the games and the list of plays, and returns that list."""
    jobs = []
    for number in range(options.games):
        name = f"{options.family}-{options.style}-{options.seed}-{number}"
        words = Words(f"{options.seed} {number}", options.style)
        (folder / f"{name}.lud").write_text(family.write(words, name))
        for play in range(1, options.plays + 1):
            trace = folder / f"{name} {play}.jsonl"
            jobs.append(["play", folder, name, "default", play, options.turns, "random", trace])
    return jobs


class Player:
    """A Java program that plays some of the games one after the other."""

    def __init__(self, folder, part, jobs):
        self.folder, self.part = folder, part
        self.jobs = jobs
        self.log = folder / f"java-{part}.log"
        self.before = 0
        self.log.write_text("")
        self._start()

    def _start(self):
        listed = self.folder / f"jobs-{self.part}.tsv"
        listed.write_text("".join("\t".join(map(str, job)) + "\n" for job in self.jobs))
        self.before = len(self.results())
        env = {**os.environ, "NOBUILD": "1", "OUT": str(ORACLE)}
        with self.log.open("a") as log:
            command = ["tools/oracle/run.sh", "Traces", "batch", str(listed), "0", "1"]
            self.program = subprocess.Popen(command, cwd=REPO, env=env, stdout=log, stderr=log)
        self.seen, self.since = None, time.monotonic()

    def results(self):
        """The lines about games that are done."""
        return [line for line in self.log.open() if line.startswith(("OK ", "ERROR "))]

    def is_done(self, patience):
        """Whether all games are played. Goes on after a game in which Java dies, or in which nothing happens
        for this many seconds."""
        gone = self.program.poll() is not None
        at = len(self.results()) - self.before
        if at >= len(self.jobs):
            return gone
        if gone:
            return self._give_up(at, "Java came to a sudden end")
        trace = self.jobs[at][-1]
        written = at, trace.stat().st_size if trace.exists() else 0
        if written != self.seen:
            self.seen, self.since = written, time.monotonic()
        elif time.monotonic() - self.since > patience:
            self.stop()
            return self._give_up(at, "no end in sight")
        return False

    def stop(self):
        self.program.kill()
        self.program.wait()

    def _give_up(self, at, why):
        """Goes on with the games after this one, in a new program. Returns whether there are none."""
        self._leave(self.jobs[at][-1], why)
        self.jobs = self.jobs[at + 1 :]
        if self.jobs:
            self._start()
        return not self.jobs

    def _leave(self, trace, why):
        """Notes in a trace that Java did not come to an end."""
        text = trace.read_text(errors="ignore") if trace.exists() else ""
        whole = text[: text.rfind("\n") + 1]
        trace.write_text(f'{whole}{{"kind":"error","error":"{why}"}}\n')
        with self.log.open("a") as log:
            log.write(f"ERROR {trace}: {why}\n")


def play_in_java(jobs, folder, options):
    """Lets Java play every game, and counts what became of them."""
    until = time.monotonic() + options.seconds
    players = [Player(folder, part, jobs[part::PROGRAMS]) for part in range(PROGRAMS) if jobs[part::PROGRAMS]]
    try:
        while not all([player.is_done(options.patience) for player in players]):
            if time.monotonic() > until:
                print(f"Java took more than {options.seconds} s and was stopped")
                break
            time.sleep(0.5)
    finally:
        for player in players:
            player.stop()
    lines = [line for player in players for line in player.results()]
    results = collections.Counter(line.split(" ", 1)[0] for line in lines)
    print(f"Java: {results['OK']} played, {results['ERROR']} failed, "
          f"{len(jobs) - results.total()} not played, of {len(jobs)}")  # fmt: skip
    causes = collections.Counter(
        re.split(r"\.jsonl: ", line, maxsplit=1)[-1].strip()[:150] for line in lines if line.startswith("ERROR ")
    )
    for cause, count in causes.most_common(8):
        print(f"  {count} times: {cause}")


def explain(folder, name, difference):
    """One difference in one line, with the question whose answer differs."""
    parts = re.match(r"(.*?)   ours (.*?)   java (.*)$", difference)
    if not parts:
        return difference[:300]
    where, ours, java = parts.groups()
    answers = [re.findall(r"name=(\w+),value=(-?\d+)", side) for side in (ours, java)]
    changed = next(((mine, theirs) for mine, theirs in zip(*answers) if mine != theirs), None)
    if not changed:
        return f"{where[:80]}\n      ours {ours[:300]}\n      java {java[:300]}"
    (variable, mine), (other, theirs) = changed
    text = (folder / f"{name}.lud").read_text()
    if variable != other:
        return f"{where[:60]}: we answered {variable}, but Java {other}"
    number = variable[1:]
    asked = re.search(rf'\(set Var "q{number}" (.*?)\) \(set Var "c{number}"', text) if number else None
    what = "answer" if variable.startswith("q") else "place after it"
    board = re.search(r"\((board|mancala).*", text).group().split("(piece")[0].strip()
    question = asked.group(1) if asked else variable
    return f"{where[:60]}: ours {mine}, Java {theirs} as the {what}\n      {question}\n      {board}"


def look_at_in_java(folder, seconds):
    """Lets Java list the flags and limits of every game."""
    env = {**os.environ, "NOBUILD": "1", "OUT": str(ORACLE)}
    with (folder / "java.log").open("w") as log:
        programs = [
            subprocess.Popen(
                ["tools/oracle/run.sh", "Features", str(folder), str(folder), str(part), str(PROGRAMS)],
                cwd=REPO, env=env, stdout=log, stderr=log,
            )
            for part in range(PROGRAMS)
        ]  # fmt: skip
        until = time.monotonic() + seconds
        for program in programs:
            try:
                program.wait(max(1, until - time.monotonic()))
            except subprocess.TimeoutExpired:
                program.kill()
                print(f"Java took more than {seconds} s and was stopped")
    rows = [row for part in sorted(folder.glob("features-*.tsv")) for row in part.open()]
    (folder / "features.tsv").write_text("".join(rows))
    refused = sum("\tFAIL\t" in row for row in rows)
    print(f"Java: {len(rows) - refused} games compiled, {refused} refused")


def compare_needs(folder):
    """Compares the flags and limits of every game. Returns whether they are the same."""
    report = subprocess.run([RUNNER, "check", "storage", folder], capture_output=True, text=True)
    print(report.stdout or report.stderr[-2000:])
    return report.returncode == 0


def kind_of(difference):
    """What a line of the report means."""
    if "it has no header" in difference:
        return "only we start" if "we start it" in difference else "nobody starts"
    if "Java stopped" in difference or "it is empty" in difference:
        return "stopped in Java"
    return "not supported" if "does not support" in difference else "differ"


def java_said(folder, title):
    """Why Java could not start a game, with the place in its source."""
    end = f"/{title}.jsonl: "
    for log in folder.glob("java-*.log"):
        cause = ""
        for line in log.open():
            if line.startswith("ERROR ") and end in line:
                return "Java stopped at " + (cause or line.split(end, 1)[1]).strip()[:300]
            if line.startswith(("OK ", "ERROR ")):
                cause = ""
            elif line.startswith("Caused by: "):
                cause = line[len("Caused by: ") :]
            elif line.startswith("\tat ") and cause and " at " not in cause:
                cause = f"{cause.strip()} at {line[4:]}"
    return "Java stopped"


def replay(folder):
    """What our engine says about every trace of a folder: pairs of a title and a problem."""
    report = RUNNER.resolve().parents[2] / "target/checks/traces.tsv"
    report.unlink(missing_ok=True)
    done = subprocess.run([RUNNER, "check", "traces", folder], capture_output=True, text=True)
    if report.exists():
        return [line.rstrip("\n").split("\t", 1) for line in report.open()], done.stdout
    # A crash that Rust cannot catch, such as endless recursion, ends the whole run.
    problems = []
    for trace in sorted(folder.glob("*.jsonl")):
        report.unlink(missing_ok=True)
        subprocess.run([RUNNER, "check", "traces", trace], capture_output=True)
        if not report.exists():
            problems.append((trace.stem, "we crashed"))
        problems += [(trace.stem, line.split("\t", 1)[1].strip()) for line in report.open()] if report.exists() else []
    return problems, ""


def compare(folder):
    """Replays every play with our engine and prints the differences. Returns whether there are none."""
    problems, summary = replay(folder)
    kinds = collections.defaultdict(list)
    for title, difference in problems:
        kinds[kind_of(difference)].append((title, difference))
    failures = kinds["differ"]
    for title, difference in failures[:SHOWN]:
        print(f"{title}: {explain(folder, title.rsplit(' ', 1)[0], difference)}")
    if len(failures) > SHOWN:
        print(f"and {len(failures) - SHOWN} more")
    for title, difference in kinds["only we start"][:SHOWN]:
        print(f"{title}: {java_said(folder, title)}, but we start it")
    reasons = collections.Counter(
        re.sub(r"^[^:]*:\d+:\d+: ", "", difference) for _, difference in kinds["not supported"]
    )
    for reason, count in reasons.most_common():
        print(f"{count} refused: {reason[:200]}")
    print(summary.strip().splitlines()[-1] if summary else "we crashed in some games")
    turns = sum(
        line.startswith('{"kind":"turn"') for trace in folder.glob("*.jsonl") for line in trace.open()
    )
    counts = ", ".join(f"{len(found)} {kind}" for kind, found in kinds.items() if kind != "differ")
    print(f"{len(failures)} differ{', ' if counts else ''}{counts}, in {turns} turns")
    return not failures


def main():
    parser = argparse.ArgumentParser(prog="random_games", description=__doc__.splitlines()[0])
    parser.add_argument("family")
    parser.add_argument("--style", default="plain", help="what the games have besides a board and pieces")
    parser.add_argument("--games", type=int, default=100)
    parser.add_argument("--plays", type=int, default=1, help="how often each game is played")
    parser.add_argument("--turns", type=int, default=200, help="the most turns of a play")
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--seconds", type=int, default=600, help="when to stop Java")
    parser.add_argument("--patience", type=int, default=60, help="how long Java may do nothing in one game")
    parser.add_argument("--needs", action="store_true", help="only compare the flags and limits of the games")
    options = parser.parse_args()
    family = importlib.import_module(options.family)
    if options.style not in family.STYLES:
        parser.error(f"the styles of {options.family} are {', '.join(family.STYLES)}")
    folder = REPO / "target/random" / f"{options.family}-{options.style}-{options.seed}"
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.iterdir():
        old.unlink()
    jobs = write_games(family, options, folder)
    if options.needs:
        look_at_in_java(folder, options.seconds)
        sys.exit(0 if compare_needs(folder) else 1)
    play_in_java(jobs, folder, options)
    sys.exit(0 if compare(folder) else 1)


if __name__ == "__main__":
    main()
