# Translating from other sources

Whatever the source is, the way stays the same: first the numbered statements in plain words, then the file. Do not translate line by line. Other languages say how a move is computed; Ludii says which kind of move it is. The statements are the bridge, and they show what the source did not say because its program did it silently.

If the source can be run or has example games, use it as a test: play the same moves in both, and compare the legal moves after each.

## Zillions of Games (.zrf)

What stands here about the language of Zillions was compared with its language reference by Jeff Mallett (2003).

A rules file is text in brackets with `;` for comments. `(define name ...)` with `$1`, `$2` are macros like Ludii's definitions with `#1`. Read these parts:

- `(players White Black)` and `(turn-order White Black)`. The first in the turn order is P1. In a turn order, `(White Black)` is a turn in which White moves the pieces of Black, `(White capture-move)` one with moves of that type only, repeated names give several turns, and what follows `repeat` is the order from then on; a name with `?`, such as `?Dice`, is chance.
- `(board (grid (start-rectangle ...) (dimensions ("a/b/c/d" (50 0)) ("4/3/2/1" (0 50))) (directions (n 0 -1) (e 1 0) ...)))`. The dimensions give the names of the columns and rows, the first one from the left and from the top. Only the directions that are listed exist: without `ne` nothing goes diagonally. `(positions ...)` and `(links ...)` describe a board that is no grid: use `(graph ...)` and number the points yourself.
- `(symmetry Black (n s) (s n))`: Black's north is south. In Ludii `(players {(player N) (player S)})` and `Forward`.
- `(zone (name promotion-zone) (players White) (positions a4 b4))`: a region, `(regions "Promotion" P1 (sites Top))`.
- `(board-setup (White (Man a1 b1) (King off 1)))`: the start rules. `off 5` is a supply in the hand.
- `(piece (name Man) (moves ...) (drops ...))`. Moves are small programs that walk over the board:
  - a direction name walks one step, and the block ends quietly if the board ends there
  - `(verify empty?)`, `not-empty?`, `enemy?`, `friend?`, `not-friend?`: a condition. `(not-friend? n)` looks one step north
  - `add` ends the move here. Several `add` in one block are several moves
  - moving onto an enemy captures it without a word. `capture` takes the piece where the walk stands, as in a jump: `(n (verify enemy?) capture n (verify empty?) add)`
  - `(while empty? add n)` is a slide. `mark` and `back` remember a place and return. `cascade` moves a second piece, as in castling
  - `(add King)` promotes to a King on arrival. `(add-partial jumptype)` lets the same piece go on with moves of that type: `(moveAgain)`
  - `create`, `flip`, `change-owner`, `(set-attribute ...)`, `(set-flag ...)`: a new piece, the other owner, a mark on a piece, a note during the move
- `(move-type jumptype)` and `(move-priorities jumptype normaltype)`: `(priority {...})` over all pieces.
- `(win-condition (White) (absolute-config Man (goal-zone)))`: a man on any place of the zone. With places instead of a zone, `(absolute-config Man (a4 b4))`, all of them have to be taken. `(relative-config Man n Man n Man)` is a row. `(checkmated King)`, `(captured King)`, `(pieces-remaining 0)`, `stalemated`, `repetition`. `loss-condition`, `draw-condition` and `count-condition` in the same way. A condition can name one player or both.
- `(option "pass turn" true)` allows passing, `forced` only when nothing else is possible, `false` never. A player who may not pass and has no move is `stalemated`. If the file has no goal with `stalemated`, that is a draw, and a loss in a game for one. In Ludii the player would pass and the game go on, so it needs an end rule.
- `(option "pass partial" true)`: the player may stop in the middle of a chain of partial moves, `(or ... (move Pass))`. With `false` the chain has to be finished.
- `(option "maximal captures" true)`: the longest chain of partial moves is forced, `(max Moves ...)`. With `2` the more valuable pieces decide between chains of the same length; Zillions works out their value itself, so take the rule from another source.
- `(option "recycle captures" true)`: captured pieces go back to the supply and can be dropped again.
- `(variant ...)` changes parts of the game above it: an option or a ruleset.

What Zillions does without saying it, and has to be said in Ludii: that moving onto an enemy takes it; that a move needs a check whether the last place has a friend, if the file has no `(verify not-friend?)` it may take its own piece; checks and checkmate for `(checkmated King)`, which are three rules in Ludii (`recipes/slide-checkmate.lud`). A `.zrf` can use engine files (`.dll`) and pictures. What such a file decides is not in the text: name it as a gap.

An example. In Zillions:

    (game
      (title "Three Rows")
      (players White Black)
      (turn-order White Black)
      (board
        (grid
          (start-rectangle 0 0 50 50)
          (dimensions ("a/b/c/d" (50 0)) ("4/3/2/1" (0 50)))
          (directions (n 0 -1) (s 0 1) (e 1 0) (w -1 0))
        )
        (symmetry Black (n s) (s n))
        (zone (name end) (players White) (positions a4 b4 c4 d4))
        (zone (name end) (players Black) (positions a1 b1 c1 d1))
      )
      (board-setup (White (Man a1 b1 c1 d1)) (Black (Man a4 b4 c4 d4)))
      (piece (name Man) (moves
        (n (verify empty?) add)
        (n (verify enemy?) capture n (verify empty?) add)
      ))
      (win-condition (White Black) (absolute-config Man (end)))
      (loss-condition (White Black) stalemated)
    )

The statements: S1 four by four squares. S2 White begins, with four men on row 1; Black has four on row 4. S3 a man steps one square ahead, not diagonally, if it is empty. S4 or it jumps straight over an enemy to the empty square behind and takes it. S5 no capture is forced, for there are no priorities. S6 one man on the far row wins. S7 whoever has no move loses. In Ludii:

```lud
(game "Three Rows"
    (players {(player N) (player S)})
    (equipment {
        (board (square 4))
        (piece "Counter" Each
            (or
                (move Step Forward (to if:(is Empty (to))))
                (move Hop Forward
                    (between if:(is Enemy (who at:(between))) (apply (remove (between))))
                    (to if:(is Empty (to)))
                )
            )
        )
        (regions P1 (sites Top))
        (regions P2 (sites Bottom))
    })
    (rules
        (start { (place "Counter1" (sites Bottom)) (place "Counter2" (sites Top)) })
        (play (forEach Piece))
        (end {
            (if (is In (last To) (sites Mover)) (result Mover Win))
            (if (no Moves Next) (result Next Loss))
        })
    )
)
```

## Game Description Language (GDL)

GDL is a logic program. It says for a state which facts hold, which moves are legal, and which facts hold next. Read it like this:

- `(role white)`: the players, in this order. There is no turn order: look for `control`, `(true (control white))`. Moves are always made by all; `noop` is what the others do. If all have real moves in the same state, the game is simultaneous: `(mode Simultaneous)`.
- `(init (cell a 1 wp))`: the setup, one fact for each place. The first two terms are usually the column and row. Blank places are often facts too, `(cell a 2 b)`.
- `(<= (legal white (move ...)) ...)`: the conditions of a move. Look which places the variables run over: helper facts such as `(succ 1 2)`, `(nextcol a b)`, `(adjacent ?x ?y)` hold the geometry of the board and the directions.
- `(<= (next ...) (does ...) ...)`: what a move changes, and what stays (the frame rules, which Ludii does not need). Facts that count up, such as `(step 40)`, are a limit of moves. Facts like `(hasmoved ...)` are the state of a piece.
- `terminal` and `(goal white 100)`: the end and its results. 100 is a win, 50 a draw, 0 a loss, others are points. `terminal` can be true without any goal; name that as a gap.
- `(distinct ?x ?y)`: not the same. `(not ...)`, `(or ...)`.
- GDL-II adds `(sees ...)` for secrets and the role `random` for chance.

GDL has no words for "slide" or "line". They are spelled out as rules that call themselves, such as `(<= (clear ?x1 ?x2) (succ ?x1 ?x3) (cell ?x3 blank) (clear ?x3 ?x2))`. Name what such a rule does in one statement, then write the Ludii word for it. A GDL file is complete, so there are no gaps about stuck players: `legal` says it, often with `noop`.

## Diagrams, tables and photos

- Count lines and squares along two sides, and write the size down as a statement with the picture as its source. Then decide whether pieces stand on squares or crossings.
- Go through the picture row by row and write each row as text, dots for empty places:

      4  b . b .
      3  . b . b
      2  w . w .
      1  . w . w
         A B C D

- From such rows the setup follows place by place: `(place "Counter1" {"B1" "D1" "A2" "C2"})`. Compare the number of pieces with the text.
- Marked places (colours, stars, letters, arrows) mean something. If the text does not say what, it is a gap.
- After writing, make the picture of the file with `ludii picture` and compare it with the diagram, place by place. `ludii describe` prints the names of all places in rows, which can be laid beside the table.
- In a photo pieces can hide others, and the board can be seen from the other side. Write down what you could not see.
- Chess diagrams as text: in FEN, `rnbq/pppp/4/...`, the rows go from the top down, a number is so many empty squares, and small letters are the second player.
- Names of places in the source, such as 1 to 24 on a mill board, need a list of pairs: their name, your name. Keep it with the statements, for the example games use the names of the source.

## Example games in notation

Write the moves of an example game as a `play` line of a scenario and expect the result. This checks the setup, the directions, the captures and the end in one go. Set it up with the pairs of names from above. If a move is refused, either a rule is wrong or the example has a mistake; both are worth knowing.

    scenario The game of page 7
      play E2-E4, E7-E5, G1-F3
      expect legal B8-C6

## Forum posts, chats and descriptions from memory

- Separate what is a rule from what is an opinion, an idea for later, or an answer to somebody else. Later posts often correct the first one: note the date or number of the post as the source of each statement.
- Contradictions between posts are gaps. Take the latest word of the inventor, else the majority, and make the other reading an option.
- A description from memory forgets the ends: ask the questions of `../GUIDE.md` twice.
- If the game turns out to be a known one, look whether it is among the finished games before writing it, `node scripts/models.mjs find <words>`, and compare your statements with it. A local variant is not a mistake of the author of the post.

## Program code

A program in Python, JavaScript or another language is exact but hides rules in what it does not check. Look for: the size of the board and the direction in which rows are counted; the list of directions as pairs of numbers; the function that lists legal moves; what happens when this list is empty; the function that looks for the winner, and when it is called; limits such as a largest number of turns. Bugs in the program are not rules: if something looks like one, name it.

## Rulebooks in other languages

- Write the statements in the language in which you work, and keep the original word of each game term in brackets: S4 a man (pion, dam) ...
- Terms do not map one to one. "Schlagen" and "prendre" are to capture, whatever way. "Zug" is a move or a turn. "Feld" is a square or a point. "Stein" is a stone or a man. "Dame" is a queen, a king in Draughts, and the game itself. "Coup" is a move or a hit.
- "Darf", "kann", "peut", "può", "puede" are may. "Muss", "doit", "deve", "debe" are must.
- Reading direction: a caption that says "links" or "à gauche" is seen from the player who is named, or else from the bottom of the picture.

## Another Ludii file

A `.lud` from elsewhere may use another version of the language. Ask `ludii read`: the messages name what this version writes in another way. Definitions that the file expects from Ludii's library are there; others have to come with it (`--with`). If a word is not in this version at all, `limits.md` says what to do.
