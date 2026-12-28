#!/usr/bin/env python3
"""Copies the finished games and their definitions, unchanged, from the Java checkout into games/.

Usage: tools/pack.py [ludii-checkout]
       tools/pack.py --check       compares games/ with its list of digests

games/manifest.tsv lists every file: path, SHA-256, bytes. Its first line names the upstream commit.
"""
import hashlib
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PACK = ROOT / "games"
MANIFEST = PACK / "manifest.tsv"
COMMIT = "8ba67089"
UNFINISHED = {"test", "wip", "wishlist", "WishlistDLP", "reconstruction"}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files():
    return sorted(p for kind in ("lud", "def") for p in (PACK / kind).rglob("*") if p.is_file())


def rows():
    return [f"{p.relative_to(PACK).as_posix()}\t{digest(p)}\t{p.stat().st_size}" for p in files()]


def copy(checkout):
    head = subprocess.run(["git", "-C", checkout, "rev-parse", "HEAD"], capture_output=True, text=True, check=True)
    commit = head.stdout.strip()
    if not commit.startswith(COMMIT):
        sys.exit(f"{checkout} is at {commit}, not {COMMIT}")
    source = checkout / "Common" / "res"
    for kind, suffix in (("lud", ".lud"), ("def", ".def")):
        shutil.rmtree(PACK / kind, ignore_errors=True)
        for path in sorted((source / kind).rglob("*" + suffix)):
            relative = path.relative_to(source)
            if kind == "lud" and relative.parts[1] in UNFINISHED:
                continue
            target = PACK / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
    lines = rows()
    MANIFEST.write_text(f"# Ludeme/Ludii {commit} Common/res\n" + "\n".join(lines) + "\n")
    print(f"{sum(line.startswith('lud/') for line in lines)} games, {sum(line.startswith('def/') for line in lines)} definitions")


def check():
    listed = MANIFEST.read_text().splitlines()[1:]
    found = rows()
    for line in sorted(set(listed) ^ set(found)):
        print("differs:", line)
    if listed != found:
        sys.exit(1)
    print(f"{len(found)} files match")


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        check()
    else:
        copy(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "/Users/ezuk/Documents/GitHub/Ludii"))
