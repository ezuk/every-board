# What cannot be written, and what to say then

There are three kinds of limits. For each the answer is the same: say so by name. Never replace a rule by a similar one in silence.

## What the language is not made for

- Skill of hand, time, words, drawing, knowledge, talking, trading by agreement. A game that rests on one of these is not a file.
- Rules that need a referee or an agreement ("the players decide whether the stones are dead"). There is a usual way around it: play until both pass and count what stands on the board. That is another rule. Name it.
- Pieces of free size on a board without places, such as sticks or coins that are pushed.
- Very large supplies of cards with a text of their own. Each text would be a rule, and the file grows with every card.

## What this version leaves out

Ludii has words that none of its finished games uses, and this engine turns most of them down. `read` then says "not in this version". The reference marks them; `reference/INDEX.md` lists them at the end of each topic. Those that a rulebook may lead to:

- Decks of playing cards: `card`, `deal`, `(move PlayCard)`, trumps. A small set of cards can be written as pieces with a value in hands: `recipes/choose-together.lud`, `recipes/draft-and-score.lud`, `recipes/hidden-pieces.lud`. A trick-taking game with 52 cards is better named as not possible.
- The equipment `(domino ...)`; a whole set, `(dominoes ...)`, does work.
- `(meta (no Suicide))`: write the ban into the move, `recipes/surround-territory.lud`.
- `(set Team ...)` during the game. Teams from the start do work: `recipes/teams.lud`.
- `(random ...)` as a choice between moves by chance. Chance comes from dice, `(value Random ...)`, `(sites Random ...)` or, at the start, `(place Random ...)`.
- `(sites Angled)`, `(count Neighbours)` and other sets and counts that no game uses. There is nearly always another way to say it. Look for it with `find.mjs --about`.

If a file from elsewhere is refused for such a word, the message gives the place. First look for the same rule in other words, and prove that it is the same with a scenario.

## What works, but only so far

- A game of more than 1,250 turns for each player, or 10,000 moves, is broken off and counts as a draw.
- Rules that search far ahead ("a move is forbidden if it lets the other side win") take much work. If `try` says that the work ran out, write the rule more simply, or raise the limit with `--work` to see whether it is only slow.
- The computer opponent plays any file, casually. It knows nothing about the game and is weak in games with secrets or long plans.
- Hidden pieces are hidden in what a player is shown. The rules see everything, and so do the moves that are offered: if a move is legal only when the hidden piece is a flag, its offer gives the flag away. Make the move legal for all, and let the effect decide.

## How to say it

In the list of statements:

    S12  A captured general may be bought back for three captured soldiers. (page 5)
         Not in the file. The language can do it, but not proven yet: two scenarios fail.
    S13  A game lasts at most 45 minutes. (page 1)
         Not in the file. There is no clock. Ended by the limit of turns instead.

- In the hand-over: first what is missing, then the rest.
- In the metadata, for the players: "In this version a captured general cannot be bought back."
- If the missing rule changes who wins or which move is best, do not call the file that game. Call it a variant without the rule, or do not hand it over.
