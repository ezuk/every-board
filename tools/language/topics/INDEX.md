# The Ludii language: what exists and where

This is the reference of the language in which games are written for Every Board. It has every rule that this version knows, by topic. Everything was tried with the engine, which plays the 1,296 finished games of Ludii 1.3.14 as Ludii does.

Read this file and `../GRAMMAR.md` once. Then load a topic file, or look up single names with `node find.mjs "is Line" sow` in the folder above. `node find.mjs --about "pie rule"` finds entries by the words of a rulebook, and `node find.mjs option` prints a part of the grammar.

## What to load for which question

- What is a word of the rulebook called here: terms.md, or `node find.mjs --about "forced capture"`
- How is a file written, what does this message mean, how do definitions, options and rulesets work: `../GRAMMAR.md`
- The frame of a game, players, order of the parts: game.md
- The board: board.md for cells, points, tracks, regions and Mancala boards; board-shapes.md for the shape; board-changes.md to join shapes, cut holes or add lines. Ready boards for Morris, Alquerque, backgammon and Pachisi: definitions-boards.md
- Pieces, hands, dice: pieces.md. Whether a name has a drawing: pictures.md
- What stands where at the start: start.md
- How a piece moves: moves.md, moves-parts.md, directions.md. Ready moves such as "HopCapture" or "StepToEmpty": definitions-rules.md
- Choosing, forcing and limiting moves, dice in moves, check: moves-choice.md
- What a move does besides moving: captures.md, effects-state.md, effects-moving.md
- Sowing: sowing.md, and "OppositePit" and others in definitions-rules.md
- A question with yes or no: conditions-is.md, conditions.md
- Which places: sites.md. How many: counting.md. Which place, player, piece or remembered number: values.md. Calculating and lists: numbers.md
- Phases, turns of several moves, repetition, passing: turns.md
- Winning, losing, drawing, scores: end.md
- Stacks, dominoes, tiles, large pieces, balls on balls: stacks.md
- Secrets: hidden.md. Puzzles with numbers: puzzles.md. Several games in one: matches.md
- How it looks: looks.md for the board, looks-pieces.md for pieces. What the file says about the game: about.md
- The values of a word like `TilingType`: words.md

## How to read an entry

- The heading is the name with its first word: `is Line` is written `(is Line ...)`. A name in quotes is a ready-made definition: `("HopCapture" ...)`. Something in round brackets behind a name tells it from others of the same name: `if (number)` is the `if` that gives a number.
- "Gives" says what a rule is, and so where it can stand: wherever a form asks for the same.
- "Games" is how many of the 1,296 finished games use it, with some short ones to look at.
- In a form, `<x>` is an argument, `[ ]` may be left out, `|` means one or the other, `{<x> ..}` is a list in braces, `x:` is a label that has to be written. The order is fixed. Below stand the arguments with the kind that each one takes and what is meant if it is left out.
- "Not in this version" marks what Ludii has and this engine turns down. No finished game uses it.

## Kinds

- moves: what a player can choose from. Stands in `(play ...)`, in a piece, and in rules about lists of moves.
- effect: something that happens. Stands in `(then ...)` and `(apply ...)`. Several need `(and {...})`. A rule for effects can also stand where moves are wanted; it is then a move that the player can choose. A rule that begins with `move`, and `(random ...)`, cannot stand in `(then ...)`.
- condition: true or false. `True` and `False` can stand there too.
- number: also stands for places, players and kinds of pieces. A player word such as `Mover` or `P1` can only stand where a form asks for a RoleType word. Where it asks for a number, write `(mover)`, `(next)`, `(player)` or `(id P1)`.
- sites: a set of places. A single place is `(sites {4})`, unless the form takes a number as well.
- list of numbers, range, directions: what they say.
- start rule, end rule, phase, board, board shape, equipment, graphics, information: parts of the file, each in its place.

## Mistakes that open but play wrongly

- Directions left out mean all neighbours, with the diagonals on a square board of cells: `(is Line 3)`, `(move Step ...)`, `(sites Around ...)`. On points, `(board (square 9) use:Vertex)`, they mean the lines of the board: the four straight ones, and slanting ones only where they are drawn, as with `diagonals:Alternating` or in a triangle. To count diagonal rows on the bare points it takes `(is Line 5 All)`.
- A direction that the board does not have gives nothing, without a message. The neighbours on `(hex 5)` are `E`, `W`, `NNE`, `NNW`, `SSE` and `SSW`, not `NE`, and `Forward` finds nothing there for a piece that faces `N`: directions.md.
- In end rules and in `(then ...)`, `Mover` has just moved. The player who is stuck is `Next`.
- `(from)` and `(to)` belong to the move that is being worked out. Afterwards it is `(last From)` and `(last To)`.
- A player without a move passes by force, and a game in which all pass is a draw. If being stuck loses, an end rule has to say so.
- Effects in `(and {...})` do not see each other. Use `(seq {...})` if one depends on another.
- The first list in `(priority {...})` that has a move hides the others, and the first end rule that gives a player a result counts.
- `(mancalaBoard 2 6)` has stores, and place 0 is one of them. With `store:None` the holes begin at 0.
- On a board that is played on points or lines, and on every mancala board, `(count at:(handSite P1))` is 0. It is `(count Cell at:(handSite P1))`.
- `(count Pieces ...)` counts the pieces in hands as well.
- `(move Add (piece "Disc") ...)` finds no piece and gives no move. It is `(piece "Disc1")` or `(piece (id "Disc" Mover))`. In a game with dice, `(move Add (to ...))` without a piece puts a die on the board.
- A piece that lands on another replaces it, whoever owns it. Every `(to ...)` of a step or hop needs its `if:`. A slide does not: `(move Slide (to if:(is Empty (to))))` stops at the first empty place. Without a `(to ...)` it goes over all empty places, and `(to if:(is Enemy (who at:(to))) (apply (remove (to))))` adds the capture. In a game with stacks it lies on top instead, and in a game with a hand equal pieces become a pile: stacks.md says when.
- `(remove ...)` takes the whole of a pile, also with `count:1`.
- `(place "Disc1" "Hand1")` puts the wrong piece if dice or another piece come first in the equipment. Without the numbers, `(place "Disc" "Hand" count:3)`, every player gets the own piece.
- `(apply ...)` happens before the piece arrives, `(then ...)` after it. A mark on the piece that moves belongs into `(then ...)`.
- `(no Moves Next)` is the only question about being stuck that is worked out anew. `(no Moves Mover)` ends a game a turn late or never.
- `(count Steps (step ...) ...)` is `Infinity` if there is no way.

`../pitfalls/INDEX.md` has these and more as small games with the wrong and the right text. `../GUIDE.md` leads from a rulebook to a file.
