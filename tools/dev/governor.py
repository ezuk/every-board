#!/usr/bin/env python3
"""Shares the Mac between this project's own Java programs, which agents start outside the queue.

At most SLOTS of them work at a time. Those that have worked least go first, so that short ones finish
soon and long ones share what is left, a minute of work at a time. The others are paused. Programs that
have used little time yet are never paused. Everything goes on when this script ends.
Usage: tools/dev/governor.py [hours]
"""

import os
import re
import signal
import subprocess
import sys
import time

SLOTS = int(os.environ.get("SLOTS", "3"))
SHORT = 20  # Seconds of work that never have to wait.
TURN = 60  # Seconds of work before another program may go first.
OURS = re.compile(r"/bin/java .*(claude-501/s/726416640612/scratchpad|ludii-rust-wasm)")


def seconds(clock):
    """Reads ps times such as 1-02:03:04 or 02:03.45."""
    days, _, rest = clock.rpartition("-")
    total = 0.0
    for part in rest.split(":"):
        total = total * 60 + float(part)
    return total + int(days or 0) * 86400


def ours():
    """This project's Java programs as (pid, work, paused), in the order in which they may work."""
    listing = subprocess.run(
        ["ps", "-Aww", "-o", "pid=,uid=,etime=,time=,stat=,command="], capture_output=True, text=True
    ).stdout
    found = []
    for line in listing.splitlines():
        pid, uid, age, work, stat, command = line.split(None, 5)
        if int(uid) == os.getuid() and OURS.search(command) and "shell-snapshots" not in command:
            found.append((seconds(work) // TURN, -seconds(age), int(pid), seconds(work), stat.startswith("T")))
    return [program[2:] for program in sorted(found)]


def send(pid, what):
    try:
        os.kill(pid, what)
    except ProcessLookupError:
        pass


def wake_all(*_):
    for pid, _, paused in ours():
        if paused:
            send(pid, signal.SIGCONT)
    sys.exit(0)


def main():
    signal.signal(signal.SIGTERM, wake_all)
    signal.signal(signal.SIGINT, wake_all)
    end = time.time() + float(sys.argv[1] if len(sys.argv) > 1 else 12) * 3600
    try:
        while time.time() < end:
            running = 0
            for pid, work, paused in ours():
                may_run = work < SHORT or running < SLOTS
                running += work >= SHORT and may_run
                if may_run and paused:
                    send(pid, signal.SIGCONT)
                elif not may_run and not paused:
                    send(pid, signal.SIGSTOP)
            time.sleep(3)
    finally:
        wake_all()


main()
