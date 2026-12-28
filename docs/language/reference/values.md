# Numbers: places, players and what is remembered

Numbers that name a place, a player or a piece, and numbers that the game remembers.

Which place a rule is at depends on where it stands. `(from)`, `(between)` and `(to)`: the move that is being worked out. `(site)`: the place of `(forEach Site ...)`, `(forEach <sites> if:...)`, `(all Sites ...)`. `(player)`: the player of `(forEach Player ...)`. `(value)`: the number of `(forEach Value ...)`. `(level)`: the level of `(forEach Level ...)`. `(last To)`: the end of the last move. Outside of their rule they are -1 or left over from another, so do not use them there.

What a game has to remember: `(state at:...)` and `(value Piece at:...)` on a piece, `(value Player ...)` and `(score ...)` for a player, `(var "Name")` and `(values Remembered "Name")` for all.

## ahead

Gives: number. Games: 101 (4 only with an option), such as board/space/line/Bravalath, board/hunt/Juroku Musashi, board/war/replacement/eliminate/all/Fission.

The place some steps away from a place in a direction. If there is none, it is the place itself.

Form: `(ahead [<type>] <site> [steps:<steps>] [<directions>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- site: number. The place to start from.
- steps: number. How many steps. Default: 1.
- directions: directions. The direction. The first one that fits counts. Default: Forward.

Examples, as number:

    (ahead (centrePoint) E)
    (ahead (last To) steps:3 N)

## amount

Gives: number. Games: 2, such as math/hand/Morra, board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos.

The amount that belongs to a player: money, or the last bet.

Form: `(amount <role> | <player>)`

- role: RoleType word. The player, as a word.
- player: (player ...). The player.

Example, as number:

    (amount Mover)

## arrayValue

Gives: number. Games: 10, such as puzzle/planning/Spalone, board/space/group/Speedo, experimental/Veloop (Hex).

One number of a list, by its position.

Form: `(arrayValue <array> index:<index>)`

- array: list of numbers. The list.
- index: number. The position, counted from 0. Outside the list the answer is -1.

Example, as number:

    (arrayValue (results from:(last To) to:(sites Empty) (who at:(to))) index:(value))

## between (number)

Gives: number. Games: 351 (2 only with an option), such as experimental/HopThrough, board/space/group/Groups, board/space/line/Pentalath.

The place in between that is being looked at: the place that a slide passes, a hop jumps over or a line captures, and in the apply part of (between ...) each place in turn.

Form: `(between)`

Example, as number:

    (between)

## centrePoint

Gives: number. Games: 95 (3 only with an option), such as board/space/line/Shisima, board/space/blocking/Slimetrail, board/race/reach/Center.

The place in the centre of the board. On a board with several of them it is the first one: (sites Centre) has all.

Form: `(centrePoint [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as number:

    (centrePoint)

## column

Gives: number. Games: 49 (2 only with an option), such as math/nim/Chomp, board/space/connection/Gale, board/space/line/Trianon.

The number of the column that a place is in, counted from 0. For -1 it is -1.

Form: `(column [<type>] of:<of>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- of: number. The place.

Example, as number:

    (column of:(to))

## coord

Gives: number. Games: 29 (1 only with an option), such as board/space/line/Neutreeko, board/war/leaping/lines/Challis Ghutia (Titagarh), board/space/blocking/Co Chan Cho.

The place with a name such as "A1", or in a row and column.

Form 1: `(coord [<type>] <coordinate>)` By name. Letters are the columns and numbers the rows, counted from 1.

- type: Vertex | Edge | Cell. Default: that of the board.
- coordinate: text. The name of the place.

Form 2: `(coord [<type>] row:<row> column:<column>)` By row and column.

- type: Vertex | Edge | Cell. Default: that of the board.
- row: number. The row, counted from 0.
- column: number. The column, counted from 0.

Notes:

- Without a place there the answer is -1.

Examples, as number:

    (coord "A1")
    (coord row:1 column:5)

## cost

Gives: number. Games: 4, such as experimental/graph_theory/Ciri Amber, experimental/graph_theory/Onek Rong, experimental/graph_theory/OddEvenTree.

The cost of a place, or the sum of the costs of several, as (set Cost ...) set them.

Form: `(cost [<type>] [at:<at> | in:<in>])`

- type: Vertex | Edge | Cell. Default: Cell.
- at: number. The place.
- in: sites. The places.

Example, as number:

    (cost at:(to))

## counter

Gives: number. Games: 66 (5 only with an option), such as puzzle/planning/Buttons And Lights, math/Iterated Prisoners Dilemma, board/space/blocking/Susan.

A number that goes up by one with every move, until (set Counter ...) sets it to another value. It counts how long ago something happened, such as the last capture.

Form: `(counter)`

Notes:

- In the end rules it is one less than the number of moves since (set Counter): (= (counter) 49) is true after 50 of them. Without any (set Counter) it is -1 after the first move, 0 after the second, and so on.
- It is not there to hold a number of the game: for that use (set Var ...) and (var ...).

Example, as number:

    (counter)

## edge

Gives: number. Games: 1, such as puzzle/planning/Morpion Solitaire.

The edge between two points, or the edge that a move is about.

Form 1: `(edge <vA> <vB>)` The edge between two points, or -1.

- vA: number. One end of the edge.
- vB: number. The other end.

Form 2: `(edge)` The edge of the move that is worked out.

Examples, as number:

    (edge (from) (to))
    (edge)

## from (number)

Gives: number. Games: 654 (7 only with an option), such as puzzle/deduction/Futoshiki, board/space/blocking/Bamboo, board/space/line/Neutreeko.

The place where the move starts that is being worked out: in the moves of a piece, the place of the piece.

Form: `(from [at:<at>])`

- at: StartOfTurn | EndOfTurn. StartOfTurn for the place where the piece was at the start of the turn.

Notes:

- After the move, in (then ...) and the end rules, write (last From).

Example, as number:

    (from)

## handSite

Gives: number. Games: 406 (5 only with an option), such as board/space/line/Selbia, board/space/connection/Chameleon, board/space/group/Odd.

The place of a hand, which is how rules name a hand: (handSite Mover).

Form: `(handSite <indexPlayer> | <role> [<site>])`

- indexPlayer: number. Whose hand, as a number.
- role: RoleType word. Whose hand.
- site: number. Which place of the hand, counted from 0. Default: 0.

Notes:

- In a hand with one place, all pieces of one kind lie on it as a pile. A hand for several kinds of piece needs as many places: (hand Each size:3).
- (handSite P1) is -1 if the player has no hand.
- On a board that is played on points or lines, such as (board ... use:Vertex) or a mancala board, write (count Cell at:(handSite P1)) and (who Cell at:(handSite P1)). Without Cell they are 0.

Examples, as number:

    (handSite Mover)
    (handSite P2 1)

## id (number)

Gives: number. Games: 338 (7 only with an option), such as board/space/blocking/Un, board/space/line/Tic-Tac-Die, board/space/territory/Inkblots.

The number of a piece or a player, for rules that compare numbers: (= (what at:(to)) (id "King" Next)).

Form 1: `(id <name>)` A piece by its full name, with the number of the player: "Pawn1".

- name: text. The name of the piece.

Form 2: `(id [<name>] <who>)` A piece by its name and player, or a player.

- name: text. The name of the piece.
- who: RoleType word. The player.

Notes:

- With a player, the first piece counts whose name contains the text: "King" finds "KingRook1" too, if that comes first.

Examples, as number:

    (id "Pawn1")
    (id "Pawn" Mover)
    (id P1)

## last From

Gives: number. Games: 194 (5 only with an option), such as board/space/blocking/Snailtrail, board/space/territory/Paintbucket, puzzle/planning/Knight's Tour.

The place where the last move started.

Form: `(last From [afterConsequence:<afterConsequence>])`

- afterConsequence: condition. True for the last thing that was moved in the (then ...) of the move. Default: False.

Notes:

- After a move that only adds a piece it is the place of the piece. At the start of the game it is -1.

Example, as number:

    (last From)

## last To

Gives: number. Games: 699 (9 only with an option), such as board/space/line/Spline, board/space/connection/Tabu Y, experimental/Havabu.

The place where the last move ended. It is the usual way to speak about the move in (then ...) and in the end rules.

Form: `(last To [afterConsequence:<afterConsequence>])`

- afterConsequence: condition. True for the last thing that was moved in the (then ...) of the move. Default: False.

Notes:

- In the conditions of a move that is being worked out use (to). There (last To) is still about the move before.
- After a pass or at the start of the game it is -1.

Example, as number:

    (last To)

## layer

Gives: number. Games: 12, such as board/space/line/Spline, board/race/reach/Pylos, puzzle/planning/Spalone.

The layer of a place on a board of several layers, counted from 0 at the bottom.

Form: `(layer of:<of> [<type>])`

- of: number. The place.
- type: Vertex | Edge | Cell. Default: that of the board.

Example, as number:

    (layer of:(to))

## mapEntry

Gives: number. Games: 280, such as board/sow/two_rows/Waurie, board/race/fill/Bajr, board/race/reach/Gyan Chaupar.

The number that belongs to another in a map of the equipment, such as the store that belongs to a player.

Form: `(mapEntry [<name>] <key> | <keyRole>)`

- name: text. The map. Default: all maps, in order.
- key: number. The number to look up.
- keyRole: RoleType word. The player to look up.

Notes:

- If the maps do not have the number, the answer is the number itself.

Examples, as number:

    (mapEntry (last To))
    (mapEntry "Entry" Mover)

## mover

Gives: number. Games: 355 (3 only with an option), such as board/space/blocking/Domineering, board/space/line/Shisima, board/space/connection/Crossway.

The number of the player to move. In (then ...) and in the end rules it is still the player who just moved.

Form: `(mover)`

Example, as number:

    (mover)

## next

Gives: number. Games: 64 (3 only with an option), such as board/space/connection/Crossway, board/space/blocking/L Game, math/graph/CoDi.

The number of the player who moves next. After (moveAgain) it is the same player.

Form: `(next)`

Example, as number:

    (next)

## phase (number)

Gives: number. Games: 4, such as board/war/replacement/eliminate/all/Triad, experimental/Rascals, board/war/custodial/Bizingo.

The colour of a place, as a number: on a square board with one step of colour like a chess board, 0 and 1. Neighbours have different numbers.

Form: `(phase [<type>] of:<of>)`

- type: Vertex | Edge | Cell. Type of graph element. Default: that of the board.
- of: number. The place.

Notes:

- This is not the phase of the game, which is written (phase "Name" ...) in the rules.

Example, as number:

    (phase of:(last To))

## player (number)

Gives: number. Games: 9 (1 only with an option), such as board/space/territory/Rolit, board/race/escape/Nama, experimental/SnipSnip.

The player that a (forEach Player ...) or (forEach (players ...) ...) is at, as a number.

Form: `(player)`

Example, as number:

    (player)

## pot

Gives: number. Games: 2, such as math/hand/Morra, board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos.

The amount in the pot, which (set Pot ...) sets.

Form: `(pot)`

Example, as number:

    (pot)

## prev

Gives: number. Games: 7, such as math/nim/Fibonacci Nim, board/space/group/Catchup, board/war/replacement/eliminate/all/Sig (El Oued Capture).

The number of the player who made the last move.

Form: `(prev [<type>])`

- type: Mover | MoverLastTurn. MoverLastTurn: the last other player who moved, also when a player has several moves in a turn. Default: Mover.

Example, as number:

    (prev)

## regionSite

Gives: number. Games: 26 (2 only with an option), such as board/war/replacement/checkmate/chaturanga/Persian Chess with a Queen, board/war/leaping/lines/Dablot Prejjesne, experimental/Allemande.

One place of a set, by its position when the places are in the order of their numbers.

Form: `(regionSite <region> index:<index>)`

- region: sites. The places.
- index: number. The position, counted from 0. Outside the set the answer is -1.

Example, as number:

    (regionSite (sites Empty) index:(value))

## row

Gives: number. Games: 30 (3 only with an option), such as math/nim/Chomp, board/space/connection/Gale, board/hunt/Koti Keliya.

The number of the row that a place is in, counted from 0 at the bottom. For -1 it is -1.

Form: `(row [<type>] of:<of>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- of: number. The place.

Example, as number:

    (row of:(to))

## score (number)

Gives: number. Games: 92 (1 only with an option), such as board/race/escape/Julbahar, board/space/territory/BlooGo, math/graph/Dots and Boxes.

The score of a player.

Form: `(score <player> | <role>)`

- player: (player ...). The player.
- role: RoleType word. The player, as a word.

Notes:

- The rules have to change it with (addScore ...) or (set Score ...). Pieces are not counted by themselves.

Example, as number:

    (score Mover)

## site

Gives: number. Games: 546 (5 only with an option), such as board/space/line/Connect Four, board/space/blocking/First Attack, board/space/territory/BlooGo.

The place that a rule for each place is at: (forEach Site ...), (sites ... if:...), (all Sites ...).

Form: `(site)`

Example, as number:

    (site)

## state

Gives: number. Games: 191 (3 only with an option), such as puzzle/planning/Buttons And Lights, board/space/line/Notakto, experimental/Greater Even Loss.

The state of the piece on a place: a number that a rule can change, such as whether a king has moved.

Form: `(state [<type>] at:<at> [level:<level>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.

Notes:

- A new piece has state 0 unless its rule says state:. A (set State at:...) changes it, and it moves along with the piece.

Example, as number:

    (state at:(last To))

## to (number)

Gives: number. Games: 1051 (4 only with an option), such as board/space/blocking/Tugul Shodra, board/space/connection/Tabu Y, board/space/line/Shisima.

The place where the move ends that is being worked out.

Form: `(to)`

Notes:

- After the move, in (then ...) and the end rules, write (last To).

Example, as number:

    (to)

## track (number)

Gives: number. No game uses it.

The track that a rule for each track is at. Only (forEach Track ...) in the end rules sets it.

Form: `(track)`

Example, as number:

    (track)

## trackSite EndSite

Gives: number. Games: 2, such as board/race/reach/Gyan Chaupar, board/war/replacement/eliminate/all/Mapuche Game.

The last place of a track.

Form: `(trackSite EndSite [<player> | <role>] [<name>])`

- player: (player ...). Whose track.
- role: RoleType word. Whose track, as a word.
- name: text. The track, by name. Default: the first one that fits.

Example, as number:

    (trackSite EndSite)

## trackSite FirstSite

Gives: number. Games: 37, such as board/sow/four_rows/Quendo, board/sow/two_rows/Papan Dakon, board/sow/three_rows/Rab'e.

The first place of a track that passes a condition.

Form: `(trackSite FirstSite [<player> | <role>] [<name>] [from:<from>] [if:<if>])`

- player: (player ...). Whose track.
- role: RoleType word. Whose track, as a word.
- name: text. The track, by name. Default: the first one that fits.
- from: number. Where to begin to look. Default: the start of the track.
- if: condition. The condition, with (to) for the place. Default: True.

Notes:

- The answer is -1 if no place fits.

Examples, as number:

    (trackSite FirstSite)
    (trackSite FirstSite Mover if:(is Empty (to)))

## trackSite Move

Gives: number. Games: 242 (2 only with an option), such as board/race/escape/Had, board/race/fill/Lelac, board/sow/other/Sowing.

The place that lies some steps further on a track, for a piece that moves by dice.

Form: `(trackSite Move [from:<from>] [<role> | <player> | <name>] steps:<steps>)`

- from: number. Where the piece is. Default: (from).
- role: RoleType word. Whose track. Default: Mover.
- player: (player ...). Whose track, as a number.
- name: text. The track, by name.
- steps: number. How many steps.

Notes:

- It is Off (-1) beyond the end of a track without loop:True. "IsOffBoard" and "IsNotOffBoard" ask for that.
- The definition "NextSiteOnTrack" is the usual short form.

Examples, as number:

    (trackSite Move steps:(pips))
    (trackSite Move from:(last To) steps:2)

## value

Gives: number. Games: 55 (3 only with an option), such as board/sow/other/Okwe (Achalla), board/sow/two_rows/Ti, experimental/Faraday.

The number that (forEach Value ...) is at, or the values of (results ...).

Form: `(value)`

Example, as number:

    (value)

## value MoveLimit

Gives: number. Games: 8 (7 only with an option), such as board/hunt/Ludus Coriovalli.

The number of moves after which the game stops by itself as a draw.

Form: `(value MoveLimit)`

Example, as number:

    (value MoveLimit)

## value Pending

Gives: number. Games: 42, such as puzzle/planning/Chuka, board/race/reach/The Pawn Game, board/sow/two_rows/Pachgarhwa.

The number that the move before left with (set Pending ...), or 0 if there is none or several.

Form: `(value Pending)`

Example, as number:

    (value Pending)

## value Piece

Gives: number. Games: 33, such as experimental/Ecosys, board/space/territory/Chucka, board/space/line/Quarto.

The value of the piece on a place.

Form: `(value Piece [<type>] at:<at> [level:<level>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.

Notes:

- This is the value that a piece got when it was placed, with value: or (set Value at:...). It is not the value: written in (piece ...), which is not a number that rules can see here.

Example, as number:

    (value Piece at:(to))

## value Player

Gives: number. Games: 88 (3 only with an option), such as experimental/Greater Even Loss, board/space/line/Shiva, board/war/replacement/eliminate/all/Awangdu.

A number that belongs to a player, which (set Value P1 ...) sets.

Form: `(value Player <indexPlayer> | <role>)`

- indexPlayer: number. The player, as a number.
- role: RoleType word. The player, as a word.

Example, as number:

    (value Player (who at:(to)))

## value Random

Gives: number. Games: 16, such as puzzle/planning/Lights Out, math/Aksadyuta, board/race/reach/BreakBeer.

A random number from a range, the ends included.

Form: `(value Random <range>)`

- range: range. The numbers to draw from.

Notes:

- Every time it is worked out it is another number. Keep it with (set Var ...) if it is needed twice.

Example, as number:

    (value Random (range 3 5))

## value TurnLimit

Gives: number. Games: 8 (7 only with an option), such as board/hunt/Ludus Coriovalli.

The number of turns after which the game stops by itself as a draw.

Form: `(value TurnLimit)`

Example, as number:

    (value TurnLimit)

## var

Gives: number. Games: 215 (1 only with an option), such as board/space/group/Manalath, math/Iterated Prisoners Dilemma, experimental/Unlace.

A number that (set Var ...) stored.

Form: `(var [<key>])`

- key: text. Its name. Default: the one without a name.

Example, as number:

    (var "current")

## what

Gives: number. Games: 220 (2 only with an option), such as board/space/line/Shisima, puzzle/deduction/Sudoku Mine, puzzle/planning/Tower of Hanoi.

The number of the piece on a place, or 0 if it is empty. Compare it with (id "Name" Player).

Form: `(what [<type>] at:<at> [level:<level>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: 0, the bottom one.

Notes:

- In a game of stacks it is about the bottom piece unless level: is given, while (who at:...) is about the top one. For the top piece write level:(topLevel at:...).

Example, as number:

    (what at:(last To))

## where

Gives: number. Games: 105 (2 only with an option), such as board/hunt/Wolf and Sheep, board/race/reach/King's Valley, board/space/blocking/Ratio.

The place of a piece, or -1 if it is not there: for a piece of which there is one, such as a king.

Form 1: `(where <namePiece> <indexPlayer> | <role> [state:<state>] [<type>])` By name and player.

- namePiece: text. The name, without the number of the player. A name that contains it is enough.
- indexPlayer: number. Whose piece, as a number.
- role: RoleType word. Whose piece.
- state: number. Only a piece in this state counts.
- type: Vertex | Edge | Cell. Default: that of the board.

Form 2: `(where <what> [<type>])` By number.

- what: number. The number of the piece.
- type: Vertex | Edge | Cell. Default: that of the board.

Notes:

- Only the board is searched. A piece in a hand is not found, and the answer is -1.

Examples, as number:

    (where "King" Mover)
    (where (id "King1"))

## who

Gives: number. Games: 668 (8 only with an option), such as board/war/replacement/stalemate/Clobber, board/war/replacement/eliminate/target/Capture the Queen, board/space/blocking/Bamboo.

The number of the player whose piece is on a place, or 0 for an empty place or a neutral piece.

Form: `(who [<type>] at:<at> [level:<level>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.

Notes:

- The usual question is (is Enemy (who at:(to))).
- For a hand beside a board that is played on points or lines write (who Cell at:(handSite P1)). Without Cell it is 0.

Example, as number:

    (who at:(last To))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
