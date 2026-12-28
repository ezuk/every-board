# Directions

Directions are words. Some belong to the board (`N`, `Orthogonal`, `Diagonal`, `Adjacent`), some to the piece (`Forward`, `FL`), which need a player or piece that faces somewhere: `(players {(player N) (player S)})`.

On a square board of cells `Adjacent` is all eight neighbours, `Orthogonal` the four across a side and `Diagonal` the four at the corners. Most rules take `Adjacent` if nothing is written, so moves and lines include the diagonals unless you say otherwise.

On a square board played on points, `(board (square 9) use:Vertex)`, `Adjacent` is only the points that a line leads to, which is four of them. There `(is Line 5)` does not count a diagonal row, and `(move Step ...)` and `(move Slide ...)` go along the lines. Write `All` for all eight: `(is Line 5 All)`. With `(square 9 diagonals:Alternating)` and on boards with a `(wedge ...)` the slanting lines that are drawn count as lines, so leave the direction out there: `All` also goes to points that no line leads to. The line of `describe` that begins with "Orthogonal is" shows what counts.

On hexagons `N`, `NE` and the like are not what they seem: `(hex 5)` has the neighbours `E`, `W`, `NNE`, `NNW`, `SSE` and `SSW`. See AbsoluteDirection below.

One word stands alone, `(move Step Forward ...)`. Several of the piece need `(directions {Forward Backward})`.

## difference (directions)

Gives: directions. Games: 15, such as board/war/leaping/lines/Crand, board/hunt/Bagh Bandi, board/race/reach/Murus Gallicus.

Some directions without others.

Form: `(difference <directions> <directionsToRemove>)`

- directions: directions. The directions.
- directionsToRemove: directions. The directions to leave out.

Example, as directions:

    (difference Orthogonal N)

## directions

Gives: directions. Games: 222 (1 only with an option), such as board/space/blocking/Migration, board/space/line/Roll-Ing to Four, board/hunt/Wolf and Sheep.

Directions by name. A single name can be written without it: (move Step Orthogonal ...). It is needed for a list of names such as {FR FL}, for more arguments and for the direction between two places.

Form 1: `(directions [<absoluteDirection> | {<absoluteDirections> ..}])` Directions of the board, whatever way the piece looks.

- absoluteDirection: AbsoluteDirection word. The direction.
- absoluteDirections: list of AbsoluteDirection words. Several directions.

Form 2: `(directions [<relativeDirection> | {<relativeDirections> ..}] [of:<of>] [bySite:<bySite>])` Directions as the piece sees them, which depend on the way that it or its player faces.

- relativeDirection: RelativeDirection word. The direction. Default: Forward.
- relativeDirections: list of RelativeDirection words. Several directions.
- of: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. Which directions count at all. Default: Adjacent.
- bySite: true or false. True to use only the directions that the place has. Default: False.

Form 3: `(directions <type> from:<from> to:<to>)` The direction from one place to another, if they are in line.

- type: Vertex | Edge | Cell.
- from: number. The place where the direction starts.
- to: number. The place that lies in that direction.

Examples, as directions:

    (directions {N S})
    (directions {FR FL})
    (directions Cell from:(last From) to:(last To))

## directions Random

Gives: directions. No game uses it.

Directions drawn at random from others.

Form: `(directions Random <directions> num:<num>)`

- directions: directions. The directions to draw from.
- num: number. How many.

Example, as directions:

    (directions Random Orthogonal num:2)

## if (directions)

Gives: directions. Games: 28, such as board/hunt/El Perro, board/war/replacement/checkmate/chess/Mini Hexchess, board/war/leaping/lines/Fetach.

Some directions or others, depending on a condition.

Form: `(if <condition> <directionsOk> <directionsNotOk>)`

- condition: condition. The condition.
- directionsOk: directions. The directions if it is true.
- directionsNotOk: directions. The directions if it is not.

Example, as directions:

    (if (is Mover P1) Orthogonal Diagonal)

## union (directions)

Gives: directions. Games: 2, such as board/war/replacement/checkmate/xiangqi/Xiang Hex, board/war/replacement/checkmate/chess/Nodal Chess.

Two sets of directions together.

Form: `(union <directions> <directionsToRemove>)`

- directions: directions. The first set.
- directionsToRemove: directions. The second set.

Example, as directions:

    (union Orthogonal Diagonal)

## AbsoluteDirection

Directions on the board, whatever way a piece faces.
Taken by is Line, directions, rotations, count SizeBiggestLine, size Territory, expand, sites Around, move Shoot, attract, custodial, intervene, shoot.

- A single direction gives nothing, without a message, where the board does not have it. On a square board there are N, E, S, W and NE, SE, SW, NW.
- On (hex 5) the six neighbours of a cell are E, W, NNE, NNW, SSE and SSW. NE does not exist there, and N, S, ENE, ESE, WSW and WNW are the diagonal places behind them. On a board turned with (rotate 90 ...) it is the other way round: N, S, ENE, ESE, WSW and WNW are the neighbours.
- On triangles played on points, (tri 6) use:Vertex, the neighbours are E, W, NNE, NNW, SSE and SSW.
- In, Out, CW and CCW are for round boards made with (concentric {...}). They are reliable on points and with a middle point, as on (board (concentric {1 8 8 8}) use:Vertex). Without the middle point every neighbour of an inner ring counts as Out, and on cells CW or CCW is missing in places, here as in Java.
- Directions with a U or D are for boards of balls on balls.

- All: Every neighbour: Orthogonal, Diagonal and OffDiagonal, and on boards of balls on balls those above and below.
- Angled: No board has it: it gives nothing.
- Adjacent: Every place that touches this one. On a square board of cells the eight around it, on hexagons six, on points those joined by a line, and on a square of points the diagonal ones too.
- Axial: No board has it: it gives nothing.
- Orthogonal: The places across a side of the cell, or joined to the point by a line.
- Diagonal: The places at a corner. On a square board the four slanted ones, on hexagons the six places behind two neighbours.
- OffDiagonal: Places that touch only at a corner and lie neither across a side nor straight across the corner, as on triangles.
- SameLayer: Every neighbour on the same layer of a board of balls on balls.
- Upward: The places in the layer above that rest on this one.
- Downward: The places in the layer below that carry this one.
- Rotational: On round boards CW, CCW, In and Out together.
- Base: No board has it: it gives nothing.
- Support: No board has it: it gives nothing.
- N: North.
- E: East.
- S: South.
- W: West.
- NE: North-East.
- SE: South-East.
- NW: North-West.
- SW: South-West.
- NNW: North-North-West.
- WNW: West-North-West.
- WSW: West-South-West.
- SSW: South-South-West.
- SSE: South-South-East.
- ESE: East-South-East.
- ENE: East-North-East.
- NNE: North-North-East.
- CW: Clockwise along the ring of a round board.
- CCW: Counterclockwise along the ring of a round board.
- In: To the next ring inwards.
- Out: To the next ring outwards.
- U: Upper direction.
- UN: Upwards-North direction.
- UNE: Upwards-North-East direction.
- UE: Upwards-East direction.
- USE: Upwards-South-East direction.
- US: Upwards-South direction.
- USW: Upwards-South-West direction.
- UW: Upwards-West direction.
- UNW: Upwards-North-West direction.
- D: Down direction.
- DN: Down-North direction.
- DNE: Down-North-East.
- DE: Down-East direction.
- DSE: Down-South-East.
- DS: Down-South direction.
- DSW: Down-South-West.
- DW: Down-West direction.
- DNW: Down North West.

## CompassDirection

The directions of a compass, for players, pieces and sides of the board.
Taken by sites Side.

- N: North: up the page.
- NNE: Between N and NE.
- NE: North east.
- ENE: Between NE and E.
- E: East: to the right.
- ESE: Between E and SE.
- SE: South east.
- SSE: Between SE and S.
- S: South: down the page.
- SSW: Between S and SW.
- SW: South west.
- WSW: Between SW and W.
- W: West: to the left.
- WNW: Between W and NW.
- NW: North west.
- NNW: Between NW and N.

## RelativeDirection

Directions as a piece sees them. They depend on the way that the piece faces, which is the direction in (piece "Pawn" P1 N ...) or that of its player, and N without either.
Taken by directions.

- Forward and Backward give nothing where the board has no such direction. On (hex 5) that is so for a piece that faces N, because N is no neighbour there: use Forwards, FL and FR, let it face E or NNE, or turn the board with (rotate 90 (hex 5)).
- BL and BR are named as if the piece had turned round: for a piece that faces N, BL is SE and BR is SW.

- Forward: Straight ahead.
- Backward: Straight back.
- Rightward: To the right.
- Leftward: To the left.
- Forwards: All directions that go ahead: straight and slanted.
- Backwards: All directions that go back.
- Rightwards: All directions that go to the right.
- Leftwards: All directions that go to the left.
- FL: Ahead and to the left: the next direction left of straight ahead.
- FLL: The same as FL.
- FLLL: The same as FL.
- BL: Back and to the side that is on the right of the piece: SE for a piece that faces N.
- BLL: The same as BL.
- BLLL: The same as BL.
- FR: Ahead and to the right.
- FRR: The same as FR.
- FRRR: The same as FR.
- BR: Back and to the side that is on the left of the piece: SW for a piece that faces N.
- BRR: The same as BR.
- BRRR: The same as BR.
- SameDirection: The direction in which the piece has just moved.
- OppositeDirection: The opposite of the direction in which the piece has just moved.

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
