"""Marks each language rule as used by default, used only through options or rulesets, or unused.

Reads language.tsv, games.tsv and options.tsv in target/oracle. Writes language-scope.tsv.
"""
import collections
import pathlib

OUT = pathlib.Path(__file__).resolve().parents[2] / "target" / "oracle"


def rows(name):
    return [line.rstrip("\n").split("\t") for line in open(OUT / name, encoding="utf-8")]


default = {c for r in rows("games.tsv") for c in r[7].split(",")}
options = rows("options.tsv")
by_option = collections.defaultdict(set)
for game, _, result, used in options:
    if result == "OK":
        for rule in set(used.split(",")) - default:
            by_option[rule].add(game)

counts = collections.Counter()
with open(OUT / "language-scope.tsv", "w", encoding="utf-8") as f:
    f.write("rule\tkind\tscope\tgames_needing_it_through_options\n")
    for name, kind, _ in rows("language.tsv"):
        scope = "default" if name in default else "option" if name in by_option else "unused"
        counts[kind, scope] += 1
        f.write(f"{name}\t{kind}\t{scope}\t{', '.join(sorted(by_option.get(name, [])))}\n")

print(f"{len(options)} option choices and rulesets:", dict(collections.Counter(r[2] for r in options)))
print("language:", {" ".join(k): v for k, v in sorted(counts.items())})
print("needed only through options:", ", ".join(sorted(r.split(".")[-1] for r in by_option)) or "none")
