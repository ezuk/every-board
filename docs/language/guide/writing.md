# Writing the file

The language in the order in which an author needs it. The syntax is in `../GRAMMAR.md`, every rule in `../reference/`. Look up each name before you use it for the first time: `node find.mjs "move Hop" "is Line"`.

## The first version

Board, pieces, setup and one simple move. It has to open before anything else is added.

```lud
(game "Small Crossing"
    (players {(player N) (player S)})
    (equipment {
        (board (square 5))
        (piece "Pawn" Each (move Step (directions {Forward FR FL}) (to if:(is Empty (to)))))
        (regions P1 (sites Top))
        (regions P2 (sites Bottom))
    })
    (rules
        (start {
            (place "Pawn1" (sites Bottom))
            (place "Pawn2" (sites Top))
        })
        (play (forEach Piece))
        (end {
            (if (is In (last To) (sites Mover)) (result Mover Win))
            (if (no Moves Next) (result Next Loss))
        })
    )
)
```

How to read it: `(piece ... Each <moves>)` says what one piece can do. `(forEach Piece)` in the play offers the moves of all pieces of the player whose turn it is. After every move the end rules are looked at from the top, and the first one that is true counts.

## Who is who

- `Mover` is the player whose turn it is, `Next` the one after. In `(then ...)` and in the end rules `Mover` has already moved, so the player who is now to move is `Next`.
- `P1`, `P2` are players by number. P1 begins. Give P1 to the side that begins, whatever its colour.
- `Each` in the equipment and setup makes one for every player: `(piece "Pawn" Each)` gives "Pawn1" and "Pawn2". `Shared` belongs to all, `Neutral` to nobody.
- As a number a player is `(mover)`, `(next)`, `(who at:(to))`. As a word it is `Mover`, `Next`. A form takes one or the other; the reference says which.
- `(is Friend (who at:(to)))`, `(is Enemy (who at:(to)))`, `(is Empty (to))`: these three tell what stands on a place.

## Where is where

- `(from)` is where the piece starts and `(to)` where it goes, while a move is being worked out. `(between)` is what lies in between, `(site)` the place in a loop.
- Afterwards, in `(then ...)`, in end rules and in the turn that follows, these are `(last From)` and `(last To)`.
- A set of places is `(sites ...)`: `(sites Bottom)`, `(sites Row 2)`, `(sites {"A1" "C3"})`, `(sites Empty)`, `(sites Occupied by:Mover)`, `(sites Around (to))`, `(sites Mover)` for the regions of a player.
- `(is Empty ...)`, `(who at:...)` and most conditions take one place. A set is asked by counting: `(= 0 (count Sites in:<sites>))`, `(no Pieces in:<sites>)`.
- Sets are joined, shared, taken away with `(union ...)`, `(intersection ...)`, `(difference ...)`, and sorted out with `(forEach <sites> if:<condition>)`, where the place is `(site)`.

## Players, equipment

- `(players 2)`, or with directions `(players {(player N) (player S)})` if anything goes forward.
- `(equipment { ... })` holds the board, pieces, hands, dice, regions, maps. All in braces.
- A hand is `(hand Each)`, a common supply `(hand Shared)`, dice `(dice d:6 num:2)`.
- Regions give names to places: `(regions "Castle" (sites {"C1" "C5"}))` is then `(sites "Castle")`, and `(regions P1 (sites Top))` is `(sites P1)`.
- `(map "Home" {(pair P1 "A1") (pair P2 "E5")})` gives a place for each player: `(mapEntry "Home" Mover)`.

## The setup

- `(place "Pawn1" (sites Bottom))`, `(place "King1" coord:"C1")`, `(place "Pawn1" {"A2" "B2"})`. A single coordinate needs `coord:` or braces.
- Into the hands: `(place "Stone" "Hand" count:5)` gives each player five of their own.
- Piles: `(set Count 4 to:(sites Track))` for sowing. Points: `(set Score Each 0)`.
- Several in braces: `(start { ... })`.

## Moves

- `(move Step ...)` one place on. `(move Slide ...)` over any number of empty places. `(move Hop ...)` over something. `(move Add (to ...))` puts a new piece on the board. `(move (from ...) (to ...))` takes a piece from one set of places to another: out of a hand, or anywhere at all. `(move Select ...)` only chooses a place, and `(then ...)` says what happens. `(move Pass)` passes.
- The order of the parts is fixed: directions, `(from ...)`, `(between ...)`, `(to ...)`, `(then ...)`; `../reference/moves.md` has it for each.
- Directions: `Orthogonal`, `Diagonal`, `All`, `Forward`, `(directions {Forward FR FL})`, or by the compass. `describe` lists what the board has. For pieces with two gaits write two moves.

Examples, as moves:

    (move Step Orthogonal (to if:(is Empty (to))))
    (move Slide Diagonal)
    (move Slide (between (max 2)) (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
    (move Hop (between if:(is Occupied (between))) (to if:(is Empty (to))))
    (move Leap "KnightWalk" (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))
    (move Add (to (sites Empty)))

- A slide with a condition for enemies still offers the empty places on the way. One move is enough for "any distance, may capture"; two would offer the same move twice.
- Give moves by themselves only to pieces that need them. A game of placing has no moves in the pieces, and its play is `(move Add (to (sites Empty)))`.

## Choosing between moves

- `(or a b)` or `(or {a b c})`: the player may choose any.
- `(priority {a b})`: if a has a move, only a. This is "must capture".
- `(if <condition> a b)`: a or b, as the position says. For stages of a turn, "has just jumped", dice.
- `(max Moves ...)`: only those that begin the longest turn. This is "must capture the most".
- `(do a ifAfterwards:<condition>)`: only moves after which something is true. This is "may not leave the king in check", "must leave a way", "must give the other seeds".
- `(do (roll) next:...)`: something that happens first, then the choice.

## Captures and other effects

An effect stands in one of two places. `(apply ...)` in the `(to ...)` or `(between ...)` works on that place, before the piece arrives. `(then ...)` at the end of the move works after it, with `(last To)`.

- Taking away: `(remove (to))`. Several places at once: `(remove (sites ...))`.
- By jumping: `(move Hop (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Empty (to))))`.
- Between two: `(custodial ...)` with `(between (max 1) ...)`. In line behind a place, as in the approach and withdrawal of Fanorona: `(directional ...)`. Without freedom: `(surround ...)` for one piece, `(enclose ...)` for a group.
- Turning over: `(flip ...)` with states, or `(take Control of:Next ...)`.
- Another turn for the same player: `(moveAgain)`, nearly always inside an `(if ...)`.
- Points: `(addScore Mover 1)`. Marks on a piece: `(set State at:(last To) 1)`. A number to remember: `(set Var "Name" 3)`, read with `(var "Name")`.
- Several effects: `(and { ... })` if they do not depend on each other, `(seq { ... })` if one needs what the other did.

## Turns

- The stages of a turn are told apart with `("SameTurn")`, which is true after `(moveAgain)`, or with `(count MovesThisTurn)`. `recipes/hop-forced-capture.lud`, `recipes/captured-pieces-return.lud`.
- Phases: `(phases { (phase "Placing" (play ...) (nextPhase Mover <condition> "Moving")) (phase "Moving" (play ...)) })`. `recipes/place-then-move.lud`.
- No position twice: `(meta (no Repeat))`. A swap after the first move: `(meta (swap))`. Passing by choice: `(or ... (move Pass))`.
- A player who has no move passes without a rule. If this should be a loss, or if both must be stuck, an end rule says so.

## The end

- `(if <condition> (result Mover Win))`, `Loss`, `Draw`. For points: `(byScore)`, which gives the win to the highest score.
- Winning conditions that occur most: `(is In (last To) (sites Mover))`, `(is Line 5)`, `(is Connected Mover)`, `(no Pieces Next)`, `(no Moves Next)`, `(all Passed)`, `(is Full)`, `(is Threatened ...)` for check, `(>= (score Mover) 10)`.
- For more than two players: `(forEach Player if:<condition> (result Player Loss))`. Who has lost no longer moves. `(result Mover Win)` takes only the winner out, and the others play on for the next place. If the first win ends the game, let all others lose at that moment (`../pitfalls/first-of-three-wins.lud`).
- Put wins before draws. Think of the endings that the rulebook does not name: stuck, full, going round in circles.

## Options and rulesets

Variants of a rulebook, and gaps with two likely answers, become options: `(option "Capture" <Capture> args:{ <rule> } { (item "Forced" <...> "...")** (item "Free" <...> "...") })`, with `<Capture:rule>` where the text goes. The item with the most stars is the usual one. A ruleset gives a name to a set of choices. `recipes/options.lud`. Test each of them: `try --all-options`, and `option Capture/Free` at the start of a scenario.

## Definitions

`(define "Name" ...)` gives a name to a text that is used more than once, or that is easier to read under a name. `#1` is its first argument. Do not give it the name of a piece, a region or a map. The ready-made ones in `../reference/definitions-rules.md` save much, for example `"StepToEmpty"`, `"HopCapture"`, `"SameTurn"`, `"BlockWin"`. Read what they say before you use them: `ludii expand file.lud` shows the file with all of them written out.

## What the file says about itself

```lud
(game "Small Row"
    (players 2)
    (equipment { (board (square 3)) (piece "Disc" Each) })
    (rules
        (play (move Add (to (sites Empty))))
        (end { (if (is Line 3) (result Mover Win)) (if (is Full) (result Mover Draw)) })
    )
)

(metadata
    (info {
        (description "Two players put discs on a board of nine squares.")
        (rules "Players take turns to put a disc on an empty square. Three in a row win, also diagonally. A full board without a row is a draw.")
        (source "The rulebook, second edition, page 4")
        (author "Who made up the game")
        (version "1.0")
        (classification "board/space/line")
    })
    (graphics {
        (board Style ConnectiveGoal)
        (player Colour P1 (colour DarkBlue))
    })
)
```

The apps show the description and the rules to the players. Write the assumptions there too, in a sentence. Name the source and the author, and take over texts of others only as far as you may.

## Drawings

- The name of a piece decides its drawing: `../reference/pictures.md` lists the names that have one, and digits at the end do not matter. If no picture has the name, the longest one that is part of it is taken: "Man" becomes a Chinese horse, because there is a picture called "ma". For a man of a rulebook take "Counter", "Disc" or "Marker". `describe` has a line `drawn` for all pieces whose picture has another name.
- Colours of players, looks of boards and pieces: `../reference/looks.md`, `looks-pieces.md`. Most games need nothing, or a board style and two colours.
- Marks on the board: `(show Symbol ...)`, `(region Colour ...)`.
- A square board played on points shows dotted diagonals. `(show Edges Diagonal Hidden)` takes them away if they are not lines of the game.
- Make the picture after each change and look at it.
