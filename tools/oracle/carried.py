#!/usr/bin/env python3
"""Finds rules that are written in a game but that no compared play ever carries out.

Java plays records that `ludii check traces` compares again: those of every game, and of every option and ruleset
that names a part of the language which no game names without it. It also replays every recording. It notes which
parts looked at a position (Carried.java). A part that never did has not been compared with Java, although games
name it. fixtures/not-carried-out.tsv lists those parts, with the reason of each.

A run that was stopped goes on where it was. Delete target/oracle/carried to start again.

Usage: python3 tools/oracle/carried.py          compares the list with what Java carries out
       python3 tools/oracle/carried.py accept   writes the list; a new part gets no reason
       python3 tools/oracle/carried.py list     only compares with what an earlier run found
Needs what tools/oracle/survey.sh writes with all and with options. JOBS is how many Java programs run at once (2).
"""

import collections
import json
import os
import subprocess
import sys
import time

from traces import LUDII, ORACLE, PROGRAMS, REPO, job, plays, settings

LIST = REPO / "fixtures/not-carried-out.tsv"
HEAD = (
    "# Parts of the language that games name but no compared play carries out. Written by: tools/oracle/carried.py\n"
    "# part, games that name it, reason\n"
)
WORK = ORACLE / "carried"


def kept_jobs():
    """Jobs for the records in fixtures/traces that Java played for this project."""
    for record in sorted((REPO / "fixtures/traces").rglob("*.jsonl")):
        with record.open() as lines:
            header = json.loads(lines.readline())
        if "seed" in header:
            folder = LUDII / "Common/res/lud" if "/" in header["game"] else REPO / "fixtures/games"
            wanted = [header[key] for key in ("game", "choice", "seed", "cap", "policy")]
            yield "\t".join(map(str, ["play", folder, *wanted, "-"]))


def choices():
    """The options and rulesets that name a part which no game names without them."""
    games = [line.split("\t") for line in (ORACLE / "games.tsv").read_text().splitlines()]
    usual = {part for game in games for part in game[7].split(",")}
    options = [line.split("\t") for line in (ORACLE / "options.tsv").read_text().splitlines()]
    return {(game, choice) for game, choice, _, parts in options if set(parts.split(",")) - {""} - usual}


def results():
    """What Java has written, whole lines only: the game, the choice, how it went, and the parts."""
    for part in sorted(WORK.glob("part-*.tsv")):
        for line in part.read_text().splitlines(keepends=True):
            if line.endswith("\n"):
                yield line.rstrip("\n").split("\t")


def run_java():
    """Plays what is missing in several programs at once."""
    WORK.mkdir(parents=True, exist_ok=True)
    listed = WORK / "jobs.tsv"
    extra, done = choices(), {(game, choice) for game, choice, *_ in results()}
    wanted = [play for play in plays(settings(["list", str(WORK)])) if play[1] == "default" or play[:2] in extra]
    jobs = [job(play, WORK)[0] for play in wanted if play[:2] not in done]
    listed.write_text("".join(f"{line}\n" for line in [*jobs, *kept_jobs()]))
    agent = f"-javaagent:{ORACLE}/recorder.jar={ORACLE}/ludii-ref.jar"
    recordings = str(LUDII / "Player/res/random_trials")
    programs = []
    for part in range(PROGRAMS):
        out = WORK / f"part-{int(time.time())}-{part}.tsv"
        shared = [str(listed), str(part), str(PROGRAMS), recordings, str(out)]
        command = ["tools/oracle/run.sh", agent, "-Dcap=60000", "Carried", *shared]
        env = {**os.environ, "NOBUILD": "1", "OUT": str(ORACLE)}
        with out.with_suffix(".log").open("w") as log:
            programs.append(subprocess.Popen(command, cwd=REPO, env=env, stdout=log, stderr=log))
    if any([program.wait() for program in programs]):
        sys.exit(f"Java stopped with an error, see {WORK}")


def found():
    """The parts that are never carried out, with the number of games that name them."""
    named, carried_out, played = collections.defaultdict(set), set(), 0
    for game, choice, result, ran, unused in results():
        played += 1
        if set(result.split()) != {"OK"}:
            print(f"{game} [{choice}]: {result}")
        carried_out.update(filter(None, ran.split(",")))
        if "/" in game:
            for name in filter(None, (ran + "," + unused).split(",")):
                named[name].add(game)
    never = {name: len(games) for name, games in sorted(named.items()) if name not in carried_out}
    print(f"{played} plays, {len(named)} parts in games, {len(never)} of them never carried out")
    return never


def reasons():
    """The reasons in the list, by part."""
    if not LIST.exists():
        return {}
    rows = [line.split("\t") for line in LIST.read_text().splitlines() if not line.startswith("#")]
    return {part: reason for part, _, reason in rows}


def main(what):
    if what != "list":
        run_java()
    known, now = reasons(), found()
    if what == "accept":
        lines = [f"{part}\t{games}\t{known.get(part, '')}\n" for part, games in now.items()]
        LIST.write_text(HEAD + "".join(lines))
        return 0
    new, gone = sorted(now.keys() - known.keys()), sorted(known.keys() - now.keys())
    for part in new:
        print(f"never carried out and not in the list: {part}")
    for part in gone:
        print(f"in the list, but carried out now: {part}")
    for part in filter(lambda part: not known[part], known):
        print(f"without a reason: {part}")
    return 1 if new or gone or not all(known.values()) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "check"))
