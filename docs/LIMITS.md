# What is left out, and what is not known

## Left out

**Parts of the Ludii language that no shipped game uses**, with any option or ruleset. Of the
language's 758 constructs 187 are left out, of its 1,564 arguments 391, and of its 832 words 300.
`fixtures/checklist.tsv` lists every one with the number of games that use it. A file that needs
one is refused with a message that names it, and is never played differently from what it says.

**Versions of Ludii other than 1.3.14.** A game written for a later language may not open.

**Settings for Java's own computer players** (`metadata.ai`). They are read over, which changes
nothing that a player sees.

**A strong opponent.** The computer plays at a casual level: it chooses by playing out many
possible continuations, with no knowledge of any particular game, no opening book and no tuning.
In large or long games it can play badly.

**Zillons of Games files** (`.zrf`). Only Ludii's `.lud` and `.def` files open.

## Games for people only

| Game | Why the computer has no seat |
| --- | --- |
| Game of Life (simulation) | Nobody takes turns in it |

A file of your own is for people only for the same reason, or if players both hide pieces and
move at the same time, where a computer could not choose fairly. None of the shipped games is in
that second case. `ludii opponents` finds these games and compares them with
`fixtures/no-computer.tsv`.

## Limits of size

The website opens files of up to 8 MiB together, the iPhone app up to 15 MiB. The text of a
game, with its definitions and options written out, may hold 1,000,000 characters.

## Where the comparison with Java stops

- The four `Random ... Map` scenarios of Mini Wars draw their map from the clock in Java, so no
  two runs of Java agree.
- Java stops with an error at the first move of Latin Square on 31x31.
- Some games have an ending that no compared play has reached. They are `unknown` under
  "endings" in `docs/COMPATIBILITY.md`.
- Pictures are checked by rules (`docs/TESTING.md`), not by eye for every game.

## Not tried

- A real iPhone. The app has run in the simulator only.
- Safari, on a Mac or a phone. The website is tested in Playwright's builds of Chromium, Firefox
  and WebKit.
- Screen readers in use by a person.

Nothing was measured on a phone. `docs/MEASUREMENTS.md` has the speed on a Mac.
