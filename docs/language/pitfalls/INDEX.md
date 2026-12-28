# Pitfalls

Texts that the engine accepts and that play something else than was meant. Read this list before you write, and again when a scenario fails. Each one is a small game with both texts as an option, and the scenarios beside it show what each of them does.

## Moves

### A die on the board

`(move Add ...)` without a piece puts the piece whose number is that of the player. Dice are numbered before the pieces, so in a game with dice this is a die. Name the piece.

Wrong: `(move Add (to (sites Empty)))`

Right: `(move Add (piece (id "Disc" Mover)) (to (sites Empty)))`

Tried in `add-in-a-dice-game.lud`.

### A slide that goes only one step

A slide goes over empty places by itself. The condition of `(to ...)` says where it stops, so a slide to an empty place stops at the first one.

Wrong: `(move Slide Orthogonal (to if:(is Empty (to))))`

Right: `(move Slide Orthogonal)`

Tried in `slide-with-empty.lud`.

### A step onto a friend

A piece that arrives on another replaces it, whoever owns it. The condition of `(apply ...)` only decides whether something is captured. That of `(to ...)` decides whether the move is allowed.

Wrong: `(move Step Orthogonal (to (apply if:(is Enemy (who at:(to))) (remove (to)))))`

Right: `(move Step Orthogonal (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))`

Tried in `step-onto-a-friend.lud`.

## Directions

### A step where the board has no line

On points a move without a direction follows the lines of the board, and slanting lines that are drawn count: those of diagonals:Alternating and of a triangle. All also goes to points that no line leads to, across the open areas of a triangle.

Wrong: `(move Step All (to if:(is Empty (to))))`

Right: `(move Step (to if:(is Empty (to))))`

Tried in `all-leaves-the-lines.lud`.

### Pieces on points that do not go diagonally

Without a direction a move and `(is Line ...)` take the neighbours that share a line of the board. On the points of a `(square ...)` these are four, on its cells eight. Slanting lines that are drawn, as with diagonals:Alternating, count too. Say which directions are meant.

Wrong: `(is Line 3)`

Right: `(is Line 3 All)`

Tried in `diagonals-on-points.lud`.

### A direction that the board does not have

On `(hex 3)` the neighbours of a cell lie E, W, NNE, NNW, SSE and SSW. There is no NE and no NW, and a direction that the board does not have gives no move and no message. The command describe lists the directions of a board.

Wrong: `(move Step (directions {NE NW}) (to if:(is Empty (to))))`

Right: `(move Step (directions {NNE NNW}) (to if:(is Empty (to))))`

Tried in `directions-of-hexagons.lud`.

### All places up to a distance

distance:2 in `(sites Direction ...)` means at most two. If it has to be exactly two, take away the nearer ones or count the steps.

Wrong: `(sites Direction from:(from) Orthogonal distance:2)`

Right: `(forEach (sites Direction from:(from) Orthogonal distance:2) if:(= 2 (count Steps Orthogonal (from) (site))))`

Tried in `exact-distance.lud`.

### Forward without a direction of the player

Forward is where the player looks. With `(players 2)` nobody looks anywhere, and Forward means the same for both. Give the players their directions.

Wrong: `(players 2)`

Right: `(players {(player N) (player S)})`

Tried in `forward-of-players.lud`.

## Choice

### A capture that is forced only for the piece itself

`(priority {...})` inside a piece compares the moves of that piece alone. Other pieces still make their quiet moves. If any piece that can capture binds the whole side, put `(priority {...})` around `(forEach Piece ...)`.

Wrong: `(forEach Piece (priority { "Capture" "Step" }))`

Right: `(priority { (forEach Piece "Capture") (forEach Piece "Step") })`

Tried in `capture-forced-for-one-piece.lud`.

### A capture that should be forced

In `(or ...)` the player may choose anything. `(priority {...})` offers the first list that has a move, and hides the others.

Wrong: `(or "Captures" "Steps")`

Right: `(priority { "Captures" "Steps" })`

Tried in `capture-left-free.lud`.

### The most captures, counted for one jump only

Each jump of a chain is a move of its own. `(max Captures ...)` compares the next jump alone, and every jump takes one piece. `(max Moves ...)` looks at the whole chain.

Wrong: `(max Captures (forEach Piece))`

Right: `(max Moves (forEach Piece))`

Tried in `most-captures-in-a-turn.lud`.

## Captures

### A capture between two that takes a whole row

`(custodial ...)` takes every enemy between the piece and the next friend, however many there are. `(between (max 1) ...)` limits it to one.

Wrong: `(custodial (from (last To)) Orthogonal (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Friend (who at:(to)))))`

Right: `(custodial (from (last To)) Orthogonal (between (max 1) if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Friend (who at:(to)))))`

Tried in `custodial-without-limit.lud`.

### One piece should go, and the pile is gone

`(remove ...)` empties the place, also with count:1. To take a part of a pile, move it with `(fromTo ... count:1)`, for example to a hand.

Wrong: `(remove (last To) count:1)`

Right: `(fromTo (from (last To)) (to (handSite Mover)) count:1)`

Tried in `taking-a-whole-pile.lud`.

### Changing the owner changes nothing

`(take Control ...)` asks for one player. Enemy is not one, and the move disappears without a message. In a game for two write of:Next.

Wrong: `(take Control of:Enemy by:Mover at:(site))`

Right: `(take Control of:Next by:Mover at:(site))`

Tried in `taking-control.lud`.

## Places

### A hand that seems to be empty

On a board that is played on points, a rule about a place means a point. A hand is a cell, so its pieces have to be asked for with Cell.

Wrong: `(= 0 (count at:(handSite Mover)))`

Right: `(= 0 (count Cell at:(handSite Mover)))`

Tried in `hand-beside-points.lud`.

### The wrong piece in the hand

In `(place "Disc1" "Hand1" ...)` the number belongs to the hand, and the piece is found by its place in the equipment. With dice or another piece before it this is the wrong one, as in Ludii itself. Without numbers every player gets the own piece.

Wrong: `{ (place "Disc1" "Hand1" count:3) (place "Disc2" "Hand2" count:3) }`

Right: `{ (place "Disc" "Hand" count:3) }`

Tried in `hand-with-a-number.lud`.

### The first hole that is a store

`(mancalaBoard 2 6)` has a store at each end. They are places too: 0 is the store on the left, and the holes begin at 1. With store:None the holes begin at 0. The command describe shows the numbers.

Wrong: `(mancalaBoard 2 3)`

Right: `(mancalaBoard 2 3 store:None)`

Tried in `holes-and-stores.lud`.

### A way that does not exist is infinitely long

`(count Steps ...)` with a `(step ...)` gives Infinity if there is no way. It is 0 if the piece is already there. A test with -1 or 0 is always passed, and the forbidden wall is allowed.

Wrong: `(> (count Steps (step Orthogonal (to if:(is Empty (to)))) (where "King" Next) (sites Top)) 0)`

Right: `(!= Infinity (count Steps (step Orthogonal (to if:(is Empty (to)))) (where "King" Next) (sites Top)))`

Tried in `no-way-at-all.lud`.

## Effects

### An effect that needs what the one before it did

In `(and {...})` all effects are worked out before the first one happens. If one needs the result of another, use `(seq {...})`.

Wrong: `(and { (remove (sites Around (last To) Orthogonal)) (if (no Pieces Next) (addScore Mover 5)) })`

Right: `(seq { (remove (sites Around (last To) Orthogonal)) (if (no Pieces Next) (addScore Mover 5)) })`

Tried in `effects-that-do-not-see-each-other.lud`.

### The last move is forgotten in a sequence

Each effect in `(seq {...})` counts as a move of its own, so from the second one on `(last To)` is no longer the place where the piece went. Use `(and {...})` if the effects do not depend on each other, and remember the place in a variable if they do.

Wrong: `(seq { (addScore Mover 1) (set State at:(last To) 1) })`

Right: `(and { (addScore Mover 1) (set State at:(last To) 1) })`

Tried in `last-to-in-a-sequence.lud`.

### A mark that is put down before the piece arrives

`(apply ...)` happens before the piece moves, `(then ...)` of the move after it. What should be true of the piece at its new place, such as its state or that it is no longer secret, belongs into the `(then ...)` of the move. In `(do ... ifAfterwards:)` the condition sees what this `(then ...)` did.

Wrong: `(move Step (to if:(is Empty (to)) (apply (set State at:(to) 1))))`

Right: `(move Step (to if:(is Empty (to))) (then (set State at:(last To) 1)))`

Tried in `marks-before-the-move.lud`.

## Turns

### Whose turn it is after moving again

After `(moveAgain)` the next player is the one who has just moved, so Next means the mover. A rule about the goal of a side should name a region that belongs to it and not depend on whose turn comes.

Wrong: `(is In (last To) (sites Next "Home"))`

Right: `(is In (last To) (sites Mover "Goal"))`

Tried in `again-and-next.lud`.

## Endings

### A full board that hides the winner

The first ending that is true counts, and it is looked at after every move. A draw for a full board has to stand behind the wins, or a win with the last piece is lost.

Wrong: `{ (if (is Full) (result Mover Draw)) (if (is Line 2 Orthogonal) (result Mover Win)) }`

Right: `{ (if (is Line 2 Orthogonal) (result Mover Win)) (if (is Full) (result Mover Draw)) }`

Tried in `first-ending-counts.lud`.

### The first of three or more players who wins

With three or more players a win takes only the winner out, and the others play on for the next place. If a rulebook ends the game with the first win, let all others lose in that moment.

Wrong: `(forEach Player if:(is In (where "Pawn" Player) (sites Top)) (result Player Win))`

Right: `(forEach Player if:(and (> (count Pieces in:(sites Top)) 0) (= 0 (count Pieces Player in:(sites Top)))) (result Player Loss))`

Tried in `first-of-three-wins.lud`.

### A line that the move has made elsewhere

`(is Line ...)` looks for a row through the place where the last move ended, and of the piece that arrived there. A move that pushes, turns or drops other pieces can make a row elsewhere, also for the other player. Then ask for each player, at all pieces.

Wrong: `(if (is Line 3) (result Mover Win))`

Right: `(forEach Player if:(is Line 3 throughAny:(sites Occupied by:Player) Player) (result Player Win))`

Tried in `lines-of-others.lud`.

### A line of different pieces of one player

Without a player `(is Line ...)` wants a row of the same kind of piece as the one that has just moved. If all pieces of a player count, name the player.

Wrong: `(is Line 3)`

Right: `(is Line 3 Mover)`

Tried in `lines-of-several-kinds.lud`.

### A line that is too long

`(is Line 3)` is true for longer lines too. If a rulebook wants exactly three, write exact:True.

Wrong: `(is Line 3 Orthogonal)`

Right: `(is Line 3 Orthogonal exact:True)`

Tried in `longer-lines.lud`.

### A game that is over as soon as one side is stuck

A rulebook that ends the game when nobody can move means both players. `(no Moves Next)` is true when only one of them is stuck. Players without a move pass by themselves, so ask for `(all Passed)`.

Wrong: `(if (no Moves Next) (byScore))`

Right: `(if (all Passed) (byScore))`

Tried in `over-too-early.lud`.

### All enemies taken, and still no win

`(no Pieces ...)` and `(count Pieces ...)` look at the hands too. If pieces that wait in a hand do not save a player, name the board.

Wrong: `(no Pieces Next)`

Right: `(no Pieces Next in:(sites Board))`

Tried in `pieces-in-hands-count.lud`.

### The wrong player is asked whether he can move

An end rule is looked at after a move, and Mover is the player who has made it. The one who may be stuck is Next. `(no Moves Mover)` tells only whether the mover had no move when he moved.

Wrong: `(if (no Moves Mover) (result Mover Loss))`

Right: `(if (no Moves Next) (result Next Loss))`

Tried in `stuck-mover.lud`.

### A player who wins in the turn of another one

A turn can also bring the piece of another player to the goal, or give points to one. `(result Mover Win)` then rewards the one who moved. Ask for each player whether the condition is true.

Wrong: `(if (> (count Pieces in:(sites Top)) 0) (result Mover Win))`

Right: `(forEach Player if:(is In (where "Pawn" Player) (sites Top)) (result Player Win))`

Tried in `winner-who-did-not-move.lud`.
