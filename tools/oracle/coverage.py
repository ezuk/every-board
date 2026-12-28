"""Orders rules by how many games they unlock. Reads target/oracle/games.tsv from survey.sh."""
import collections
import pathlib

OUT = pathlib.Path(__file__).resolve().parents[2] / "target" / "oracle"
CORE = ["Tic-Tac-Toe", "Hex", "English Draughts", "Chess", "Oware", "Backgammon"]

rows = [line.rstrip("\n").split("\t") for line in open(OUT / "games.tsv", encoding="utf-8")]
games = {r[0]: {c for c in r[7].split(",") if not c.startswith("metadata")} for r in rows if r[1] == "OK"}
have, order = set(), []


def finish(name):
    new = sorted(games[name] - have)
    have.update(new)
    done = sum(1 for rules in games.values() if rules <= have)
    order.append((len(have), done, name, ",".join(new)))


for short in CORE:
    finish(next(g for g in games if g.split("/")[-1] == short))
while True:
    left = {g: rules - have for g, rules in games.items() if not rules <= have}
    if not left:
        break
    weight = collections.Counter(rule for rules in left.values() for rule in rules)
    finish(min(left, key=lambda g: (sum(1 / weight[rule] for rule in left[g]), g)))

with open(OUT / "rule-order.tsv", "w", encoding="utf-8") as f:
    f.write("rules_built\tgames_covered\tnext_game\tnew_rules\n")
    f.writelines("\t".join(map(str, row)) + "\n" for row in order)
for share in (0.10, 0.25, 0.50, 0.75, 0.90, 0.95, 1.0):
    rules = next(n for n, done, _, _ in order if done >= share * len(games))
    print(f"{share:4.0%} of {len(games)} games at {rules} rules")
