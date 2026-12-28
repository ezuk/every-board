# From a rulebook to a correct file

A file is correct when it opens, plays by the rules of the rulebook from the first move to the last, and shows well. The first and the last are easy to see. The second is where files fail: most wrong files open without a message and play a slightly different game. So this guide is mostly about finding out, before and after writing, what the rules are and whether the file has them.

It is written for language models and for people. It needs the checker (`ludii`, or `node cli.mjs` from `packages/author`; in the skill it is `node scripts/ludii.mjs`). Nothing here has to be believed: every example was run.

- `guide/writing.md`: the language in the order in which an author needs it.
- `recipes/INDEX.md`: small complete games for the patterns of rulebooks, with their proofs.
- `pitfalls/INDEX.md`: texts that are accepted and play wrongly.
- `guide/translating.md`: from Zillions files, Game Description Language, diagrams, forum posts, program code and other languages.
- `guide/limits.md`: what cannot be written, and what to say then.
- `guide/example.md`: one game from its text to the hand-over, with everything in between.
- `GRAMMAR.md` and `reference/INDEX.md`: the syntax, and every rule of the language. `find.mjs` looks things up.

## The work in order

1. Read all of the source. Write the rules down as numbered statements, each with the place where it stands.
2. Ask the questions below. Every one that the source does not answer is a gap. Name it, choose an answer, and say why.
3. Choose the board, and write down what its places are called.
4. Find the family and the nearest relatives among the finished games and recipes. Read two or three of them.
5. Write the file in small steps, and let the checker read it after each.
6. Prove every statement with a scenario: what is allowed, and what is not.
7. Let the checker play a hundred games, and explain everything odd that it reports.
8. Look at the picture.
9. Hand over the file with the statements, their proofs, the assumptions, and what could not be expressed.

Do not begin with step 5. A game written before its rules are listed is a game like the one in the rulebook.

## 1. Rules as statements

One statement says one thing that can be seen on a board, and it can be true or false of a file. Give each a number and its source.

    S1  The board has 5 by 5 squares. (page 1, picture)
    S2  Each player has five stones, on the row nearest to them. (page 1)
    S3  White begins. (page 1)
    S4  In turn a player moves one stone to a neighbouring square, straight or diagonally. (page 2)
    S5  The square has to be empty. (page 2, "free")
    S6  Whoever has a stone on the far row wins at once. (page 3)
    G1  Not said: what happens if a player cannot move. Assumed: the player loses, as in the games it
        is compared with on page 4.

- Take sentences apart. "A man jumps over an enemy next to him and takes him" says: over what, how far away it stands, where the man lands, whether that place has to be empty, what happens to the piece.
- For every statement think of one position with a move that it allows and a move that it forbids. If you cannot, the statement is not clear yet. These two moves are later the scenario.
- Write down examples of play and diagrams too. They are the best tests there are. If an example contradicts the text, name it as a gap; as a rule the example shows what is meant.
- If one statement leaves nothing for another to do, one of them is read wrongly. Rulebooks seldom say a rule that has no effect.
- Keep the words of the source in the statement if they are unusual. "Orthogonally adjacent" is clear, "next to" is a question.

## 2. Questions that a rulebook has to answer

Go through all of them. Most rulebooks leave out five to ten. What is written in brackets is the usual meaning if a book is silent, but it is an assumption and belongs into the list.

**Players and turns**

- How many players? Who begins? The player who begins is P1 in the file, whatever the colour. (The first one named, White, or the side with fewer pieces: this varies too much to guess.)
- Do players move in turn, or together?
- What is a turn: one action or several? "Move" often means the whole turn, sometimes a single step of it.
- What gives another turn? Is it a duty or a choice? What if the player cannot use it?
- May a player pass? Always, never, only when stuck? (Only when stuck.)
- Is the first turn different? Is there a swap of sides after it?

**Moving**

- In which directions? "In any direction" may leave out the diagonals. On points it means along the lines.
- Straight ahead as seen by whom? What does a piece do on the last row?
- How far: exactly, up to, as far as it likes?
- What may lie in between, and what may stand on the last place: nothing, an enemy, a friend?
- When jumping: over whom, over how many, over gaps, does the piece land right behind?

**Capturing**

- How: by moving onto, jumping over, enclosing, surrounding, meeting, dice?
- Must a player capture? If there are several ways, is it free, or the largest number?
- Does a capture go on with the same piece? Must it? Are the pieces taken at once or at the end? May one be jumped twice?
- What happens to a captured piece: gone, in a hand, changes sides, starts anew?
- Does it also count if a player moves into the danger? (With enclosing captures: no.)

**The end**

- What wins? At once, or at the end of the round?
- With three or more players: does the first win end the game, or do the others play on for the next place?
- Can a player win, or lose, in the turn of another one? Then the ending asks each player and not only the mover.
- What if a player cannot move: loses, passes, draw? (Loses in most games of moving pieces. In games of placing and of points the game goes on or is counted.)
- What if nobody can move, or the board is full?
- What if a position comes back? A game with pieces that can go to and fro needs an answer, or it does not end.
- Can both sides reach the goal with one move? Who wins then?
- Can there be a tie? How is it broken?
- What is counted: pieces, places, both? Do pieces in hands count?

**Board, pieces, chance, secrets**

- Do pieces stand on squares or on crossings? How many there are along a side decides: 19 lines make 19 by 19 points and 18 by 18 squares.
- What is special about marked places?
- How many pieces has each side, where do they stand, does the picture agree with the text?
- Is the supply limited? What if it is used up?
- Which dice, how many, what counts double, may a throw be left unused, must the larger number be played?
- Who sees what, and when is it shown?

**Traps in the words**

- "May" and "must" are different rules. "Can" is usually "may".
- "Adjacent" with or without diagonals, "line of three" exactly or at least, "any number" with or without zero, "first row" from whose side, "last" move or last round.
- "Capture" sometimes means to take, sometimes to own a place.
- The same word for the player, the piece and the colour.
- The rule in the notes, in a caption, or under "Strategy": "you will never want to do X" says that X is allowed.
- Names of other games: "as in Draughts" depends on the country. Write down which rules you took.

## 3. The board

Decide first what a place is. Pieces on crossings: `use:Vertex`. Walls or lines that are drawn: the edges of a board. Everything else: cells.

- "8 by 8 squares": `(board (square 8))`. "3 rows of 5": `(board (rectangle 3 5))`, rows first.
- "9 lines each way", stones on the crossings: `(board (square 9) use:Vertex)`.
- "A hexagon with 5 cells on a side": `(board (hex 5))`. "A rhombus of 11": `(board (hex Diamond 11))`. "A triangle of 7": `(board (hex Triangle 7))`.
- A board with diagonal lines, as for Alquerque or Fox and Geese: `(board ("AlquerqueBoard" 5 5))` and its like in `reference/definitions-boards.md`. A mill board: `("NineMensMorrisBoard")`.
- "Two rows of six pits": `(mancalaBoard 2 6)`, or with `store:None` without the stores.
- A race around a square or a cross: a board with a `(track ...)`. `recipes/race-hit-and-safe.lud`.
- Holes, corners cut off, two shapes joined: `reference/board-changes.md`.
- Any other drawing of points and lines: `(graph vertices:{...} edges:{...})`. `recipes/points-and-lines.lud`.

Then make a file with the board alone and ask `describe`. It lists the names of all places as they lie, the first and last number, and the directions that lead to a neighbour. Write statements and scenarios with these names. `picture` shows the same.

- Places have coordinates, "A1" at the bottom left, letters to the right, numbers up. A rulebook may count from the top or turn the letters around. Note how its names become yours before you copy a position.
- They also have numbers from 0, bottom row first. On boards of an odd shape look them up.
- A hand is a place beside the board: `(handSite P1)`, in scenarios `hand1:1`.
- `(sites Bottom)`, `(sites Top)`, `(sites Row 1)`, `(sites Corners)`, `(sites Centre)`: rows are counted from 0.

## 4. The family and the relatives

Nearly every game has a relative among the 1,296 finished ones. Read the shortest that has the pattern, not the most famous. In the skill `node scripts/models.mjs find <words>` searches their rules and descriptions, and `show <name>` prints one. In the repository the files are in `games/lud`, sorted by family.

- Pieces that capture by moving onto others: `recipes/step-capture.lud`, `slide-checkmate.lud`. Games: Breakthrough, Chess and the hundreds around it (board/war/replacement).
- Draughts: `hop-forced-capture.lud`, `capture-the-most.lud`. Games: English Draughts, International Draughts (board/war/leaping).
- Enclosing between two: `custodial-escape.lud`. Games: Ludus Latrunculorum, Tablut, Brandub (board/war/custodial).
- Unequal sides: `hunt.lud`. Games: Fox and Geese, Bagh Bandi, Baghchal (board/hunt).
- Rows: `line.lud`, `place-then-move.lud`. Games: Gomoku, Connect Four, Nine Men's Morris (board/space/line).
- Connecting: `connect.lud`. Games: Hex, Y, Havannah (board/space/connection).
- Surrounding and counting places: `surround-territory.lud`, `flip.lud`. Games: Go, Reversi (board/space/territory).
- Blocking: `shoot-and-block.lud`, `walls.lud`, `large-tiles.lud`. Games: Amazons, Quoridor, Domineering (board/space/blocking, board/race/reach).
- Reaching a place: `hop-without-capture.lud`. Games: Halma, Chinese Checkers (board/race/fill).
- Races with dice: `race-hit-and-safe.lud`, `race-two-dice.lud`. Games: Ludo, Backgammon, Royal Game of Ur (board/race/escape).
- Sowing: `sow-and-capture.lud`, `sow-with-stores.lud`, `sow-relay.lud`. Games: Oware, Kalah, and more than 200 others (board/sow).
- Puzzles: `puzzle-moves.lud`, `puzzle-numbers.lud`. Games: Peg Solitaire, Sudoku (puzzle).
- Hands, bids, secrets: `draft-and-score.lud`, `bidding.lud`, `choose-together.lud`, `hidden-pieces.lud`.

A relative is a model for the wording, not for the rules. Take its frame, then go through your statements one by one. What the relative has and your list has not must go: a rule of Chess that slipped into a chess-like game is a mistake that nobody notices for a long time.

## 5. Writing

`guide/writing.md` goes through the parts of a file. Two habits save the most time:

- Grow the file. Board, pieces, the setup and one simple move come first; then `read`. Then one statement at a time, `read` and `test` after each. A mistake is then in the last few lines.
- Look up every name that you have not used before: `node find.mjs "move Hop"`. Names that seem likely are often wrong, and a wrong direction or a wrong player is accepted without a word. `pitfalls/INDEX.md` has the ones that happen most.

## 6. Proving

Write one scenario for each statement and put its number into the title. `ludii help test` explains the format, and every recipe has an example beside it.

    scenario S4 and S5 One square in any direction, if it is empty
      clear
      put Stone1 on C3 C4
      put Stone2 on D4
      turn P1
      expect moves from C3: B2 B3 B4 C2 D2 D3

    scenario S6 The far row wins
      clear
      put Stone1 on B4
      put Stone2 on E3
      turn P1
      play B4-B5
      expect winner P1

- `expect moves from C3: ...` is the strongest form. It says what is allowed and, by leaving it out, what is not. Work out the answer from the rulebook before you ask the checker, never copy it from the checker.
- Prove that a win happens and that the game goes on one move earlier.
- Try the edges: the corner, the far row, the last piece, the empty hand, the first move of each player, two captures at once, a capture that ends the game.
- Replay the examples of the rulebook.
- A position that you set has no past. For repetition, "has not moved yet", or a capture in the turn before, play the moves instead.
- One ending for each scenario: after the end no move is legal.
- Then test the test: break the rule in a copy of the file and see that the scenario fails. A scenario that cannot fail proves nothing.

If a scenario fails, first ask who is right. Read the statement again, then the message, which says what was possible instead, and the position. `ludii moves file.lud --steps "clear; put Stone1 on C3; turn P1"` shows the legal moves of any position in words.

## 7. Playing

`ludii try file.lud` plays 100 games at random and a few with the computer. For a large board begin with `--games 10 --computer 1`. Every line can be a rule that is wrong:

- **Rules that never came into effect.** The most useful part. A capture that never happens or an ending that never comes is often written wrongly. If it is only rare, prove it with a scenario.
- **Games that were broken off or are very long.** Is an ending missing? Can pieces go to and fro? Pieces that move freely at random may need hundreds of moves, so look at the games of the computer too.
- **A player had no move and had to pass.** Is this meant? It is the gap that rulebooks leave most often.
- **One side wins nearly always.** Often the wrong player in an end rule, or a goal that is reached at the start. In a hunt it can be the play: chance and the casual computer do badly with many weak pieces. Then prove with a scenario that the other side can win, and see whether the computer does better with more time (`--computer 6 --games 0 --work 4000`).
- **Draws everywhere.** An ending that names the wrong player, or a full board that is looked at too early.
- **The number of moves to choose from.** Count by hand for the opening position and compare.

If another file of the same game exists, `ludii compare a.lud b.lud` finds the first position in which they differ.

## 8. The picture

`ludii picture file.lud board.png`, also after some moves with `--steps`. Look at it, do not only make it.

- Is it the board of the rulebook, with its marks, turned the right way?
- Can the pieces be told apart, and which side they belong to? A piece without a drawing shows its name, and one whose name contains the name of a drawing gets that, "Man" a Chinese horse ("ma"). `describe` lists both in the line `drawn`. Choose a name from `reference/pictures.md`, or give it one with `(piece Style ...)` or `(piece Foreground ...)` in the graphics, as in `reference/looks-pieces.md`.
- Are pieces on points where the board has points? Are hands big enough? Do numbers show where they are needed (sowing, stacks, scores)?
- Are there lines that nobody moves along? On a square board played on points the diagonals of each cell are drawn dotted. If they are not lines of the game, `(metadata (graphics { (show Edges Diagonal Hidden) }))` takes them away.

## 9. Handing over

No file leaves without `read`, `test` and `try` having been run on this very text. With it go:

- the statements with their numbers and sources, and for each the scenario that proves it, or the words "not proven" and why;
- the assumptions, G1, G2 and so on, each with the reason. If two readings are both likely, write both as an option (`recipes/options.lud`) and choose the likelier one as the usual;
- what could not be written, by name: see `guide/limits.md`. A rule that is missing and named is an honest file. A rule that is missing and not named is a wrong one;
- what `try` said: games, results, lengths, rules without effect.

Put the rules in plain words, the source and the author of the game into the metadata as well. `guide/writing.md` shows where.
