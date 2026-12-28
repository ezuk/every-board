#!/usr/bin/env python3
"""Plays games at random in live Java, for our engine to follow move by move.

  list FOLDER   prints jobs for Traces that write a record of every game and every choice in it to a folder.
                Records that are complete already are left out, so that a stopped run can go on.
                  tools/oracle/traces.py list FOLDER > jobs.tsv
                  tools/oracle/run.sh Traces batch jobs.tsv <part> <parts>
                  ludii check traces FOLDER
  check         plays, compares and deletes a batch of records at a time, so that many long plays need little
                room. Adds a line for each play to target/checks/plays.tsv and leaves out those that agreed before.
                Records that differ stay in target/plays/differ.
                  tools/oracle/traces.py check --seeds 1-20 --game-turns 300

Games that Java plays slowly come last, as far as the survey (games.tsv) has timed them.
Needs the reference (tools/oracle/survey.sh build), and check also a built ludii (cargo build --release).
"""

import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import time

REPO = pathlib.Path(__file__).resolve().parents[2]
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
ORACLE = pathlib.Path(os.environ.get("ORACLE", REPO / "target/oracle"))
RUNNER = pathlib.Path(os.environ.get("RUNNER", REPO / "target/release/ludii"))
# Java plays this many games at once.
PROGRAMS = int(os.environ.get("JOBS", "2"))
RESULTS = REPO / "target/checks/plays.tsv"
WORK = REPO / "target/plays"
HEAD = "# game, choice, seed, most turns, turns compared, how the play stopped, result, engine\n"


def seeds(text):
    """The numbers that a text such as 1, 4-6 or 1,4-6 names."""
    numbers = []
    for part in text.split(","):
        first, _, last = part.partition("-")
        numbers.extend(range(int(first), int(last or first) + 1))
    return numbers


def settings(words=None):
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, fromfile_prefix_chars="@"
    )
    parser.add_argument("what", choices=["list", "check"])
    parser.add_argument("folder", nargs="?", type=pathlib.Path, help="where list puts the records")
    parser.add_argument("--seeds", type=seeds, default=[1], help="one play for each, such as 1-20 (1)")
    parser.add_argument("--game-turns", type=int, default=60, help="the most turns of a play (60)")
    parser.add_argument("--choice-turns", type=int, help="the same with an option or ruleset (list: 15, check: 0)")
    parser.add_argument(
        "--only", nargs="+", default=[], metavar="TEXT", help="parts of names; @FILE has one on each line"
    )
    parser.add_argument("--batch", type=int, default=60, help="how many plays check keeps at once (60)")
    parser.add_argument("--seconds", type=int, default=600, help="how long check waits for one play (600)")
    chosen = parser.parse_args(words)
    if (chosen.what == "list") != bool(chosen.folder):
        parser.error("list needs a folder, and check none")
    if chosen.choice_turns is None:
        chosen.choice_turns = 15 if chosen.what == "list" else 0
    return chosen


def replay_times():
    """How many milliseconds Java took to replay a recording of each game."""
    times = {}
    survey = ORACLE / "games.tsv"
    if survey.exists():
        for line in survey.read_text().splitlines():
            fields = line.split("\t")
            result, _, time_taken = fields[6].partition(":") if len(fields) > 6 else ("", "", "")
            times[fields[0]] = int(time_taken) if result == "OK" and time_taken.isdigit() else sys.maxsize
    return times


def plays(chosen):
    """Every wanted play as (game, choice, seed, most turns, file name): all games with the first seed, then
    their choices, then the same with the next seed. Slow games come last."""
    times = replay_times()
    games, choices = [], []
    number = 0
    for line in (REPO / "fixtures/inventory.tsv").read_text().splitlines():
        if line.startswith("#"):
            continue
        game, kind, label, *remark = line.split("\t")
        number = 0 if kind == "game" else number + 1
        if chosen.only and not any(text in game for text in chosen.only):
            continue
        if kind == "game":
            games.append((game, "default", chosen.game_turns, number))
        elif not any(remark) and chosen.choice_turns > 0:
            choices.append((game, f"{kind} {label}", chosen.choice_turns, number))
    for some in games, choices:
        some.sort(key=lambda play: times.get(play[0], 0))
    for seed in chosen.seeds:
        for game, choice, turns, number in games + choices:
            yield game, choice, seed, turns, f"{number}.jsonl" if seed == 1 else f"{number}-{seed}.jsonl"


def job(play, folder):
    """The line that asks Traces for a play, and the record it writes."""
    game, choice, seed, turns, name = play
    out = folder / game / name
    return f"play\t{LUDII / 'Common/res/lud'}\t{game}\t{choice}\t{seed}\t{turns}\trandom\t{out}", out


def complete(path, choice, turns, seed):
    """Whether a record was asked for in the same way and its last line is the whole end of the game."""
    if not path.exists():
        return False
    with path.open("rb") as file:
        try:
            header = json.loads(file.readline())
        except ValueError:
            return False
        if [header.get(key) for key in ("choice", "cap", "seed")] != [choice, turns, seed]:
            return False
        file.seek(0, os.SEEK_END)
        size = file.tell()
        # A line holds at most one position, so its start is near the end of the file.
        file.seek(max(0, size - (1 << 24)))
        text = file.read()
    # A run that is stopped while writing leaves a line without its newline
    return text.endswith(b"\n") and text.splitlines()[-1].startswith(b'{"kind":"end"')


def list_jobs(chosen):
    for play in plays(chosen):
        line, out = job(play, chosen.folder)
        if not complete(out, play[1], play[3], play[2]):
            print(line)


class Player:
    """A Java program that plays some of the games one after the other."""

    def __init__(self, folder, part, jobs, seconds):
        self.folder, self.part, self.jobs, self.seconds = folder, part, jobs, seconds
        self.log = folder / f"java-{part}.log"
        self._start()

    def _start(self):
        listed = self.folder / f"jobs-{self.part}.tsv"
        listed.write_text("".join(line + "\n" for line, _ in self.jobs))
        env = {**os.environ, "NOBUILD": "1", "OUT": str(ORACLE), "LUDII": str(LUDII)}
        command = [REPO / "tools/oracle/run.sh", "Traces", "batch", listed, "0", "1"]
        with self.log.open("w") as log:
            self.program = subprocess.Popen(command, env=env, stdout=log, stderr=subprocess.STDOUT)
        self.finished, self.since = 0, time.monotonic()

    def is_done(self):
        """Whether all games are played. A play that takes too long is cut off, and Java goes on with the next."""
        if self.program.poll() is not None:
            return True
        finished = sum(line.startswith(("OK ", "ERROR ")) for line in self.log.open(errors="ignore"))
        if finished != self.finished:
            self.finished, self.since = finished, time.monotonic()
        elif finished < len(self.jobs) and time.monotonic() - self.since > self.seconds:
            self.stop()
            cut_off(self.jobs[finished][1])
            self.jobs = self.jobs[finished + 1 :]
            if not self.jobs:
                return True
            self._start()
        return False

    def stop(self):
        self.program.kill()
        self.program.wait()


def cut_off(record):
    """Ends a record after its last whole line with a note that Java took too long."""
    text = record.read_bytes() if record.exists() else b""
    record.parent.mkdir(parents=True, exist_ok=True)
    record.write_bytes(text[: text.rfind(b"\n") + 1] + b'{"kind":"error","error":"timeout"}\n')


def play_in_java(jobs, folder, seconds):
    parts = [jobs[part::PROGRAMS] for part in range(PROGRAMS)]
    players = [Player(folder, part, jobs, seconds) for part, jobs in enumerate(parts) if jobs]
    try:
        while not all([player.is_done() for player in players]):
            time.sleep(0.2)
    finally:
        for player in players:
            player.stop()


def follow(records, results):
    """What our engine says about the records in a folder, or about one record: a line for each."""
    results.unlink(missing_ok=True)
    subprocess.run([RUNNER, "check", "traces", records, results], capture_output=True)
    if not results.exists():
        return None
    return [line for line in results.read_text().splitlines() if not line.startswith("#")]


def compare(batch, folder, engine):
    """Follows the records of a batch with our engine and adds a line for each play to the results."""
    lines = follow(folder, folder / "results.tsv")
    if lines is None:
        # A crash that Rust cannot catch, such as endless recursion, ends the whole run.
        lines = []
        for play in batch:
            crashed = ["\t".join(map(str, [*play[:4], 0, "-", "our engine crashed"]))]
            lines += follow(folder / play[0] / play[4], folder / "results.tsv") or crashed
    if len(lines) != len(batch):
        sys.exit(f"There are results for {len(lines)} of {len(batch)} plays. See {folder}")
    with RESULTS.open("a") as file:
        file.writelines(f"{line}\t{engine}\n" for line in lines)
    return lines


def keep(lines, batch, folder):
    """Moves the records that differ to a folder of their own, and returns how many there are."""
    differ = {tuple(fields[:3]) for fields in (line.split("\t") for line in lines) if fields[6] != "agrees"}
    for game, choice, seed, _, name in batch:
        if (game, choice, str(seed)) in differ:
            kept = WORK / "differ" / game / name
            kept.parent.mkdir(parents=True, exist_ok=True)
            shutil.move(folder / game / name, kept)
    return len(differ)


def known():
    """The plays that agreed: game, choice, seed and most turns. The others are forgotten, to be played again."""
    RESULTS.parent.mkdir(parents=True, exist_ok=True)
    lines = RESULTS.read_text().splitlines() if RESULTS.exists() else []
    agreed = [line for line in lines if line.split("\t")[6:7] == ["agrees"]]
    RESULTS.write_text(HEAD + "".join(f"{line}\n" for line in agreed))
    return {tuple(line.split("\t")[:4]) for line in agreed}


def check(chosen):
    done, wanted = known(), list(plays(chosen))
    left = [play for play in wanted if tuple(map(str, play[:4])) not in done]
    engine = subprocess.run(
        ["git", "rev-parse", "--short", "HEAD"], cwd=REPO, capture_output=True, text=True, check=True
    ).stdout.strip()
    folder, wrong, start, bytes_written = WORK / "batch", 0, time.monotonic(), 0
    for at in range(0, len(left), chosen.batch):
        batch = left[at : at + chosen.batch]
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        play_in_java([job(play, folder) for play in batch], folder, chosen.seconds)
        bytes_written += sum(record.stat().st_size for record in folder.rglob("*.jsonl"))
        wrong += keep(compare(batch, folder, engine), batch, folder)
        print(
            f"{at + len(batch)} of {len(left)} plays, {wrong} differ, "
            f"{time.monotonic() - start:.0f} s, {bytes_written / 1e6:.0f} MB written so far",
            flush=True,
        )
    shutil.rmtree(folder, ignore_errors=True)
    print(f"{len(wanted)} plays, {len(left)} of them new, {wrong} differ")
    return wrong == 0


if __name__ == "__main__":
    chosen = settings()
    if chosen.what == "list":
        list_jobs(chosen)
    elif not check(chosen):
        sys.exit(1)
