#!/usr/bin/env python3
"""Lists every file of a built website or app with where it comes from, and fails on a file that
has no known source.

Usage: tools/audit.py <web/dist or App.app>...
"""

import re
import sys
from pathlib import Path

# Each kind of file, as a pattern of its path, and where it comes from. The first match counts.
WEBSITE = [
    (r"index\.html", "web/index.html, with the security policy of web/vite.config.ts"),
    (r"sw\.js", "web/src/sw.js, with the list of files"),
    (r"icon\.svg|app\.webmanifest", "web/public"),
    (r"third-party\.txt", "THIRD-PARTY.md"),
    (r"assets/ludii_bg-[\w-]+\.wasm", "the Rust engine (crates, THIRD-PARTY.md)"),
    (r"assets/[\w-]+\.(js|css)", "web/src, Preact and the bindings of wasm-bindgen"),
    (r"data-\w+/(pack|library)\.json", "games/ by ludii pack (Ludii, CC BY-NC-ND 4.0)"),
    (r"data-\w+/pictures/[\w.-]+\.json", "boards drawn from games/ by ludii pack"),
]
# The file of an app that is named after it.
EXECUTABLE = "the executable: ios/App, ios/LudiiEngine and the Rust engine"
APP = [
    (r"[^/]+\.debug\.dylib|__preview\.dylib", "the same, as Xcode splits it in a debug build"),
    (r"Info\.plist", "ios/Info.plist and the project"),
    (r"PkgInfo|_CodeSignature/.*|embedded\.mobileprovision", "Xcode, while signing"),
    (r"PrivacyInfo\.xcprivacy", "ios/App/PrivacyInfo.xcprivacy"),
    (r"Assets\.car|AppIcon[\w@~.]*\.png", "ios/App/Assets.xcassets"),
    (r"third-party\.txt", "THIRD-PARTY.md"),
    (r"pack\.json", "games/ by ludii pack (Ludii, CC BY-NC-ND 4.0)"),
    (r"pictures/[\w.-]+\.json", "boards drawn from games/ by ludii pack"),
]


def source(folder, name):
    """Where a file of a build comes from, or None."""
    if folder.suffix == ".app" and name == folder.stem:
        return EXECUTABLE
    rules = APP if folder.suffix == ".app" else WEBSITE
    return next((source for pattern, source in rules if re.fullmatch(pattern, name)), None)


def main():
    if not sys.argv[1:]:
        raise SystemExit(__doc__)
    unknown = 0
    for folder in map(Path, sys.argv[1:]):
        if not folder.is_dir():
            raise SystemExit(f"{folder} is not a folder")
        counts = {}
        files = sorted(path for path in folder.rglob("*") if path.is_file())
        for name in (path.relative_to(folder).as_posix() for path in files):
            found = source(folder, name)
            if found is None:
                unknown += 1
                print(f"UNKNOWN  {folder.name}/{name}")
            elif "/pictures/" in f"/{name}":
                counts[found] = counts.get(found, 0) + 1
            else:
                print(f"{folder.name}/{name}: {found}")
        for found, count in counts.items():
            print(f"{folder.name}: {count} pictures: {found}")
    if unknown:
        raise SystemExit(f"{unknown} files have no known source")


main()
