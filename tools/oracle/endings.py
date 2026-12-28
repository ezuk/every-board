"""Lists games whose recordings never show a winner or a natural end. Writes target/oracle/endings.tsv."""
import os
import pathlib
import re

REPO = pathlib.Path(__file__).resolve().parents[2]
LUDII = pathlib.Path(os.environ.get("LUDII", "/Users/ezuk/Documents/GitHub/Ludii"))
GAMES = LUDII / "Common/res/lud"
RECORDINGS = LUDII / "Player/res/random_trials"
SKIP = {"test", "wip", "wishlist", "WishlistDLP", "reconstruction"}


def ending(path):
    with open(path, "rb") as f:
        f.seek(0, 2)
        f.seek(max(0, f.tell() - 4000))
        tail = f.read().decode("utf-8", "ignore")
    winner = re.search(r"^winner=(-?\d+)", tail, re.M)
    kind = re.search(r"^endtype=(\w+)", tail, re.M)
    return int(winner[1]) if winner else 0, kind[1] if kind else "None"


names = sorted(str(p.relative_to(GAMES))[:-4] for p in GAMES.rglob("*.lud"))
names = [n for n in names if n.split("/")[0] not in SKIP]
rows, recorded = [], 0
for name in names:
    ends = [ending(p) for p in sorted((RECORDINGS / name).glob("RandomTrial_*.txt"))]
    if not ends:
        continue
    recorded += 1
    no_winner = all(w <= 0 for w, _ in ends)
    no_natural = all(k != "NaturalEnd" for _, k in ends)
    if no_winner or no_natural:
        rows.append((name, "winner" if no_winner else "-", "natural end" if no_natural else "-"))

out = REPO / "target/oracle/endings.tsv"
out.parent.mkdir(parents=True, exist_ok=True)
with open(out, "w", encoding="utf-8") as f:
    f.write("game\tmissing_winner\tmissing_natural_end\n")
    f.writelines("\t".join(r) + "\n" for r in rows)
graphics = sum("(graphics" in (GAMES / f"{n}.lud").read_text("utf-8", "ignore") for n in names)
print(f"{len(names)} games, {recorded} with recordings, {graphics} with graphics settings")
print(f"never a winner: {sum(r[1] != '-' for r in rows)}, never a natural end: {sum(r[2] != '-' for r in rows)}, either: {len(rows)}")
