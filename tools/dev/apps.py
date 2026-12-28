#!/usr/bin/env python3
"""Compares what the website and the iPhone app have painted with each other, and puts both on sheets
to look at: the website on the left and the iPhone on the right.

Usage: tools/dev/apps.py <folder for the sheets> [<painted> <website> <iphone>]
Without folders it takes the sample as the tests leave it in target/apps: run the painting test in
web and "tools/ios.sh test" first (docs/TESTING.md, the painting test). Fails if the images differ.
Letters differ from font to font: each app compares those with what the engine means.
"""

import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
APPS = ROOT / "target/apps"
RUNNER = os.environ.get("RUNNER", ROOT / "target/release/ludii")
FONT = "/System/Library/Fonts/Helvetica.ttc"
# How many pairs are on a sheet, and how many next to each other.
MOST, ACROSS = 12, 4


def main():
    if len(sys.argv) not in (2, 5):
        sys.exit(__doc__)
    sheets = pathlib.Path(sys.argv[1]).resolve()
    given = [pathlib.Path(folder) for folder in sys.argv[2:]]
    paint, website, iphone = given or [APPS / name for name in ("paint", "painted-webkit", "paint-ios")]
    index = json.loads((paint / "index.json").read_text())
    cases = index["cases"]
    # The images of the website take the place of the engine's.
    pair = sheets / "pair"
    shutil.rmtree(pair, ignore_errors=True)
    for part in ("website", "iphone"):
        (pair / part).mkdir(parents=True)
    # A text without a colour is not looked at.
    for writing in (writing for case in cases for writing in case["writings"]):
        writing["ink"] = None
    (pair / "website/index.json").write_text(json.dumps(index))
    for case in cases:
        name = f"{case['file']}.png"
        shutil.copy(website / name, pair / "website")
        shutil.copy(iphone / name, pair / "iphone")
    passed = subprocess.run([RUNNER, "paint", "check", pair / "website", pair / "iphone"]).returncode == 0
    for start in range(0, len(cases), MOST):
        shown = []
        for case in cases[start : start + MOST]:
            name = f"{case['file']}.png"
            shown += ["-label", case["name"].rsplit("/", 1)[-1], pair / "website" / name]
            shown += ["-label", "iPhone", pair / "iphone" / name]
        sheet = sheets / f"apps-{start // MOST:02}.png"
        size = ["-tile", f"{2 * ACROSS}x", "-geometry", "300x340>+4+4", "-background", "white"]
        subprocess.run(["magick", "montage", "-font", FONT, *shown, *size, sheet], check=True)
        print(sheet)
    sys.exit(not passed)


main()
