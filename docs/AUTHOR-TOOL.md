# The checker for authors

The checker tells an author, a person or a language model, whether a game file in the Ludii language is right. It answers six questions, in the order in which they come up:

1. Does the file read? Every mistake in one go, with its place and what to write instead.
2. What does it mean? Players, board, pieces, opening, options.
3. How does it play? Many games, who wins, how long they are, and which rules never came into effect.
4. Is it the game I meant? Positions and moves that you write down from the rulebook, with what must be true then.
5. Do two files play the same game?
6. How does it look? A picture of any position.

A file that reads is not yet the game in the rulebook. The usual failure is a plausible file that plays by other rules, so do not stop before the fourth question.

## How to run it

The same Rust code runs in two forms, and both take the same commands and give the same answers.

| Form | How to run it | What it needs |
| --- | --- | --- |
| Node package | `node packages/author/cli.mjs try game.lud` | Node 18 or later, and nothing else from this repository. `tools/build.sh author` builds it |
| Native tool | `target/release/ludii try game.lud` | This repository. It is about three times as fast |

In this document `author` stands for either of them. All examples are real: a test (`crates/ludii-author/tests/manual.rs`) runs each and compares what it prints.

| Command | What it does |
| --- | --- |
| `try <file>` | Questions 1 to 3 in one go |
| `read <file>` | Finds the mistakes, without playing |
| `describe <file>` | Says what the file means |
| `expand <file>` | Writes the file out with every definition and option filled in |
| `moves <file>` | Lists the legal moves in words, at the start or after some steps |
| `test <file> <scenarios>` | Tries positions and moves that you wrote down |
| `compare <file> <other file>` | Finds out whether two files play the same game |
| `picture <file> <out.svg or out.png>` | Draws the opening, or the position after some steps |
| `rule <name>` | Shows every form of a rule, the words of a set, or the text of a ready-made definition |
| `help [command]` | Lists the commands, or the options of one |

The exit code is 0 if all is well, 1 if something is wrong with the file (a mistake, a scenario that went differently, files that differ), and 2 if the command was not understood or a file is missing. The Node package also has 3, for a crash of the checker itself.

These options work with every command that reads a game:

| Option | What it does |
| --- | --- |
| `--json` | Answers with JSON, for programs |
| `--option "Board Size/7x7"` | Chooses an option of the game, by heading and item. Can be repeated |
| `--ruleset "Ruleset/Wari (Observed)"` | Chooses a ruleset |
| `--with other.lud` | Also uses the definitions (`.def`) or the game (`.lud`) in this file. A match, which consists of several games, needs the files of its games |

## From a broken file to a proven one

The rules: *Two players have five runners each on the first row of a board of five by five squares. A runner steps straight ahead onto an empty square. It takes a runner of the other player by stepping diagonally ahead. Whoever reaches the far row wins, and so does a player who leaves the other one without a move.*

A first attempt, `broken.lud`:

```
(game "Crossing"
    (players 2)
    (equipment {
        (board (sqare 5))
        (piece "Runner" Each
            (or
                (move Step Forward (to if:(is Empty (to))))
                (move Step (directions {FR FL}) (to condition:(is Enemy (who at:(to))) (apply (remove (to)))))
            )
        )
        (regions P1 (sites Bottom))
        (regions P2 (sites Top))
    })
    (rules
        (start {
            (place "Runner1" (sites Bottom))
            (place "Runner2" (sites Top))
        })
        (play (forEachPiece))
        (end (if (is In (last To) (sites Mover)) (result Mover Win)))
    )
)
```

### Does it read?

```console
$ author read broken.lud
line 4, column 16: error: '(sqare ...)' is not part of the language. Did you mean '(square ...)'?
    in: (sqare 5)

line 8, column 53: error: (to ...) has no argument called 'condition'
    in: condition:(is Enemy (who at:(to)))
    takes: (to [<one of Cell, Edge, Vertex (type)>] [<a set of sites (region)>] [<a number (loc)>] [level:<a number>] [<(rotations ...) (rotations)>] [if:<a condition>] [<(apply ...) (effect)>])

line 19, column 15: error: '(forEachPiece ...)' is not part of the language. Write '(forEach Piece ...)'
    in: (forEachPiece)

3 mistakes
```

Each mistake has its line and column, the text it is about, what was expected, and under `takes` the forms that the rule does have: `[...]` can be left out, `<...>` is something to fill in, and a name with a colon has to be written. `rule` shows them for any name.

```console
$ author rule Step
Step as a move
  (step [<(from ...) (from)>] [<a direction, such as N, Forward or Orthogonal (directions)>] <(to ...) (to)> [stack:<a condition>] [<(then ...) (then)>])

Step
  (step <a kind of graph element (from)> <a kind of graph element (to)>)
```

```console
$ author rule Forward
Forward is one of the words BL, BLL, BLLL, BR, BRR, BRRR, Backward, Backwards, FL, FLL, FLLL, FR, FRR, FRRR, Forward, Forwards, Leftward, Leftwards, OppositeDirection, Rightward, Rightwards, SameDirection
  taken by (ahead ...), (all ...), (count ...), (countSizeBiggestGroup ...), (difference ...), (directional ...), (directions ...), (enclose ...), (forEach ...), (hop ...), (if ...), (is ...), (move ...), (note ...), (push ...), (sites ...), (size ...), (sizes ...), (slide ...), (step ...), (union ...)
```

```console
$ author rule "Checkmate"
"Checkmate" is a ready-made definition of Ludii that takes 1 argument (def/rules/end/Checkmate.def):

// If the next player is checkmate, the mover is winning. This ludemeplex can be used only in an ending condition.
// #1 = The name of the piece to check.
// @example ("Checkmate" "King")

(define "Checkmate"
    (if (and
            ("IsInCheck" #1 Next)
            (not (can Move (do (forEach Piece Next) ifAfterwards:(not ("IsInCheck" #1 Next)))))
        )
        (result Mover Win)
    )
)
```

### What does it mean, and how does it play?

`wrong.lud` has these three mistakes put right. It reads, and it is still not the game:

```console
$ author try wrong.lud
name      Crossing
players   P1 Player 1, P2 Player 2 (players move in turn; Player 1 begins)
board     (board (square 5))
          pieces go on its 25 cells; it has 25 cells, 36 points, 60 lines
          A5 B5 C5 D5 E5
          A4 B4 C4 D4 E4
          A3 B3 C3 D3 E3
          A2 B2 C2 D2 E2
          A1 B1 C1 D1 E1
          numbered from 0 (A1) to 24 (E5)
          Orthogonal is N E S W; Diagonal is NE SE SW NW; no direction means both
pieces    P1: Runner1
pieces    P2: Runner2
drawn     Runner1 with its name on it, Runner2 with its name on it
opening   Runner1 on A1 B1 C1 D1 E1
opening   Runner2 on A5 B5 C5 D5 E5

Moves at the start: 5
  A1-A2 B1-B2 C1-C2 D1-D2 E1-E2

100 games at random:
  Player 1 won 0 (0%), Player 2 won 0 (0%), draws 100 (100%)
  39 moves long; 2.5 moves to choose from on average, 8 at most
  a player had no move and had to pass 2000 times, in 100 of the games; first after 1 moves (B1-B2): Player 2 cannot move

2 games by the computer:
  Player 1 won 0 (0%), Player 2 won 0 (0%), draws 2 (100%)
  39 moves long; 2.6 moves to choose from on average, 6 at most
  a player had no move and had to pass 40 times, in 2 of the games; first after 1 moves (A1-A2): Player 2 cannot move

These rules never came into effect in these games. Each is either rare or a mistake:
  line 20: the ending (if (is In (last To) (sites Mover)) (result Mover Win)) was never reached
```

Three things give it away. Every game is a draw. Player 2 can never move, not even once. And the ending in line 20 was never reached. The reasons are that `(players 2)` does not say which way each player goes, so the runners of both go up the board, and that the regions belong to the wrong players.

The last list names the rules of the file that never came into effect: a condition that was never true or never false, moves that were never possible, effects that never happened, endings that were never reached. Such a rule is either rare or a mistake. Play more games with `--games 1000` to find out which. Only moves that were really made count, not those that the computer thought about, and rules that say themselves that they do nothing, `(if False ...)` and `(sites {})`, are left out.

This is `crossing.lud`, which gives each player a direction and swaps the regions:

```
(game "Crossing"
    (players {(player N) (player S)})
    (equipment {
        (board (square 5))
        (piece "Runner" Each
            (or
                (move Step Forward (to if:(is Empty (to))))
                (move Step (directions {FR FL})
                    (to if:(is Enemy (who at:(to))) (apply (remove (to))))
                )
            )
        )
        (regions P1 (sites Top))
        (regions P2 (sites Bottom))
    })
    (rules
        (start {
            (place "Runner1" (sites Bottom))
            (place "Runner2" (sites Top))
        })
        (play (forEach Piece))
        (end {
            (if (is In (last To) (sites Mover)) (result Mover Win))
            (if (no Moves Next) (result Mover Win))
        })
    )
)
```

```console
$ author try crossing.lud
name      Crossing
players   P1 Player 1, P2 Player 2 (players move in turn; Player 1 begins)
board     (board (square 5))
          pieces go on its 25 cells; it has 25 cells, 36 points, 60 lines
          A5 B5 C5 D5 E5
          A4 B4 C4 D4 E4
          A3 B3 C3 D3 E3
          A2 B2 C2 D2 E2
          A1 B1 C1 D1 E1
          numbered from 0 (A1) to 24 (E5)
          Orthogonal is N E S W; Diagonal is NE SE SW NW; no direction means both
pieces    P1: Runner1
pieces    P2: Runner2
drawn     Runner1 with its name on it, Runner2 with its name on it
opening   Runner1 on A1 B1 C1 D1 E1
opening   Runner2 on A5 B5 C5 D5 E5

Moves at the start: 5
  A1-A2 B1-B2 C1-C2 D1-D2 E1-E2

100 games at random:
  Player 1 won 53 (53%), Player 2 won 47 (47%), draws 0 (0%)
  7 to 26 moves long, half of them up to 17; 4.5 moves to choose from on average, 8 at most

2 games by the computer:
  Player 1 won 1 (50%), Player 2 won 1 (50%), draws 0 (0%)
  12 to 21 moves long, half of them up to 21; 4.5 moves to choose from on average, 6 at most

Every rule came into effect in these games.
```

Deduction puzzles, whose places get values instead of pieces, are filled in at random only at places without an answer, so a random game ends solved or stuck. The computer does not play them. Instead the checker looks for the solutions, and stops when it has two, because a good puzzle has exactly one. `latin.lud` asks for 1 to 4 once in each row and column:

```console
$ author try latin.lud
name      Small Latin Square
players   P1 Player 1 (one player)
board     (board (square 4) (values Cell (range 1 4)))
          pieces go on its 16 cells; it has 16 cells, 25 points, 40 lines
          A4 B4 C4 D4
          A3 B3 C3 D3
          A2 B2 C2 D2
          A1 B1 C1 D1
          numbered from 0 (A1) to 15 (D4)
          Orthogonal is N E S W; Diagonal is NE SE SW NW; no direction means both
opening   answers on A1=1 D1=2 B2=2 C3=3 B4=4
uses      a puzzle to deduce

Moves at the start: 64
  A2 A3 A4 B1 B3 C1 C2 C4 D2 D3 D4

100 games at random:
  solved 16 (16%), not solved 84 (84%)
  7 to 11 moves long, half of them up to 9; 53.5 moves to choose from on average, 64 at most

The puzzle has exactly one solution: A1=1 B1=3 C1=4 D1=2 A2=4 B2=2 C2=1 D2=3 A3=2 B3=1 C3=3 D3=4 A4=3 B4=4 C4=2 D4=1

Every rule came into effect in these games.
```

If the search runs out of work, it says that there may be others. In some puzzles an answer only becomes possible after another one. No search through every order is made then, and the answer says that too.

### How long does it take?

100 games of a small game take a second or two, and a file with a large board and long turns can need minutes. Begin with `--games 10 --computer 1`, and take more once that shows nothing odd. `--work 200` ends the whole run after a quarter of the usual work; games that did not fit in are counted as broken off, and the report comes all the same. With `--all-options` each variant plays 20 games at most: lower `--games` as well, or try one option at a time with `--option`. Nothing is printed before the end, so a run that is stopped from outside leaves no report.

### One side wins nearly always

Play at random says little when the sides are unequal. In a hunt the many weak pieces need a plan, and neither chance nor the casual computer opponent has one, so the hunter wins every game although nothing is wrong. Show it before you call it a law of the game:

- A scenario in which the side that never wins does win, by the ending of the rulebook. Its ending is in the list of rules that never came into effect, and this is its proof.
- The steps towards it: set up a position a few moves before that end, and check with `expect moves` that the stronger side has exactly the ways out that the rulebook leaves it.
- `--computer 6 --games 0 --work 4000` lets the computer think longer. If the share of wins moves towards the weaker side, the reason is the play and not a rule.

If the wins stay on one side and no such scenario can be found, look for the wrong player in an end rule, a goal that is reached at the start, or a side that cannot move the way it should.

### Is it the game I meant?

Games at random show that a file can be played, not that it follows the rulebook. For that, write down what the rulebook says, sentence by sentence, as positions and moves. This is `crossing.scenario`:

```
# From the rules: "A runner steps straight ahead onto an empty square. It takes a runner of the
# other player by stepping diagonally ahead. Whoever reaches the far row wins, and so does a player
# who leaves the other one without a move."
scenario Runners step straight ahead
  expect moves: A1-A2 B1-B2 C1-C2 D1-D2 E1-E2

scenario A runner takes diagonally, and never straight ahead
  clear
  put Runner1 on C3
  put Runner2 on B4 C4 E5
  turn P1
  expect moves from C3: B4
  play C3-B4
  expect Runner2 only on C4 E5

scenario The far row wins
  clear
  put Runner1 on A4
  put Runner2 on E5
  turn P1
  play A4-A5
  expect winner P1

scenario A player without a move loses
  clear
  put Runner1 on C2
  put Runner2 on C4
  turn P1
  play C2-C3
  expect winner P1
```

```console
$ author test crossing.lud crossing.scenario
ok      Runners step straight ahead (1 expectation)
ok      A runner takes diagonally, and never straight ahead (2 expectations)
ok      The far row wins (1 expectation)
ok      A player without a move loses (1 expectation)

All 4 scenarios went as expected.
```

With the wrong file the same scenarios show what differs, and in which position:

```console
$ author test wrong.lud crossing.scenario
ok      Runners step straight ahead (1 expectation)
ok      A runner takes diagonally, and never straight ahead (2 expectations)
FAILED  The far row wins
        line 22: expect winner P1
            Player 2 to move
            position: Runner1 on A5; Runner2 on E5
FAILED  A player without a move loses
        line 30: expect winner P1
            Player 2 to move
            position: Runner1 on C3; Runner2 on C4

2 of 4 scenarios went differently.
```

## Scenarios

The tool explains the format itself:

```console
$ author help test
test <file> <scenarios>
  Tries positions and moves that you wrote down, and says what differs

  --json                   Answer with JSON, for programs
  --with FILE              Also use the definitions (.def) or the game (.lud) in this file

A file of scenarios is plain text with one instruction on each line. '#' starts a note.
Every scenario starts anew from the opening of the game.

  scenario <title>            Starts a scenario
  option Board Size/7x7       Chooses an option. Options and rulesets come first
  ruleset <name>              Chooses a ruleset
  play E2-E4, E7-E5           Makes these moves, one after the other
       D4                     A move that only happens on D4
       pass, swap             These moves
       A2-A3 + B7-B6          The moves of players who move together
       A8 "queen"             The one of several moves there that has this word in it. Words count
                              only whole: "Bet 1" is not "Bet 10"
       "<text of a move>"     The move with this text, as 'moves' lists it
  answer A1=2 B1=4            Gives these answers to places of a puzzle, one after the other
  throw 3 5                   Throws the dice for the coming move until they show this, in any order.
                              It goes last before 'play' or 'expect', after 'put' and 'turn'

  clear                       Takes all pieces away
  clear D4 E5                 Takes the pieces on these places away
  put Rook1 on D4 E5          Puts a piece on each of these places. After them can follow
                              x3 (so many), state 1, value 2 and turned 1
  turn P1                     Says who moves next
  score P1 10                 Sets the score, and in the same way: money P1 10, value P1 2,
                              phase P1 Movement, counter 3, pot 5, variable <name> 4

  expect moves: A1-A2 B1-B2   These are all legal moves, no more and no fewer
  expect moves from D4: D5 D6 These are all places to which the piece on D4 can go
  expect moves 20             How many there are. Also 'expect moves none', 'expect moves from D4 3'
  expect legal E2-E4, D2-D4   Each of them is legal
  expect illegal E2-E5        None of them is legal. In a puzzle also: expect illegal A1=2
  expect turn P2              This player moves next
  expect winner P1            How the game stands. Also 'expect loser P2', 'expect draw',
                              'expect over' and 'expect going'. 'expect loser P1' is also for a
                              puzzle that went wrong
  expect score P1 10          The score
  expect phase P1 Movement    The phase of a player
  expect empty D5             Nothing is there
  expect Pawn1 on D6          The piece is there
  expect Seed on A1 x5        So many of them are there
  expect Rook1 only on A1 H1  The piece is there and nowhere else
  expect Pawn2 x7             So many are left in all
  expect hidden D4 from P2    This player may not see which piece is there
  expect shown D4 to P2       Nothing about the piece there is secret for this player

Places are written as 'describe' lists them: D4, hand1:1 for the first place in the hand of player 1
(or hand in a move, for whoever moves), or the number of a site. The point D4 of a board whose rules
mean cells is point:D4, and the cell D4 of one whose rules mean points is cell:D4. Points and cells
are numbered on their own, so the corners of the cell D4 have other names. A line is line:A1/B1 after
the two points at its ends, or between:A1/B1 after the two cells beside it, or line:7. Pieces have the names
that 'describe' gives them, such as Rook1. Players are P1, P2 or their names.
```

### What a set position does not know

A position can be set without playing up to it. The engine sets the game up as usual, then makes the same changes that moves are made of (add, remove, set the score, and so on), and works out the legal moves and the end of the game as it does after any move. Nothing is written into its memory from outside, so a set position is always one that the engine can handle.

It has no past, though. Rules that ask what happened before see only the opening: the last move (`(last To)`), whether a piece has moved, repetition, captured pieces, remembered values, and how many moves were made. If such a rule matters, play the last moves with `play` after setting the position. A game that is over cannot be set further.

How often this matters was tried with random games of all 1,296 finished games. Every fifth of their first 30 positions was set anew and its legal moves compared with those of the game. In 797 games all of them were the same. In 236 more they were the same once the last one, two or three moves were played instead of set. In 95 even that was not enough. Half of them sow seeds, often in several laps, and others have an opening that counts moves. Five could not be set: puzzles where an answer is only possible after others. The remaining 163 throw dice or are matches of several games and were not tried.

`moves <file> --steps "play E2-E4; play E7-E5" --json` gives the instructions that set the position it arrived at, as `setup`.

## Comparing two files

`compare` plays both files side by side. Both get the same random decisions, and each turn it compares the legal moves by what they lead to: who has what where, who moves next, and the result. The text of the files, the names and the order of the moves do not count. It stops at the first difference.

```console
$ author compare crossing.lud wrong.lud
The files play different games.
At the start: A1-A2 leads to something else in the two files.
  only in the first: A1-A2 (Player 1 runner, Move A1 to A2; then: Player 2 to move); B1-B2 (Player 1 runner, Move B1 to B2; then: Player 2 to move); C1-C2 (Player 1 runner, Move C1 to C2; then: Player 2 to move); D1-D2 (Player 1 runner, Move D1 to D2; then: Player 2 to move); E1-E2 (Player 1 runner, Move E1 to E2; then: Player 2 to move)
  only in the second: A1-A2 (Player 1 runner, Move A1 to A2; then: Player 2 can only pass, Player 1 to move); B1-B2 (Player 1 runner, Move B1 to B2; then: Player 2 can only pass, Player 1 to move); C1-C2 (Player 1 runner, Move C1 to C2; then: Player 2 can only pass, Player 1 to move); D1-D2 (Player 1 runner, Move D1 to D2; then: Player 2 can only pass, Player 1 to move); E1-E2 (Player 1 runner, Move E1 to E2; then: Player 2 can only pass, Player 1 to move)
  position: Runner1 on A1 B1 C1 D1 E1; Runner2 on A5 B5 C5 D5 E5
Compared: 1 game side by side, 0 of them to the end, 1 turn and 10 legal moves.
The places of the boards were matched by coordinates.
```

It finds out by itself which places, pieces and players stand for each other. Places are matched by coordinates, or else by the shape of the boards, which may be turned, mirrored or stretched, and may use points where the other uses cells. Deduction puzzles get the same answers in the same places. If this is not enough, a mapping can be given.

| Option | What it does |
| --- | --- |
| `--games 20`, `--seed 1`, `--work 1500` | How many games, which random decisions, and how much work in millions of steps |
| `--option2`, `--ruleset2` | Options of the second file |
| `--pieces King=General,Pawn1=Soldier2` | Pieces that stand for each other |
| `--places A1=B2` | Places that stand for each other |
| `--players 2,1` | The first player of one file is the second of the other |
| `--ignore-hands` | Leaves out what is in hands, for a file that keeps pieces there which the other one creates |

There are three verdicts, which the JSON has as `verdict`. `same` means that at least one game came to its end and no difference showed up in any. `different` comes with the first difference. `unknown` means that no difference was found, but that no game came to its end, because the work ran out or because chance decides so much, as in a shuffled deck, that it cannot be made the same in both files. Only `same` has the exit code 0.

In a turn with more than 60 moves that go to the same places in both files, the effects of 30 of them are compared, picked at random. A difference in what the others do can be missed in that turn.

A rule that hardly ever matters can differ without being noticed. So the answer lists the rules of both files that never came into effect in the games that were compared, and the conditions that were never false. Allow more games, and write scenarios for the rest.

`soldiers-of-five.lud` in `crates/ludii-author/tests/docs` is the game of `crossing.lud` by another hand: on points instead of squares, seen from the other side, and with an ending more that is never needed.

```console
$ author compare crossing.lud soldiers-of-five.lud
The files play the same game, as far as 20 games side by side, 20 of them to the end, 312 turns and 2956 legal moves can tell.
The places of the boards were matched by where they are, with the first board turned 180 degrees.
Pieces: Runner1 = Soldier1, Runner2 = Soldier2

These rules never came into effect, or never went the other way, so a difference in them would not show:
  crossing.lud, line 24: the ending (if (no Moves Next) (result Mover Win)) was never reached
  soldiers-of-five.lud, line 25: the ending (if (no Pieces Next) (result Mover Win)) was never reached
  soldiers-of-five.lud, line 26: the ending (if (no Moves Next) (result Mover Win)) was never reached
```

How well it notices was tried by changing one rule in each of 150 finished games, picked at random: a direction, a result, a number, a condition (`tools/dev/changed_rules.py`). It noticed 126 of the changes. In 7 cases the answer lists the changed rule among those that never came into effect or never went the other way, and in 3 the change is in a definition that only another option uses. Four stayed `unknown`: two games are slow and need more `--work`, and two shuffle all pieces at the start. In 9 cases the changed file no longer reads. One changed file was called the same, rightly: it asks for three pieces on a board that only has room for two.

It is not fussy either: every finished game that can be compared is found to be the same as its own text written out with every definition filled in, and so are files that write a game in other words, on points instead of cells, turned, mirrored or on its side (`crates/ludii-author/tests/pairs`).

## Pictures

`author picture crossing.lud crossing.png` draws the opening, and `--steps "play C1-C2; play D5-D4"` a later position. The steps are those of a scenario, kept apart by `;`. A file that ends in `.svg` gets a drawing that can be scaled, and one in `.png` a picture that is 800 points wide. Both come from the scene that the apps show.

Who cannot look at the picture finds the usual surprise in the line `drawn` of `describe`. It lists the pieces whose picture has another name, such as a piece "Card", which is drawn as a car, and those that have none and show their name.

## JSON

With `--json` every command prints one JSON object. Fields without content are left out where noted with "?".

| Command | Fields |
| --- | --- |
| All of them, if something keeps them from working | `problem`: what is wrong with the command, with exit code 2 |
| All that read a game, if it has mistakes | `ok`: false, `findings` |
| `read` | `ok`, `findings` |
| `try` | `ok`, `findings`, `meaning`, `moves`, `random`, `computer`, `solutions`, `unused`, `variants` |
| `describe` | `findings`, `meaning` |
| `expand` | `text` |
| `moves` | `status`, `over`, `position` in words, `setup` as steps, `moves` |
| `test` | `ok`, `scenarios`: `title`, `line`, `expected` (how many expectations), `failures` |
| `compare` | `verdict`, `same`, `unused` (one list for each file), `games`, `finished`, `turns`, `moves`, `board`, `pieces`, `difference`?, `notes` |
| `picture` | `file` |
| `rule` | `name` and `meanings` (`gives`, `forms`), or `name` and `words`, or `definition`, `file`, `takes`, `text` |

In `random` and `computer`, `noMove`, `noChange` and `failed` say how often a player could not move, a move changed nothing or a rule could not be carried out. `first` tells the last moves before the first time, and `setup` the position as steps, ready for a scenario or for `moves --steps`.

A finding has `level` (`error` or `warning`), `line`, `column`, `text`, `message`, and where they help `instead` (what to write in the place of a wrong name), `forms`, `hints`, `file` (if it is in a ready-made definition) and `usedInLine`:

```console
$ author read broken.lud --json | head -30
{
  "findings": [
    {
      "column": 16,
      "instead": "square",
      "level": "error",
      "line": 4,
      "message": "'(sqare ...)' is not part of the language. Did you mean '(square ...)'?",
      "text": "(sqare 5)"
    },
    {
      "column": 53,
      "forms": [
        "(to [<one of Cell, Edge, Vertex (type)>] [<a set of sites (region)>] [<a number (loc)>] [level:<a number>] [<(rotations ...) (rotations)>] [if:<a condition>] [<(apply ...) (effect)>])"
      ],
      "level": "error",
      "line": 8,
      "message": "(to ...) has no argument called 'condition'",
      "text": "condition:(is Enemy (who at:(to)))"
    },
    {
      "column": 15,
      "level": "error",
      "line": 19,
      "message": "'(forEachPiece ...)' is not part of the language. Write '(forEach Piece ...)'",
      "text": "(forEachPiece)"
    }
  ],
  "ok": false
}
```

An entry of `moves` has `player`, `route` (`A1-A2`, as scenarios write it) and `words`. `random` and `computer` have `games`, `wins` (a name and a number for each player), `draws`, `limited` (ended by the limit on turns), `brokenOff` (ended by the work budget), `failed` (ended by a rule that cannot be carried out: `times`, `games`, `first`), `length` (shortest, median, longest), `choices` (the average number of legal moves), `mostChoices`, `noMove` and `noChange` (how often a player could only pass, and moves that changed nothing: `times`, `games`, `first`). `solutions` is there for deduction puzzles, and `computer` is not. It has `found` (2 at most), `isComplete` (there are no others), `hasOrder` (some answers are only possible after others) and `first`, as `A1=2`. An entry of `unused` has `line`, `column`, `kind`, `text` and `what`. `variants` has the same for every option, if `--all-options` asks for it. A `difference` has `kind` (`board`, `pieces`, `moves`, `position` or `result`), `message`, `game`, `moves` (played up to there), `onlyFirst`, `onlySecond` and `position`.

## The Node package

```js
import { ask, needs, run } from './packages/author/index.mjs';

const files = { 'game.lud': text };
const { code, text: told } = run(['try', 'game.lud'], files);
const { findings } = ask(['read', 'game.lud'], files);
const picture = run(['picture', 'game.lud', 'board.png'], files).file.content;
```

`run` gives the exit code, the text and, for pictures, the file. `ask` gives the JSON as an object. Neither touches the disk: `needs(args)` names the files whose texts a command wants. A crash inside the engine gives code 3, and the next call starts a new engine.

The package has the ready-made definitions of Ludii inside. They are the work of the Ludii team at Maastricht University, under CC BY-NC-ND 4.0, included with the permission of Cameron Browne (`packages/author/LICENSE.md`).

## Limits

Every loop has a budget of work, counted in small steps and not in seconds, so the same command gives the same answer on every computer. A file that needs more is broken off, and the answer says so. `--work` raises it.

- Games by the computer opponent show casual play, not good play.
- What random games do not reach is unknown. That a rule came into effect does not mean that it is right.
- Files over 1,000,000 bytes are not read.

## How it is checked

- `ludii check author` takes every finished game through reading, describing, drawing, two random games, and a comparison with its own text written out. All 1,296 pass.
- The same run lists the rules that never came into effect in `target/author-unused.tsv`. With only two games each, 806 games have such rules, 4,665 in all, a third of them in five huge games. `tools/dev/unused_rules.py` checks that the list is true: it takes 40 of these games, plays 30 random games of each, puts `False` or `True` in the place of conditions that were always that, and plays the same games again. All 32 changes in 25 games were without effect. One more, in a puzzle whose games all run out of work, only moved the point where they are broken off.
- `cargo test -p ludii-author` runs every example of this page, 49 typical mistakes with the answers that they should get, the scenarios and pairs of files in `crates/ludii-author/tests`, and hostile files that have to end with an answer.
- The same tests damage ten games in 140 places. 112 of these files have an error, and in 90 the answer points within three lines of the damage. In nearly all of the others a bracket is missing, and the answer names the one that stays open, which can be many lines above. The remaining 28 are still games.
- `npm --prefix packages/author test` compares the Node package with the native tool: `try` on every fiftieth game, the mistakes and the examples, and a scenario, a comparison and pictures. Both say the same to the letter.
- `ludii check author positions` compares set positions with those of real games, as described above.
