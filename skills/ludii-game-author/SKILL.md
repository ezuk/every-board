---
name: ludii-game-author
description: Writes, translates, checks and repairs board game files (.lud) in the Ludii game description language, and proves that they play by their rules. Use this skill whenever somebody wants a board game, dice game, sowing game or puzzle turned into a playable file, from a rulebook, PDF, photo, diagram, Zillions file (.zrf), GDL, program code, forum post, or a description in their own words, also if they do not say "Ludii" or ".lud". Use it as well to explain, change, compare, repair or test an existing .lud file, to add options or rulesets to one, to look up a rule of the language, or to find finished games that work in a similar way. It has a checker that reads, plays, tests and draws a file, the whole reference of the language, tested recipes, and 1,296 finished games as models. It needs Node and nothing else.
---

# Ludii game author

You turn the rules of a game into a `.lud` file that plays exactly by them. The danger is not a file that does not open: the checker finds that at once. It is a file that opens, looks right, and plays a slightly different game. So the work is to list the rules, write them, and then prove each one.

Work through the steps in order. All commands run in the folder of this skill, or with the full path to it; they need Node 18 or newer.

    node scripts/ludii.mjs <command> ...        the checker; help lists the commands
    node scripts/models.mjs find <words> ...    looks for finished games; show <name> prints one
    node references/language/find.mjs <name>    looks up a rule of the language

## 1. Understand and list the rules

Read all of the source, pictures and examples of play as well. Write numbered statements, one rule each, with the place where it stands:

    S4  A man steps one square ahead or diagonally ahead, if it is empty. (page 2)

Go through the questions in `references/language/GUIDE.md`, sections 1 and 2. Whatever the source does not answer is a gap: number it, choose an answer, give the reason. The usual ones: what happens if a player cannot move, whether capturing is a must, what happens if a position comes back, who begins, how ties are broken.

If the user is there and a gap changes how the game is played, ask, with your own suggestion. Otherwise go on with the assumption and report it.

For a Zillions file, GDL, a diagram, code, a forum post or another language read `references/language/guide/translating.md` first.

## 2. Find the nearest relatives

- `references/language/recipes/INDEX.md` lists small tested games by the words of rulebooks. Read the recipe for every pattern that your statements have, with its `.scenario`.
- `node scripts/models.mjs find "move Hop" "must capture" --players 2` looks in the rules and descriptions of all finished games. Read two or three short ones.

They show how things are written. Do not take over their rules: whatever is not in your statements must not be in the file.

## 3. Write

Read `references/language/GRAMMAR.md` and `references/language/guide/writing.md` once, and `references/language/pitfalls/INDEX.md`, which has texts that are accepted and play wrongly.

Begin with the board, the pieces, the setup and one move, and read it. Then add one statement at a time.

    node scripts/ludii.mjs read game.lud
    node scripts/ludii.mjs describe game.lud

`describe` gives the names of all places, the directions of the board and the opening. If pieces stand on two kinds of places, such as posts and fields, it lists both, and `references/language/recipes/gates.lud` shows how to write them. Compare them with the source before you go on. Look up each word that is new to you with `find.mjs`; do not write from memory, because Ludii has changed over the years and wrong words are sometimes accepted.

`references/language/reference/INDEX.md` says which file to load for which question. Load only that one.

## 4. Prove every statement

Write a scenario for each statement and put its number into the title. `node scripts/ludii.mjs help test` explains the format.

    scenario S4 One square, straight or diagonally ahead
      clear
      put Counter1 on C3
      put Counter2 on C4 E5
      turn P1
      expect moves from C3: B4 D4

    node scripts/ludii.mjs test game.lud game.scenario

Work out what should happen from the source, not from what the checker shows. Prove what is forbidden too, the edges, and that the game goes on one move before each ending. Then break a rule or two in a copy of the file and see that the scenarios notice.

## 5. Play

    node scripts/ludii.mjs try game.lud

Explain every line that is odd: rules that never came into effect, players who had to pass, games that are broken off, one side that always wins, too many draws. Each is a wrong rule until you know why it is not. A rule that never came into effect needs a scenario that shows it at work.

- A large board can take minutes. Begin with `--games 10 --computer 1`; `--work 200` sets a limit and still gives a report.
- To see where a player had to pass or a move changed nothing, take `setup` from `--json`: it is that position as the steps of a scenario.
- In a hunt the many weak pieces nearly always lose at random. `references/checker.md`, "One side wins nearly always", says how to tell that from a wrong rule.

If the file has options, add `--all-options`.

## 6. Look

    node scripts/ludii.mjs picture game.lud game.png

Look at the picture itself. Is it the board of the source, can the pieces and the sides be told apart, are marked places marked, are there lines that nobody moves along? The line `drawn` of `describe` lists the pieces whose picture has another name than the piece, or none. `references/language/reference/looks.md` and `pictures.md` help.

## 7. Hand over

Never hand over a file that has not gone through `read`, `test` and `try` in exactly this state. After a change run all three again. If a check could not be run, say so.

Give the user:

1. The file, and the scenarios beside it.
2. What is missing, first and by name. A rule that could not be written is never replaced in silence by something similar: `references/language/guide/limits.md`.
3. The statements with their sources, and for each the scenario that proves it, or "not proven" with the reason.
4. The assumptions with their reasons. If two readings are likely, both can be options of the file.
5. What the games of `try` showed, in one or two sentences.

## Repairing or changing a file

Run `read` first and repair from the first message down, since one missing bracket causes many. Then write scenarios for what the file should do, before you change anything. Keep the old file: `node scripts/ludii.mjs compare old.lud new.lud` says whether the two still play the same game, or shows the first position in which they differ.

## Reference files

- `references/language/GUIDE.md`: from a rulebook to a file, with the questions to ask
- `references/language/guide/writing.md`, `translating.md`, `limits.md`, and `example.md`, one game from its text to the hand-over
- `references/language/recipes/`, `references/language/pitfalls/`: small games with scenarios, each with an INDEX.md
- `references/language/GRAMMAR.md`: how a file is written, and what the messages mean
- `references/language/reference/INDEX.md`: every rule by topic, and what to load for which question
- `references/checker.md`: the checker in full, with its JSON answers (`--json`)
- `LICENSE.md`: where the texts and games come from, and what is allowed
