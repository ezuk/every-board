# Which moves are allowed

Rules about lists of moves: put them together, repeat them for places, pieces or players, or leave only some of them.

- All of several kinds: `(or {...})`.
- Compulsory captures: `(priority {captures others})`. The first list that has any move is the only one.
- Largest capture: `(max Moves ...)` or `(max Captures ...)`.
- Not into check: `(do <moves> ifAfterwards:<condition>)`. The condition is asked after the move is made.
- Roll first: `(do (roll) next:<moves>)`.
- Depending on something: `(if <condition> <moves> <other moves>)`.
- Forced passing or free passing: a player without a move passes by itself. Add `(move Pass)` to allow it always.

## allCombinations

Gives: effect. Games: 4, such as board/space/territory/Rolit, board/space/line/Minefield, board/space/territory/Reversi.

Joins every move of one list with every move of another: each pair becomes one move that does both.

Form: `(allCombinations <listA> <listB> [(then ...)])`

- listA: moves. The first list.
- listB: moves. The second list.

Example, as consequence:

    (allCombinations (add (piece (id "Disc0") state:(mover)) (to (site))) (flip (between)) )

## and (effect)

Gives: effect. Games: 506 (9 only with an option), such as board/space/blocking/Orthokon, board/space/territory/Atari Go, math/graph/Dots and Boxes.

Several effects, all of which happen. As a choice of a player it is the same as (or ...): one of the moves in it.

Form 1: `(and <movesA> <movesB> [(then ...)])` Two effects.

- movesA: moves. The first effect.
- movesB: moves. The second effect.

Form 2: `(and {<list> ..} [(then ...)])` Any number of effects, in braces.

- list: list of moves. The effects.

Notes:

- All of them are worked out before any of them is done. When the second depends on what the first changes, use (seq {...}) or put the second into the (then ...) of the first.

Examples, as consequence:

    (and (remove (last To)) (addScore Mover 1))
    (and {(remove (last To)) (addScore Mover 1) (moveAgain)})

## append

Gives: effect. Games: 3, such as board/space/territory/Rolit, board/space/territory/Reversi, board/space/territory/MacBeth.

Makes one move out of a whole list of moves: the player has one choice, which does all of them.

Form: `(append <list> [(then ...)])`

- list: effect. The moves that become one.

Notes:

- Without it (forEach Site ... (remove (site))) as the play is a choice between the places. In (then ...) there is no need for it.

Example, as consequence:

    (append (custodial (between if:(is Enemy (state at:(between))) (apply (allCombinations (add (piece "Disc0" state:(mover)) (to (site))) (flip (between)) ) ) ) (to if:(is Friend (state at:(to)))) ) (then (and (set Score P1 (count Sites in:(sites State 1)) ) (set Score P2 (count Sites in:(sites State 2)) ) ) ) )

## avoidStoredState

Gives: effect. Games: 1, such as board/race/reach/Arimaa.

Leaves out the moves that lead back to the position that (remember State) stored, for games where a turn of several steps may not end where it began.

Form: `(avoidStoredState <moves> [(then ...)])`

- moves: moves. The moves to choose from.

Notes:

- A (then ...) inside it is never done, here as in Java.

Example, as consequence:

    (avoidStoredState (forEach Piece))

## do

Gives: effect. Games: 444 (5 only with an option), such as board/space/connection/Crossway, board/space/blocking/Bamboo, board/space/line/Tic-Tac-Die.

Does something first and then works out the choices, such as rolling dice before moving. Or it leaves out the moves after which a condition is not true, such as moves that leave the own king in check.

Form: `(do <prior> [next:<next>] [ifAfterwards:<ifAfterwards>] [(then ...)])`

- prior: moves. With next: what is done first. Otherwise: the moves to choose from.
- next: moves. The choices, worked out after the first part is done.
- ifAfterwards: condition. What has to be true after a move for the move to be allowed.

Notes:

- (do (roll) next:...) rolls at the start of every turn. When a turn can have several moves, roll only at its start: (if (not (is Mover (prev))) (do (roll) next:...) ...), which is the definition "RollEachNewTurnMove".
- With dice and no move that fits the roll, the player passes, and the roll is still shown.
- Without next: and without ifAfterwards: it has no moves at all.
- In ifAfterwards: the move is made, with the (then ...) that belongs to it, and (mover) is still the player who made it. A (then ...) of the (do ...) itself comes later: the condition does not see what it does.

Examples, as consequence:

    (do (roll) next:(forEach Piece))
    (do (forEach Piece) ifAfterwards:(not (is Threatened (id "King" Mover) in:(sites Occupied by:Mover component:"King"))))

## firstMoveOnTrack

Gives: effect. Games: 8, such as subgame/race/escape/MahbousehSubgame, board/race/escape/Fevga, board/race/reach/Chong (Sakhalin).

Goes along a track from its start and gives the moves of the first place that has any.

Form: `(firstMoveOnTrack [<trackName>] [<owner>] <moves> [(then ...)])`

- trackName: text. The track. Default: the first one of the board.
- owner: RoleType word. Whose track.
- moves: moves. The moves, with (site) for the place on the track.

Notes:

- Read (site) in the moves: (forEach Piece) by itself does not look at the place.
- A (then ...) inside it is never done, here as in Java.

Example, as consequence:

    (firstMoveOnTrack (forEach Piece))

## forEach Direction

Gives: effect. Games: 22, such as board/war/replacement/checkmate/xiangqi/MiniXiangqi, board/war/replacement/checkmate/chaturanga/Shatranj ar-Rumiya, board/war/replacement/eliminate/target/Cannon.

Goes in each direction from a place, step by step, and gives moves for the places that are reached. It is for pieces whose way depends on what stands on it, such as the horse of Xiangqi.

Form: `(forEach Direction [<from>] [<directions>] [<between>] <to> | <moves> [(then ...)])`

- from: (from ...). Where it starts. Default: (from (from)).
- directions: directions. The directions of the move. Default: Adjacent.
- between: (between ...). How far it goes, and what has to be on the way. Default: (exact 1).
- to: (to ...). The places that count, with (to) for the place, and in its apply part the moves from there.
- moves: moves. The moves for each place, instead of a to part.

Example, as consequence:

    (forEach Direction (from (to)) (directions {FR FL}) (to if:(or (is In (to) (sites Empty)) (is Enemy (who at:(to)))) (apply (fromTo (from) (to if:(or (is Empty (to)) (is Enemy (who at:(to)))) (apply (remove (to))) ) ) ) ) )

## forEach Group

Gives: effect. Games: 19 (2 only with an option), such as board/space/group/Elea, experimental/Hexifact, board/space/territory/Lifeline.

The moves for each group of connected pieces, with (sites) for the places of the group.

Form: `(forEach Group [<type>] [<directions>] [if:<if>] <moves> [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- if: condition. Which pieces belong to groups, with (to) for the place. Default: the pieces of the player to move.
- moves: moves. The moves.

Example, as consequence:

    (forEach Group Orthogonal (addScore Mover (count Sites in:(sites))))

## forEach Piece

Gives: effect. Games: 744, such as board/space/blocking/T'uk T'uk, board/space/line/Queen's Four, board/race/fill/O-Pat-Kono.

The moves of all pieces of a player: those written in the equipment with each kind of piece, or the ones given here. This is the play of most games in which pieces move.

Form: `(forEach Piece [on:<on>] [<item> | {<items> ..}] [container:<container> | <containerName>] [<specificMoves>] [<player> | <role>] [top:<top>] [(then ...)])`

- on: Vertex | Edge | Cell. Default: both, which only matters on boards with pieces on several kinds of place.
- item: text. Only pieces with this name, without the number of the player.
- items: list of texts. Only pieces with these names.
- container: number. Where the pieces are, as a number. Default: 0, the board.
- containerName: text. Where the pieces are, by name, such as "Hand".
- specificMoves: moves. The moves for each piece, with (from) for its place, instead of those of the equipment.
- player: (player ...). Whose pieces.
- role: RoleType word. Whose pieces, as a word. Default: Mover.
- top: condition. True to move only pieces that are on top of a stack. Default: False.

Notes:

- Only pieces on the board move. Pieces in a hand need (move (from (handSite Mover)) ...) beside it, joined with (or ...).
- A piece without moves in the equipment gives none.

Examples, as consequence:

    (forEach Piece)
    (forEach Piece "Disc")
    (forEach Piece (move Step (to if:(is Empty (to)))))

## forEach Player (effect)

Gives: effect. Games: 10, such as board/space/territory/Rolit, experimental/SnipSnip, board/war/replacement/checkmate/chess/Quick Chess.

The moves for each player in turn, with (player) for the number of the player.

Form: `(forEach Player <moves> [(then ...)])`

- moves: moves. The moves.

Notes:

- A (then ...) at its end is never done, here as in Java. One inside the moves is.

Example, as consequence:

    (forEach Player (addScore (player (player)) 1))

## forEach Site (effect)

Gives: effect. Games: 239 (6 only with an option), such as board/space/territory/BlooGo, board/space/blocking/Orthokon, math/nim/Chomp.

The moves for each place of a set, with (site) for the place.

Form: `(forEach Site <regionFn> <generator> [noMoveYet:<noMoveYet>] [(then ...)])`

- regionFn: sites. The places.
- generator: moves. The moves for each place.
- noMoveYet: moves. The moves if there are none for any place.

Notes:

- (to) is the place as well.
- (site) also stands for the place inside rules of its own such as (forEach Site ...) in it. Keep an outer place in (var) or use (from) or (to) of the outer rule.

Example, as consequence:

    (forEach Site (sites Around (last To)) (if (is Enemy (who at:(site))) (remove (site))))

## forEach Team (effect)

Gives: effect. Games: 1 (1 only with an option).

The moves for each team, with (team) for the numbers of its players.

Form: `(forEach Team <moves> [(then ...)])`

- moves: moves. The moves.

Example, as consequence:

    (forEach Team (forEach (team) (set Hidden What at:(site) to:Player)))

## forEach Value (effect)

Gives: effect. Games: 51 (3 only with an option), such as board/sow/other/Okwe (Achalla), board/sow/two_rows/Ti, experimental/Faraday.

The moves for each number of a range or list, with (value) for the number.

Form 1: `(forEach Value <values> <generator> [(then ...)])` For the numbers of a list.

- values: list of numbers. The numbers.
- generator: moves. The moves for each number.

Form 2: `(forEach Value min:<min> max:<max> <generator> [(then ...)])` For all numbers from the first to the last.

- min: number. The first number.
- max: number. The last number.
- generator: moves. The moves for each number.

Examples, as consequence:

    (forEach Value min:1 max:3 (add (piece "Dot0") (to (+ (last To) (value)))))
    (forEach Value (values Remembered) (addScore Mover (value)))

## forEach, over players (effect)

Gives: effect. Games: 2 (1 only with an option), such as experimental/Windflowers.

Does something for each player of a list, with (player) for the player.

Form: `(forEach <players> <moves> [(then ...)])`

- players: list of numbers. The players.
- moves: moves. What is done.

Example, as consequence:

    (forEach (players Ally of:(next)) (addScore (player (player)) 1))

## if (effect)

Gives: effect. Games: 915 (7 only with an option), such as board/space/blocking/Snailtrail, board/space/connection/Master Y, board/space/line/Connect6.

One list of moves if a condition is true, and another or none if it is not.

Form: `(if <cond> <list> [<elseList>] [(then ...)])`

- cond: condition. The condition.
- list: moves. The moves if it is true.
- elseList: moves. The moves if it is not. Default: none.

Notes:

- For more than two cases put another (if ...) in the last place.

Examples, as consequence:

    (if (is Mover P1) (moveAgain))
    (if (is Line 3) (moveAgain) (remove (last To)))

## max Captures

Gives: effect. Games: 1, such as board/war/replacement/eliminate/all/Triad.

Leaves only the moves that capture the most pieces. If none captures, all of them stay.

Form: `(max Captures [withValue:<withValue>] <moves> [(then ...)])`

- withValue: condition. True to count the values of the captured pieces instead of their number. Default: False.
- moves: moves. The moves to choose from.

Notes:

- It looks at one move at a time. For the longest row of jumps in a turn use (max Moves ...).
- A (then ...) inside it is never done, here as in Java. Put it into the moves.

Example, as consequence:

    (max Captures (forEach Piece))

## max Distance

Gives: effect. Games: 6, such as board/race/escape/Ssang-Ryouk, board/race/escape/Nard, board/race/escape/Fevga.

Leaves only the moves that let the player use up the most of the dice in this turn, as in Backgammon.

Form: `(max Distance [<trackName>] [<owner>] <moves> [(then ...)])`

- trackName: text. The track along which the way is measured. Default: the first one of the board.
- owner: RoleType word. Whose track.
- moves: moves. The moves to choose from.

Notes:

- The board needs a track.
- A (then ...) inside it is never done, here as in Java. Put it into the moves.

Example, as consequence:

    (max Distance (forEach Piece))

## max Moves

Gives: effect. Games: 21, such as board/war/leaping/orthogonal/Jumping Beans, board/race/escape/Buffa de Baldrac, board/race/reach/Gauntlet.

Leaves only the moves that lead to the longest turn: when a player has to take the longest row of jumps, as in International Draughts.

Form: `(max Moves [withValue:<withValue>] <moves> [(then ...)])`

- withValue: condition. True to count the values of the captured pieces instead of the number of moves. Default: False.
- moves: moves. The moves to choose from.

Notes:

- It plays every turn through to its end, so it is slow when turns can be long.
- A (then ...) inside it is never done, here as in Java. Put it into the moves.

Example, as consequence:

    (max Moves (forEach Piece))

## or (effect)

Gives: effect. Games: 721 (5 only with an option), such as board/space/blocking/Cram, board/space/group/Groups, board/space/line/Sujjua.

Several lists of moves, all of which the player can choose from. In (then ...) it is the same as (and ...): everything happens.

Form 1: `(or <movesA> <movesB> [(then ...)])` Two lists.

- movesA: moves. The first list.
- movesB: moves. The second list.

Form 2: `(or {<list> ..} [(then ...)])` Any number of lists, in braces.

- list: list of moves. The lists.

Notes:

- As the play of a game write (or ...) with (move ...), for example (or (forEach Piece) (move Pass)).

Examples, as moves:

    (or (move Add (to (sites Empty))) (forEach Piece))
    (or {(move Add (to (sites Empty))) (forEach Piece) (move Pass)})

## priority

Gives: effect. Games: 103 (7 only with an option), such as experimental/Breakback, board/space/group/Bounce, board/space/blocking/Forge.

The moves of the first list that has any: the way to make captures compulsory.

Form 1: `(priority {<list> ..} [(then ...)])` Any number of lists, in braces.

- list: list of moves. The lists, the most important first.

Form 2: `(priority <list1> <list2> [(then ...)])` Two lists.

- list1: moves. The first list.
- list2: moves. The list that counts when the first is empty.

Examples, as consequence:

    (priority (forEach Piece (move Step (to if:(is Enemy (who at:(to))) (apply (remove (to)))))) (forEach Piece (move Step (to if:(is Empty (to))))))
    (priority {(forEach Piece "Rook") (forEach Piece "Knight") (move Pass)})

## seq

Gives: effect. Games: 8, such as board/space/line/Boop, board/war/leaping/orthogonal/Chameleons, experimental/The SmallHolder.

Effects that happen one after the other, where each sees what the ones before it changed.

Form: `(seq {<moves> ..})`

- moves: list of moves. The effects in order.

Notes:

- It takes no (then ...).
- Each effect counts as a move of its own, so from the second one on (last To) and (last From) are no longer those of the player's move. Use (and {...}) if the effects do not need each other, or remember the place with (set Var ...) first.

Example, as consequence:

    (seq {(remove 1) (remove 2)})

## while

Gives: effect. Games: 7, such as board/space/group/Yoin, board/space/pattern/Upper Hand, experimental/Hordes Realm.

Does something again and again while a condition is true.

Form: `(while <condition> <moves> [(then ...)])`

- condition: condition. The condition. It is asked before each round.
- moves: moves. What is done.

Notes:

- The moves have to change what the condition asks about. After 10,000 rounds the game stops with an error.

Example, as consequence:

    (while (!= 100 (score P1)) (addScore P1 1))

## random

Gives: moves. Not in this version: a file that uses it is refused.

Moves chosen by chance.

Form 1: `(random {<probas> ..} {<moves> ..})` For making probabilities on different set of moves to return.

- probas: list of decimal numbers. The weight of each list.
- moves: list of moves. The moves.

Form 2: `(random <moves> num:<num>)` For returning a specific number of random selected moves in a set of moves.

- moves: moves. The moves.
- num: number. How many moves are drawn.

Notes:

- To let chance decide in this version, roll dice, use (sites Random ...) for a place or (value Random (range ...)) for a number.

Not in this version, as moves:

    (random {0.01 0.99} {(forEach Piece) (move Pass)})
    (random (forEach Piece) num:2)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
