# Boards, tracks, regions and maps

A board has cells, points where their corners meet, and edges between the points. A game is played on one of the three kinds by default: on cells, or with `use:Vertex` or `use:Edge` on points or lines. All other rules then speak of that kind unless they are told another, as in `(sites Board Edge)`.

The places have numbers from 0. On a square board 0 is at the bottom left and the numbers go to the right and then up, so on `(square 8)` the first row is 0 to 7. On other boards the numbers are hard to foresee: use coordinates such as "A1", sides, regions and directions in the rules instead of numbers. The places of hands and dice follow after those of the board.

A size counts the places that are played on: `(board (square 9))` has 9 x 9 cells, and `(board (square 9) use:Vertex)` has 9 x 9 points.

A track is a route for pieces that run, and it is part of the board:

```lud
(game "Race"
    (players 2)
    (equipment {
        (board (rectangle 3 8) {(track "Up" "0,E,N,W" P1 directed:True) (track "Down" "23,W,S,E" P2 directed:True)})
        (piece "Runner" Each
            (move
                (from (from))
                (to (trackSite Move steps:(count Pips)) if:(not (is Friend (who at:(to)))) (apply (remove (to))))
            )
        )
        (dice d:4 num:1)
    })
    (rules
        (start { (place "Runner1" 0) (place "Runner2" 23) })
        (play (do (roll) next:(or (forEach Piece) (move Pass))))
        (end (if (no Pieces Next) (result Mover Win)))
    )
)
```

## * (size)

Gives: size. Games: 4 (1 only with an option), such as board/war/leaping/orthogonal/Laram Wali, board/sow/other/Pic, experimental/Allemande.

Product. Sizes are whole numbers that are known when the board is made.

Form 1: `(* <a> <b>)` Of two numbers.

- a: size. The first number.
- b: size. The second number.

Form 2: `(* {<list> ..})` Of a list.

- list: list of sizes. The numbers.

Examples, as size:

    (* 6 2)
    (* {3 2 5})

## + (size)

Gives: size. Games: 12 (3 only with an option), such as board/space/line/3D Tic-Tac-Toe, experimental/Goldilocks Stones, puzzle/planning/Shisen-Sho.

Sum. Useful with options: (+ <Size:cells> 1).

Form 1: `(+ <a> <b>)` Of two numbers.

- a: size. The first number.
- b: size. The second number.

Form 2: `(+ {<list> ..})` Of a list.

- list: list of sizes. The numbers.

Examples, as size:

    (+ 5 2)
    (+ {10 2 5})

## - (size)

Gives: size. Games: 11 (2 only with an option), such as board/space/line/3D Tic-Tac-Toe, experimental/Goldilocks Stones, board/space/blocking/Claustro.

The first number less the second.

Form: `(- <valueA> <valueB>)`

- valueA: size. The first number.
- valueB: size. The second number.

Example, as size:

    (- 5 1)

## / (size)

Gives: size. Games: 2, such as experimental/Dogtown Clans, experimental/Double-Move Situ.

The first number divided by the second, without the remainder.

Form: `(/ <a> <b>)`

- a: size. The first number.
- b: size. The second number.

Example, as size:

    (/ 4 2)

## ^ (size)

Gives: size. Games: 2, such as board/space/line/3D Tic-Tac-Toe, experimental/Allemande.

The first number to the power of the second.

Form: `(^ <a> <b>)`

- a: size. The first number.
- b: size. The second number.

Example, as size:

    (^ 2 2)

## board

Gives: board. Games: 1080 (1 only with an option), such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

The board: a shape, and which of its places are played on. Pieces stand on cells unless use: says otherwise.

Form: `(board <graph> [<track> | {<tracks> ..}] [<values> | {<valuesArray> ..}] [use:<use>] [largeStack:<largeStack>])`

- graph: board shape. The shape.
- track: (track ...). A track.
- tracks: list of (track ...). Several tracks.
- values: (values ...). Puzzles: the values that the places can have.
- valuesArray: list of (values ...). Puzzles: the values for several kinds of place.
- use: Vertex | Edge | Cell. Which places are played on. Default: Cell.
- largeStack: true or false. Write True if stacks can be higher than 32.

Notes:

- The size of a square or rectangle is the number of places in a row, whatever use: says: (board (square 9) use:Vertex) has 9 x 9 points and 8 x 8 cells. Boards of hexagons are always measured in cells.
- Places are numbered from 0, from the left to the right and from the bottom up. (coord "A1") is the first on a rectangle.

Examples, as board:

    (board (square 8))
    (board (square 19) use:Vertex)
    (board (hex Diamond 11))
    (board (rectangle 2 6) (track "Track" "0,E,N,W" loop:True))
    (board (graph vertices:{{0 0} {2 0} {1 1} {1 2}} edges:{{0 1} {1 2} {2 0} {2 3}}) use:Vertex)

## boardless

Gives: board. Games: 8, such as board/space/line/Bravalath, dominoes/Block, board/space/connection/Trax.

No board: pieces are laid next to each other on an endless grid.

Form: `(boardless <tiling> [<dimension>] [largeStack:<largeStack>])`

- tiling: Square | Triangular | Hexagonal. The grid.
- dimension: size. How many cells the hidden grid has on a side. Default: 41.
- largeStack: true or false. Write True if stacks can be higher than 32.

Notes:

- Write (move Add (to (sites Playable))): that is only the middle, (centrePoint), at the start and later the places next to a piece. (sites Empty) is every empty place of the hidden grid, also far from the pieces.
- Give a smaller dimension if the game is short: the hidden grid has every cell, 1,261 for 41 with hexagons.

Example, as board:

    (boardless Hexagonal)

## mancalaBoard

Gives: board. Games: 202, such as board/sow/two_rows/Waurie, board/sow/four_rows/Katro Bevohoka, board/sow/three_rows/Selus (Massawa).

Rows of holes with a store at each end.

Form: `(mancalaBoard <rows> <columns> [store:<store>] [numStores:<numStores>] [largeStack:<largeStack>] [<track> | {<tracks> ..}])`

- rows: whole number. The number of rows, 2 to 6.
- columns: whole number. The number of holes in a row.
- store: None | Outer | Inner. None leaves the stores out. Default: Outer.
- numStores: whole number. Always 2.
- largeStack: true or false. Write True if stacks can be higher than 32.
- track: (track ...). A track.
- tracks: list of (track ...). Several tracks.

Notes:

- With stores the left store is 0, the holes follow row by row from the bottom left, and the right store is the last: in (mancalaBoard 2 6) the holes are 1 to 12 and the stores 0 and 13. (sites Bottom) and (sites Top) are rows of holes, without the stores.
- With store:None the holes begin at 0.
- store:Inner and any other number of stores give a square of points that has nothing to do with a mancala board, here as in Java.

Examples, as board:

    (mancalaBoard 2 6)
    (mancalaBoard 2 6 store:None (track "Track" "0,E,N,W" loop:True))
    (mancalaBoard 4 8 store:None {(track "Track1" "0,E,N1,W" loop:True P1) (track "Track2" "24,E,S1,W" loop:True P2)})

## map

Gives: equipment. Games: 285, such as board/sow/two_rows/Waurie, board/race/fill/Bajr, board/race/reach/Gyan Chaupar.

A table from numbers to numbers: from a throw to a bonus, from a place to the place where it leads.

Form 1: `(map [<name>] {<pairs> ..})` For map of pairs.

- name: text. The name. Default: "Map".
- pairs: list of (pair ...). The entries.

Form 2: `(map [<name>] {<keys> ..} {<values> ..})` For map between integers.

- name: text. The name. Default: "Map".
- keys: list of numbers. The numbers to look up.
- values: list of numbers. What stands for each of them, in the same order.

Notes:

- (mapEntry "Entry" 3) looks a number up. A number that has no entry gives itself. Without a name all maps are searched.
- A player is the number of the player: P1 and 1 are the same entry.
- The parts of a pair can be numbers, players, places by name and landmarks.

Examples, as equipment:

    (map "Entry" { (pair P1 "D1") (pair P2 "E8") })
    (map { (pair 5 19) (pair 7 9) (pair 34 48) })
    (map {(pair P1 P3) (pair P2 P4)})
    (map {1..9} {1 2 4 8 16 32 64 128 256})
    (map "Throw" {0..4} {4 1 2 3 0})

## min (size)

Gives: size. Games: 1 (1 only with an option).

The smaller of two numbers.

Form: `(min <valueA> <valueB>)`

- valueA: size. The first number.
- valueB: size. The second number.

Example, as size:

    (min 20 3)

## pair

Gives: pair. Games: 282, such as board/sow/two_rows/Waurie, board/race/fill/Bajr, board/race/reach/Gyan Chaupar.

One entry of a (map ...): what is looked up, and what stands for it.

Form 1: `(pair <key> <value>)` Numbers.

- key: number. What is looked up.
- value: number. What stands for it.

Form 2: `(pair <key> <value>)` A player and a number.

- key: RoleType word. What is looked up.
- value: number. What stands for it.

Form 3: `(pair <key> <value>)` Two players.

- key: RoleType word. What is looked up.
- value: RoleType word. What stands for it.

Form 4: `(pair <key> <value>)` Two places by name.

- key: text. What is looked up.
- value: text. What stands for it.

Form 5: `(pair <key> <value>)` A number and a place by name.

- key: number. What is looked up.
- value: text. What stands for it.

Form 6: `(pair <key> <value>)` A player and a place by name.

- key: RoleType word. What is looked up.
- value: text. What stands for it.

Form 7: `(pair <key> <landmark>)` A player and a landmark.

- key: RoleType word. What is looked up.
- landmark: CentreSite | LeftSite | RightSite | Topsite | BottomSite | FirstSite | LastSite. What stands for it, a place that the board has: CentreSite, LeftSite ...

Form 8: `(pair <key> <value>)` A place by name and a player.

- key: text. What is looked up.
- value: RoleType word. What stands for it.

Examples, as pair:

    (pair 5 10)
    (pair P1 10)
    (pair P1 P2)
    (pair "A1" "C3")
    (pair 0 "A1")
    (pair P1 "A1")
    (pair P1 LeftSite)
    (pair "A1" P1)

## regions

Gives: equipment. Games: 589 (2 only with an option), such as puzzle/deduction/Latin Square, board/space/connection/Hex, board/race/fill/O-Pat-Kono.

Gives places a name, or an owner, or both.

Form: `(regions [<name>] [<role>] {<sites> ..} | <regionFn> | {<regionsFn> ..} | <staticRegion> | {<staticRegions> ..} [<hintRegionLabel>])`

- name: text. The name.
- role: RoleType word. Whose places they are.
- sites: list of whole numbers. The places, by number.
- regionFn: sites. The places, as a set.
- regionsFn: list of sets of sites. Several sets.
- staticRegion: RegionTypeStatic word. Puzzles: a group of places that the board has.
- staticRegions: list of RegionTypeStatic words. Puzzles: several of them.
- hintRegionLabel: text. Puzzles: does nothing.

Notes:

- (sites "Traps") reads a region by its name, (sites P1) all regions of a player, (sites P1 "Home") one of them.
- Two regions of two players can have the same name: (sites Mover "Home") is that of the player to move, (sites "Home") both together.
- The places are worked out once, when the game is made. A set that depends on pieces is that of the empty board.
- Several sets in braces are one region for (sites ...), but separate ones for (is Connected ...), which has to touch each of them.

Examples, as equipment:

    (regions P1 { (sites Side NE) (sites Side SW) })
    (regions "Home" P1 (sites Bottom))
    (regions "Replay" {14 24 43 53})
    (regions "Traps" (sites {"C3" "C6" "F3" "F6"}))

## surakartaBoard

Gives: board. Games: 1, such as board/war/replacement/eliminate/all/Surakarta.

A board with loops around its corners along which pieces capture. It is played on the points.

Form: `(surakartaBoard <graph> [loops:<loops>] [from:<from>] [largeStack:<largeStack>])`

- graph: board shape. The shape: square, rectangle or triangle.
- loops: whole number. The number of loops. Default: the smaller side less one, divided by 2.
- from: whole number. The row at which the loops begin. Default: 1.
- largeStack: true or false. Write True if stacks can be higher than 32.

Example, as board:

    (surakartaBoard (square 6) loops:2)

## track (track)

Gives: track. Games: 368, such as board/sow/two_rows/Waurie, board/race/escape/Had, puzzle/planning/Chuka.

A path across the board, for games in which pieces run along a route or seeds are sown.

Form: `(track <name> {<track> ..} | <trackDirection> [loop:<loop>] [<owner> | <role>] [directed:<directed>])`

- name: text. The name.
- track: list of whole numbers. The places, by number, in the order of the route. End stands for the finish.
- trackDirection: text. The route in words, see the notes.
- loop: true or false. Whether the end leads back to the beginning. Default: False.
- owner: whole number. The number of the player whose track it is. Default: 0.
- role: RoleType word. The player whose track it is. Default: Neutral.
- directed: true or false. Whether it can only be followed forwards: no place has one before it. Default: False.

Notes:

- In words: the number of the first place, then steps with commas between. A direction with a number goes that many places, without a number as far as the board goes: "0,E,N1,W" goes along the bottom row, one up and back along the second. A number is the place to go on from, End the finish. No spaces.
- The first step has to be a number.
- A route in words works on cells and on points, not on edges.
- Names are free. (forEach Piece ...), (trackSite ...) and (sow ...) take the track by its name, or that of the player by its owner.

Examples, as track:

    (track "Track" "0,E,N,W" loop:True)
    (track "Track1" {6 12..7 5..0 13..18 20..25 End} P1 directed:True)
    (track "Track1" "20,3,W,N1,E,End" P1 directed:True)

## values

Gives: values. Games: 19, such as puzzle/deduction/Latin Square, puzzle/deduction/Magic Square, puzzle/deduction/N Queens.

Puzzles: the values that the places can have.

Form: `(values <type> <range>)`

- type: Vertex | Edge | Cell. The kind of place.
- range: (range ...). The first and the last value.

Examples, as values:

    (values Cell (range 1 9))
    (values Edge (range 0 1))

## abs (size)

Gives: size. Not in this version: a file that uses it is refused.

The number without its sign.

Form: `(abs <value>)`

- value: size. The number.

Not in this version, as size:

    (abs (- 8 5))

## max (size)

Gives: size. Not in this version: a file that uses it is refused.

The larger of two numbers.

Form: `(max <valueA> <valueB>)`

- valueA: size. The first number.
- valueB: size. The second number.

Not in this version, as size:

    (max 9 3)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
