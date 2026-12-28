#!/usr/bin/env python3
"""Leaves the fast cores of this Mac to its owner while the agents go on working.

Usage: tools/dev/light.py 16:00     until then: at most 2 heavy jobs, all on the efficiency cores
       tools/dev/light.py on        the same, until it is ended
       tools/dev/light.py off       ends it

heavy.sh reads the end time for itself. This program moves everything that the agents of this
session run to the efficiency cores, also what does not go through heavy.sh, and back at the end.
It also shuts down the iPhone simulators of this project whenever one starts: on the efficiency
cores the apps inside them take too long to start, and macOS shows a message for each.
Other sessions and projects are left alone.
"""

import datetime
import os
import pathlib
import plistlib
import re
import signal
import subprocess
import sys
import time

QUEUE = pathlib.Path(os.environ.get("TMPDIR", "/tmp")) / "ludii-heavy"
UNTIL = QUEUE / "light-until"
# How every command of a Claude session starts, whatever it runs.
SHELL = "/.claude/shell-snapshots/"
# What only commands of this project name.
PROJECT = ("/ludii-rust-wasm/", "tools/dev/heavy.sh")
# What the names of the iPhone simulators of this project start with.
SIMULATORS = ("review-iphone", "games-iphone", "ludii-test")


def processes():
    """The parent and command of every process."""
    lines = subprocess.run(["ps", "-Ao", "pid=,ppid=,command="], capture_output=True, text=True)
    rows = (line.split(None, 2) for line in lines.stdout.splitlines())
    return {int(row[0]): (int(row[1]), row[2]) for row in rows if len(row) == 3}


def session(known):
    """The Claude session that this program was started from, if there is one."""
    pid = os.getpid()
    while pid in known:
        parent, command = known[pid]
        if command.partition(" -")[0].endswith("claude"):
            return pid
        pid = parent
    return None


def simulator(command):
    """The identifier of a simulator of this project, if this is its first process."""
    device = re.match(r"launchd_sim (.*/CoreSimulator/Devices/([^/]+))/", command)
    try:
        about = plistlib.loads(pathlib.Path(device[1], "device.plist").read_bytes()) if device else {}
    except (OSError, plistlib.InvalidFileException):
        return None
    return device[2] if about.get("name", "").startswith(SIMULATORS) else None


def of_agents(known):
    """The processes that commands of agents started, without this one."""
    own = session(known)
    found = set()
    for pid, (parent, command) in known.items():
        ours = any(name in command for name in PROJECT)
        started = SHELL in command and (parent == own or ours)
        if started or parent == 1 and (ours or simulator(command)):
            found.add(pid)
    while True:
        more = {pid for pid, (parent, _) in known.items() if parent in found} - found
        if not more:
            break
        found |= more
    mine = os.getpid()
    while mine in known:
        found.discard(mine)
        mine = known[mine][0]
    return found


def move(pid, flag):
    subprocess.run(["taskpolicy", flag, "-p", str(pid)], capture_output=True)


def shut_down_simulators(known):
    for _, command in known.values():
        if device := simulator(command):
            subprocess.Popen(["xcrun", "simctl", "shutdown", device], stderr=subprocess.DEVNULL)
            print("shut down the simulator", device, flush=True)


def ends():
    try:
        return float(UNTIL.read_text())
    except (OSError, ValueError):
        return 0.0


def main(when):
    if when == "off":
        UNTIL.unlink(missing_ok=True)
        return
    until = datetime.datetime.now()
    if when == "on":
        until += datetime.timedelta(days=365)
    else:
        hour, minute = map(int, when.split(":"))
        until = until.replace(hour=hour, minute=minute, second=0, microsecond=0)
    QUEUE.mkdir(parents=True, exist_ok=True)
    UNTIL.write_text(f"{until.timestamp():.0f}\n")
    # Being stopped also ends it properly.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit())
    moved = set()
    try:
        while time.time() < ends():
            known = processes()
            shut_down_simulators(known)
            now = of_agents(known)
            for pid in now - moved:
                move(pid, "-b")
            moved = now
            time.sleep(3)
    finally:
        UNTIL.unlink(missing_ok=True)
        for pid in of_agents(processes()):
            move(pid, "-B")
    print("full speed again")


main(*sys.argv[1:])
