#!/usr/bin/env python3
"""Writes THIRD-PARTY.md: every library and typeface in the website or the iPhone app.

Usage: tools/notices.py          write the file
       tools/notices.py --check  fail if the file is not up to date

It reads `cargo metadata` for the Rust libraries and `web/package-lock.json` for the npm
packages. The licence texts come from the downloaded packages, so both need to be there:
`cargo fetch` and `npm ci` in web/.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = ROOT / "THIRD-PARTY.md"

# The Rust adapter that each app ships, and the targets it is built for.
SHIPPED = {
    "ludii-wasm": ("website", ["wasm32-unknown-unknown"]),
    "ludii-swift": ("iPhone app", ["aarch64-apple-ios", "aarch64-apple-ios-sim"]),
}

# The typefaces that the iPhone app holds copies of, in ios/App/Fonts.
IN_THE_APP = {
    "@fontsource-variable/figtree",
    "@fontsource-variable/instrument-sans",
    "@fontsource/gloock",
}

# The files of the licences that are offered beside MIT.
OTHER_CHOICES = {"LICENSE-APACHE", "UNLICENSE", "COPYING"}

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this
software and associated documentation files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def metadata(target):
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
    return json.loads(subprocess.check_output(command, cwd=ROOT))


def linked(data, root):
    """The packages that end up in the build of `root`: no dev or build dependencies, and nothing
    behind a procedural macro, which only runs while building."""
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    start = next(id for id, package in packages.items() if package["name"] == root)
    found, waiting = set(), [start]
    while waiting:
        for dependency in nodes[waiting.pop()]["deps"]:
            id = dependency["pkg"]
            normal = any(kind["kind"] is None for kind in dependency["dep_kinds"])
            macro = any("proc-macro" in t["kind"] for t in packages[id]["targets"])
            if normal and not macro and id not in found:
                found.add(id)
                waiting.append(id)
    return [packages[id] for id in found if packages[id]["source"]]


def licence_texts(folder):
    """The licence files of a package. Where there is a choice, MIT is taken."""
    files = sorted(
        path for path in folder.iterdir()
        if path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING")) and path.is_file()
    )
    if not files:
        raise SystemExit(f"{folder}: no licence file")
    if any("MIT" in path.name.upper() for path in files):
        files = [path for path in files if path.name.upper() not in OTHER_CHOICES]
    return [path.read_text().strip() for path in files]


def rust_libraries():
    libraries = {}
    for root, (app, targets) in SHIPPED.items():
        for target in targets:
            for package in linked(metadata(target), root):
                key = (package["name"], package["version"])
                entry = libraries.setdefault(key, {
                    "name": package["name"],
                    "version": package["version"],
                    "licence": package["license"],
                    "in": set(),
                    "folder": Path(package["manifest_path"]).parent,
                })
                entry["in"].add(app)
    return [libraries[key] for key in sorted(libraries)]


def npm_libraries():
    lock = json.loads((ROOT / "web/package-lock.json").read_text())
    shipped = []
    for path, package in sorted(lock["packages"].items()):
        if not path or package.get("dev"):
            continue
        folder = ROOT / "web" / path
        if not folder.is_dir():
            raise SystemExit(f"{folder} is missing: run npm ci in web/")
        name = path.removeprefix("node_modules/")
        shipped.append({
            "name": name,
            "version": package["version"],
            "licence": package["license"],
            "in": {"website", "iPhone app"} if name in IN_THE_APP else {"website"},
            "folder": folder,
        })
    return shipped


def row(library):
    apps = " and ".join(sorted(library["in"], reverse=True))
    return f"| {library['name']} | {library['version']} | {library['licence']} | {apps} |"


def write():
    libraries = rust_libraries() + npm_libraries()
    # Packages with the very same text share one copy of it.
    texts = {}
    for library in libraries:
        for text in licence_texts(library["folder"]):
            texts.setdefault(text, []).append(f"{library['name']} {library['version']}")
    out = [
        "# Third-party software",
        "",
        "Written by `tools/notices.py`. Do not edit.",
        "",
        "The libraries and typefaces that are in the website or the iPhone app. Tools that only build or test",
        "are not listed. Where a library offers a choice of licences, MIT is taken. The games,",
        "pictures and their licence are described in NOTICE.md.",
        "",
        "| Library | Version | Licence | In |",
        "| --- | --- | --- | --- |",
        *map(row, libraries),
        "",
        "Both engines also hold the Rust standard library, MIT or Apache-2.0, by the Rust Project",
        "Contributors. The libraries inside it are listed in `share/doc/rust/COPYRIGHT-library.html`",
        "of the toolchain that `rust-toolchain.toml` names.",
        "",
        "## Rust standard library",
        "",
        "```text",
        "Copyright (c) The Rust Project Contributors",
        "",
        MIT,
        "```",
    ]
    for text, names in texts.items():
        out += ["", f"## {', '.join(names)}", "", "```text", text, "```"]
    return "\n".join(out) + "\n"


def main():
    text = write()
    if sys.argv[1:] == ["--check"]:
        if not FILE.exists() or FILE.read_text() != text:
            raise SystemExit("THIRD-PARTY.md is out of date: run tools/notices.py")
        print("THIRD-PARTY.md is up to date")
    elif not sys.argv[1:]:
        FILE.write_text(text)
    else:
        raise SystemExit(__doc__)


main()
