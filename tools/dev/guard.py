#!/usr/bin/env python3
"""Ends programs of this project that take too much memory, before the Mac runs out of it.

Usage: tools/dev/guard.py [gigabytes]

Looks twice a second at every program that was built in this repository or in a scratch folder.
One with more than the given gigabytes (8 if left out) is ended. When the Mac is critically short of
memory, the largest one above 2 GB goes. Runs until it is stopped, and does nothing if another
guard is running.
"""

import ctypes
import fcntl
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

GB = 1 << 30
REPO = Path(__file__).resolve().parents[2]
HOMES = (
    str(REPO).split("/.claude/worktrees/")[0] + "/",
    f"/private/tmp/claude-{os.getuid()}/",
)
CRITICAL = 4
libproc = ctypes.CDLL("/usr/lib/libproc.dylib")


class Usage(ctypes.Structure):
    """`rusage_info_v0` of macOS."""

    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [
        (name, ctypes.c_uint64)
        for name in "user system idle_wakeups wakeups pageins wired resident footprint start exit".split()
    ]


def programs():
    """The number, path and memory of every program of this project."""
    pids = (ctypes.c_int * 8192)()
    count = libproc.proc_listallpids(pids, ctypes.sizeof(pids))
    path = ctypes.create_string_buffer(4096)
    usage = Usage()
    for pid in pids[:count]:
        if libproc.proc_pidpath(pid, path, len(path)) <= 0:
            continue
        name = os.fsdecode(path.value)
        if (
            name.startswith(HOMES)
            and libproc.proc_pid_rusage(pid, 0, ctypes.byref(usage)) == 0
        ):
            yield usage.footprint, pid, name


def is_critical():
    """Whether macOS says that memory is critically short."""
    level = subprocess.run(
        ["/usr/sbin/sysctl", "-n", "kern.memorystatus_vm_pressure_level"],
        capture_output=True,
        text=True,
    )
    return level.stdout.strip() == str(CRITICAL)


def main():
    most = float(sys.argv[1]) if len(sys.argv) > 1 else 8.0
    lock = open(Path(tempfile.gettempdir()) / "ludii-guard", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit("Another guard is running.")
    print(f"Watching {', '.join(HOMES)}: at most {most:g} GB each.", flush=True)
    looks = 0
    while True:
        found = sorted(programs(), reverse=True)
        end = [each for each in found if each[0] > most * GB]
        if (
            not end
            and looks % 4 == 0
            and found
            and found[0][0] > 2 * GB
            and is_critical()
        ):
            end = found[:1]
        for memory, pid, name in end:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                continue
            now = time.strftime("%d %B %H:%M:%S")
            print(f"{now}: ended {name} ({pid}) at {memory / GB:.1f} GB", flush=True)
        looks += 1
        time.sleep(0.5)


if __name__ == "__main__":
    main()
