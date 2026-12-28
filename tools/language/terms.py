"""The words of rulebooks and what the language calls them, from terms.txt."""
import re

from model import HERE


def page(places):
    """The page about the words. `places` says which file each entry is in."""
    parts, names = [], sorted(places, key=len, reverse=True)
    for line in (HERE / "terms.txt").read_text().splitlines():
        if line.startswith("## "):
            parts.append(f"\n{line}\n")
        elif line and not line.startswith("#"):
            words, entries, *remark = [part.strip() for part in line.split(" | ")]
            found = "" if entries == "-" else ", ".join(f"{n} ({places[n]})" for n in split(entries, names))
            parts.append(f"- {words}: {'. '.join(part for part in (found, *remark) if part)}")
    return "\n".join(parts).strip()


def split(entries, names):
    """The names of entries in a text, some of which have spaces."""
    found = []
    while entries:
        name = next((n for n in names if entries == n or entries.startswith(n + " ")), None)
        if name is None:
            raise ValueError(f"terms.txt names no entry: {entries}")
        found.append(name)
        entries = entries[len(name) :].strip()
    return found


def places(pages):
    """Which file each entry is in, by its title and by each name of a title that has several."""
    found = {}
    for file, text in pages.items():
        for title in re.findall(r"^## (.+)$", text, re.M):
            found[title] = file
    return found
