# The Ludii language for authors

For language models and people who write games as `.lud` files.

- `GUIDE.md`: start here to write a game. From a rulebook to a correct file, step by step, with `guide/` for writing, translating and the limits.
- `recipes/`: small complete games for the patterns of rulebooks. `pitfalls/`: texts that are accepted and play wrongly, beside the right ones. `examples/` has the game of `guide/example.md`. Each file has scenarios beside it that prove what it says, and `INDEX.md` lists them.
- `llms.txt`: the same list for models that read this on a website.
- `reference/INDEX.md`: start here to look something up. What exists, which file it is in, and which files to load for which question.
- `GRAMMAR.md`: how a file is written, how arguments, definitions, options and rulesets work, and what the messages of the engine mean.
- `reference/*.md`: every rule, ready-made definition, fixed word and picture name, by topic.
- `find.mjs`: prints the entries of names. `node find.mjs "is Line" sow HopCapture`, `node find.mjs --about "pie rule"` for the words of a rulebook, or `node find.mjs option` for a part of the grammar. It needs Node, the folder `reference` and `GRAMMAR.md`, nothing else. `find.test.mjs` tests it.

The folder works anywhere: copy it as a whole.

## How it is made

`python3 tools/language/build.py` writes `reference/` and `--check` compares it. Do not change the files there by hand. The parts:

- `tools/language/java-comments.json`: the comments of Ludii's source, collected by `extract.py` from the Java checkout.
- `tools/language/additions/*.toml`: texts, notes and examples of our own, which replace or complete Ludii's. `briefs.txt` has the lines of the index, `topics/*.md` the introductions, `terms.txt` the words of rulebooks.
- `tools/language/usage.tsv`: which game uses what, written by `ludii check examples usage`.
- `tools/language/support.json`: what this version leaves out, found by `probe.py`, which tries everything that no finished game uses.
- `tools/language/frames.lud`: the small games in which examples are tried.

`python3 tools/language/lists.py` writes the two `INDEX.md` of the recipes and pitfalls, and `llms.txt`, from the files. `cargo test -p ludii-author --test recipes` plays all recipes and pitfalls. `tools/skill.sh` puts this folder, the checker and the finished games together as a skill (`skills/ludii-game-author`).

`ludii check examples` tries every example in this folder with the engine: each is put into the small game for its kind, or is a whole game, and has to be read, built and played. Texts under "Not in this version" and "Wrong" have to be refused.

## Source

The texts of `reference/` come from Ludii 1.3.14, (c) Cameron Browne and co-authors, under CC BY-NC-ND 4.0, used and changed with the permission of Cameron Browne. Corrections, notes and introductions are by Every Board.
