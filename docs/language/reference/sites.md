# Sets of places

A set of places. It stands wherever a form asks for "sites". A single place is `(sites {4})`; many forms take a number beside a set, and then `4` is enough. An empty set is no error: a move to it does not exist, and `(place ...)` on it does nothing.

Sets of the board: `(sites Board)`, `(sites Empty)`, `(sites Occupied by:Mover)`, sides, rows, regions by name. Sets from a place: `(sites Around ...)`, `(sites Direction ...)`, `(sites LineOfSight ...)`. They are joined with `(union ...)`, `(intersection ...)` and `(difference ...)`, and sifted with `(forEach <sites> if:<condition>)`, where `(site)` is the place that is asked about.

## difference (sites)

Gives: sites. Games: 329 (10 only with an option), such as board/space/blocking/Lewthwaite's Game, board/space/line/Fart (5x5), board/race/reach/King's Valley.

The places of one set that are not in another.

Form: `(difference <source> <subtraction> | <siteToRemove>)`

- source: sites. The first set.
- subtraction: sites. The places to leave out.
- siteToRemove: number. The one place to leave out.

Examples, as sites:

    (difference (sites Board) (sites Corners))
    (difference (sites Occupied by:Mover) (last To))

## expand

Gives: sites. Games: 228 (4 only with an option), such as experimental/HopThrough, board/race/reach/Knightthrough, board/war/leaping/lines/Terhuchu (Small).

The places of a set and all places around it up to some steps away.

Form: `(expand [<containerIdFn> | <containerName>] <region> | origin:<origin> [steps:<steps>] [<direction>] [<type>])`

- containerIdFn: number. Another board, as a number. Default: 0.
- containerName: text. Another board, by name.
- region: sites. The set.
- origin: number. One place instead of a set.
- steps: number. How many steps. Default: 1.
- direction: AbsoluteDirection word. The directions of the steps. Default: Adjacent, which has the diagonals on a square board of cells.
- type: Vertex | Edge | Cell. Default: that of the board.

Notes:

- The usual setting up of chess pieces and draughts uses it: (expand (sites Bottom) steps:2) is the first three rows.

Examples, as sites:

    (expand (sites Bottom) steps:2)
    (expand origin:(centrePoint) steps:1 Orthogonal)

## forEach (sites)

Gives: sites. Games: 192 (3 only with an option), such as board/space/line/Connect Four, board/war/leaping/lines/Bis Gutiya, board/space/connection/Gale.

The places of a set that pass a condition, or the places of several sets together, one for each place or player.

Form 1: `(forEach <region> if:<if>)` The places that pass a condition.

- region: sites. The set. In the second and third form it is worked out for each place or player.
- if: condition. The condition, with (site) for the place.

Form 2: `(forEach of:<of> <region>)` All sets together, one for each place of another set.

- of: sites. The places to go through, with (site) for each.
- region: sites. The set. In the second and third form it is worked out for each place or player.

Form 3: `(forEach <players> <region>)` All sets together, one for each player of a list.

- players: list of numbers. The players to go through, with Player or (player) for each.
- region: sites. The set. In the second and third form it is worked out for each place or player.

Notes:

- In the condition write (site), not (to).

Examples, as sites:

    (forEach (sites Occupied by:P1) if:(= (what at:(site)) (id "Pawn1")))
    (forEach of:(sites Occupied by:Mover) (sites Around (site)))
    (forEach (players NonMover) (sites Occupied by:Player))

## if (sites)

Gives: sites. Games: 178, such as puzzle/planning/Chuka, board/race/fill/Lelac, experimental/Ecosys.

One set of places or another, depending on a condition.

Form: `(if <cond> <ok> [<notOk>])`

- cond: condition. The condition.
- ok: sites. The set if it is true.
- notOk: sites. The set if it is not. Default: no places.

Example, as sites:

    (if (is Mover P1) (sites P1) (sites P2))

## intersection (sites)

Gives: sites. Games: 246 (10 only with an option), such as board/race/reach/Center, board/space/line/A Simple Game, math/nim/Chomp.

The places that are in all of the sets.

Form 1: `(intersection <region1> <region2>)` Two sets.

- region1: sites. The first region.
- region2: sites. The second region.

Form 2: `(intersection {<regions> ..})` Any number of sets, in braces.

- regions: list of sets of sites. The different regions.

Examples, as sites:

    (intersection (sites Around (last To)) (sites Occupied by:Next))
    (intersection {(sites Top) (sites Empty) (sites Right)})

## last Between

Gives: sites. Games: 1, such as board/war/leaping/diagonal/Bashni.

The places that the last move passed, jumped over or captured in between.

Form: `(last Between)`

Example, as sites:

    (last Between)

## sites

Gives: sites. Games: 725 (10 only with an option), such as board/space/line/Queen's Four, board/space/connection/Y (Hex), board/race/fill/O-Pat-Kono.

Places by number or name, or a region of the equipment, or the places that a walk leads to.

Form 1: `(sites)` The places of the group that (forEach Group ...) or (all Groups ...) is at.

Form 2: `(sites [<type>] {<coords> ..})` Places by name.

- type: Vertex | Edge | Cell. Default: that of the board.
- coords: list of texts. The names of the places.

Form 3: `(sites {<sites> ..} | <array>)` Places by number.

- sites: list of numbers. The numbers of the places.
- array: list of numbers. The numbers of the places, as a list.

Form 4: `(sites [<type>] [<index>] {{<possibleSteps> ..} ..} [rotations:<rotations>])` The places where walks end, as for (move Leap ...).

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. Where the walk starts. Default: (from).
- possibleSteps: list of lists of F | L | R. The walks. F is a step ahead, L and R are turns.
- rotations: condition. True to walk from every orthogonal direction. Default: True.

Form 5: `(sites [<player> | <role>] [<siteType>] [<name>])` A region of the equipment, or one place by name.

- player: (player ...). The player whose region it is, as a number.
- role: RoleType word. The player whose region it is.
- siteType: Vertex | Edge | Cell. Default: that of the board.
- name: text. The name of the region, or of one place.

Notes:

- A region of the equipment is worked out once, when the game is made: (regions "Mine" (sites Occupied by:P1)) stays empty for ever. For places that change write the set itself in the rules, or a definition.
- With a player the name only has to be part of the name of the region. Without a player it has to be the whole name.
- Names such as "A1" have the letter for the column and the number for the row, counted from 1 at the bottom.

Examples, as sites:

    (sites)
    (sites {"A1" "B1" "A2"})
    (sites {1 5 10})
    (sites {1..10})
    (sites {{F F R F} {F F L F}})
    (sites P1)
    (sites "Lost")
    (sites Mover "Home")
    (sites "E5")

## sites Around

Gives: sites. Games: 189, such as board/space/connection/Tabu Y, board/space/blocking/Col, experimental/Havabu.

The neighbours of a place, or of all places of a set.

Form: `(sites Around [<typeLoc>] <where> | <regionWhere> [<type>] [distance:<distance>] [<directions>] [if:<if>] [includeSelf:<includeSelf>])`

- typeLoc: Vertex | Edge | Cell. The kind of place that the given number is. Default: that of the board.
- where: number. The place.
- regionWhere: sites. The set of places.
- type: Empty | NotEmpty | Own | NotOwn | Enemy | NotEnemy. Only neighbours with this on them.
- distance: number. Only places exactly so many steps away in a straight line. Default: 1.
- directions: AbsoluteDirection word. The directions. Default: Adjacent, which has the diagonals on a square board of cells.
- if: condition. Only places that pass this condition, with (to) for the place.
- includeSelf: condition. True to have the place itself in the set as well. Default: False.

Notes:

- The condition uses (to), not (site).
- NotEnemy picks the enemies in games with teams, here as in Java. Write if:(not (is Enemy (who at:(to)))) instead.
- With a place that never changes, as in (count Sites in:(sites Around 0 Enemy)), words such as Enemy or Empty are worked out once, for the empty board, here as in Java. Write a condition there: (sites Around 0 if:(is Enemy (who at:(to)))).

Examples, as sites:

    (sites Around (last To))
    (sites Around (last To) Orthogonal if:(is Empty (to)))
    (sites Around (sites Occupied by:Mover) Empty)

## sites Between

Gives: sites. Games: 10 (2 only with an option), such as board/war/replacement/eliminate/all/Catapult, puzzle/planning/Wumpus World, board/space/line/Boop.

The places in a straight line between two places, or the places that moves pass or jump over.

Form 1: `(sites Between [<directions>] [<type>] from:<from> [fromIncluded:<fromIncluded>] to:<to> [toIncluded:<toIncluded>] [cond:<cond>])` Between two places. If they are not in line the set is empty.

- directions: directions. The lines to look along. Default: Adjacent, which has the diagonals on a square board of cells.
- type: Vertex | Edge | Cell. Default: that of the board.
- from: number. One end.
- fromIncluded: condition. True to have the first end in the set. Default: False.
- to: number. The other end.
- toIncluded: condition. True to have the other end in the set. Default: False.
- cond: condition. Only places that pass this condition, with (between) for the place. Default: True.

Form 2: `(sites Between <moves>)` Of a list of moves.

- moves: moves. The moves.

Example, as sites:

    (sites Between from:(last From) to:(last To))

## sites Board

Gives: sites. Games: 287 (10 only with an option), such as puzzle/deduction/Magic Square, board/space/line/Connect Four, experimental/graph_theory/Nedilmarth.

All places of the board.

Form: `(sites Board [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Board)

## sites Bottom

Gives: sites. Games: 511 (4 only with an option), such as board/space/blocking/T'uk T'uk, board/space/connection/Weave, board/race/fill/O-Pat-Kono.

The lowest places of the board: the first row of a square board, which is the side of player 1.

Form: `(sites Bottom [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Bottom)

## sites Centre

Gives: sites. Games: 60 (4 only with an option), such as board/space/blocking/Lewthwaite's Game, board/race/reach/Jeson Mor, board/hunt/Kulaochal.

The places in the centre of the board: one, or several if no place is exactly there.

Form: `(sites Centre [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Centre)

## sites Column

Gives: sites. Games: 32 (1 only with an option), such as board/race/reach/King's Valley, board/hunt/Yeung Luk Sz' Kon Tseung Kwan, board/race/score/Pasa.

The places of a column.

Form: `(sites Column [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The column, counted from 0. It has to be given.

Example, as sites:

    (sites Column 1)

## sites Corners

Gives: sites. Games: 57 (3 only with an option), such as board/space/blocking/Lewthwaite's Game, board/space/connection/Weave, board/space/line/Roll-Ing to Four.

The corners of the board.

Form: `(sites Corners [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Corners)

## sites Crossing

Gives: sites. Games: 3, such as experimental/graph_theory/Line and Cross, math/graph/Crossline, experimental/graph_theory/CrossGeo.

The edges that cross an edge.

Form: `(sites Crossing at:<at> [<who> | <role>])`

- at: number. The edge.
- who: (player ...). Only edges of this player.
- role: RoleType word. Only edges of this player.

Example, as sites:

    (sites Crossing at:(last To) All)

## sites Direction

Gives: sites. Games: 48 (2 only with an option), such as board/space/blocking/First Attack, puzzle/deduction/Sudoku X, board/space/territory/Lava.

All places in a straight line from a place, up to the edge of the board or a place where it stops.

Form: `(sites Direction from:<from> [<directions>] [included:<included>] [stop:<stop>] [stopIncluded:<stopIncluded>] [distance:<distance>] [<type>])`

- from: number. Where the lines start: a place or a set.
- from: sites. Where the lines start: a place or a set.
- directions: directions. The directions. Default: Adjacent, which has the diagonals on a square board of cells.
- included: condition. True to have the start in the set. Default: False.
- stop: condition. The line stops at the first place that passes this condition, with (to) for the place. Default: False.
- stopIncluded: condition. True to have the place where it stops in the set. Default: False.
- distance: number. How many steps at most. Default: no limit.
- type: Vertex | Edge | Cell. Default: that of the board.

Examples, as sites:

    (sites Direction from:(last To) Diagonal)
    (sites Direction from:(last To) Orthogonal stop:(is Occupied (to)) stopIncluded:True)

## sites Distance

Gives: sites. Games: 21 (5 only with an option), such as board/war/replacement/eliminate/all/Toono, experimental/Conflagration and Keep-a-riding, puzzle/planning/Shisen-Sho.

The places that are some steps away from a place.

Form: `(sites Distance [<type>] [<relation>] [<stepMove>] [newRotation:<newRotation>] from:<from> <distance>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- relation: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. What counts as a step. Default: Adjacent, which has the diagonals on a square board of cells.
- stepMove: (step ...). Steps as a piece would make them, such as (step Orthogonal (to if:(is Empty (to)))). Then places in the way matter.
- newRotation: number. How the piece turns with each step. Not in this version.
- from: number. The place.
- distance: range. How many steps, as a range.

Notes:

- Without a step move the distances are worked out once for the whole game with one meaning of a step, as for (count Steps ...).
- (max 3) finds nothing, because that range begins at -1. Write (range 1 3), or (range 0 3) to have the place itself as well.

Examples, as sites:

    (sites Distance from:(last To) (exact 2))
    (sites Distance (step Orthogonal (to if:(is Empty (to)))) from:(from) (range 1 3))

## sites Empty

Gives: sites. Games: 491 (7 only with an option), such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

The places without a piece.

Form: `(sites Empty [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. Another board or hand, as a number. Default: 0, the board.

Examples, as sites:

    (sites Empty)
    (sites Empty Vertex)

## sites From

Gives: sites. Games: 11 (3 only with an option), such as board/hunt/Asalto, board/war/leaping/lines/Zamma, board/sow/two_rows/Intotoi.

The places where a list of moves would start.

Form: `(sites From <moves>)`

- moves: moves. The moves.

Example, as sites:

    (sites From (forEach Piece))

## sites Group

Gives: sites. Games: 33, such as board/space/territory/Paintbucket, board/space/connection/Spought, experimental/Ecosys.

The places of the group of connected pieces around a place.

Form: `(sites Group [<type>] at:<at> | from:<from> [<directions>] [if:<if>] [isVisible:<isVisible>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. A place of the group.
- from: sites. Places of several groups.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- if: condition. Which places belong to the group, with (to) for the place. Default: those with the same piece as the place.
- isVisible: condition. In games of balls on balls: only count balls that are seen from above. Default: False.

Examples, as sites:

    (sites Group at:(last To) Orthogonal)
    (sites Group at:(last To) if:(is Friend (who at:(to))))

## sites Hand

Gives: sites. Games: 176 (2 only with an option), such as board/space/line/Order and Chaos, board/space/connection/Chameleon, board/space/group/Odd.

The places of the hand of a player.

Form: `(sites Hand [<type>] [<pid> | <role>] [<moves>] [<name>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- pid: (player ...). The player, as a number.
- role: RoleType word. The player.
- moves: effect. Changes nothing.
- name: text. Changes nothing.

Notes:

- For a hand with one place (handSite Mover) is the same as a number.

Example, as sites:

    (sites Hand Mover)

## sites Incident

Gives: sites. Games: 28, such as math/graph/Dots and Boxes, puzzle/deduction/Squaro, board/space/connection/Bipartisan Y.

The cells, edges or points that touch a cell, edge or point, such as the edges around a cell.

Form: `(sites Incident <resultType> of:<of> at:<at> [owner:<owner> | <roleOwner>])`

- resultType: Vertex | Edge | Cell. What is wanted.
- of: Vertex | Edge | Cell. What the given number is.
- at: number. The number of the cell, edge or point.
- owner: (player ...). Only those of this player.
- roleOwner: RoleType word. Only those of this player.

Notes:

- With Vertex of:Vertex the answer has the numbers of cells, here as in Java. Use (sites Around Vertex ...) for neighbouring points.

Examples, as sites:

    (sites Incident Edge of:Vertex at:(last To))
    (sites Incident Cell of:Edge at:(last To))

## sites Inner

Gives: sites. Games: 10, such as experimental/Unlace, board/space/connection/Unlur, board/race/reach/Squadro.

The places that are not at the edge of the board.

Form: `(sites Inner [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Inner)

## sites LastTo

Gives: sites. Games: 2, such as board/space/line/Pushing Me XO, board/space/line/Quixo.

The places where the last move put or changed something, with what followed from it.

Form: `(sites LastTo [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites LastTo)

## sites Layer

Gives: sites. Games: 6, such as board/space/connection/Spought, board/space/line/Splice, board/space/territory/Spargo.

The places of a layer, on boards of several layers.

Form: `(sites Layer [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The layer, counted from 0 at the bottom. It has to be given.

Example, as sites:

    (sites Layer 0)

## sites Left

Gives: sites. Games: 103 (7 only with an option), such as board/space/connection/Weave, board/space/blocking/Gurvan Xudag, math/nim/Chomp.

The places furthest to the left.

Form: `(sites Left [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Left)

## sites LineOfPlay

Gives: sites. Games: 1, such as dominoes/Block.

The places where a domino can go, in games of dominoes without a board.

Form: `(sites LineOfPlay [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board. Not in this version.

Example, as sites:

    (sites LineOfPlay)

## sites LineOfSight

Gives: sites. Games: 33 (2 only with an option), such as board/space/line/Neutreeko, board/race/reach/Center, board/space/territory/Trike.

What is seen from a place along the lines, up to the first piece.

Form: `(sites LineOfSight [<typeLoS>] [<typeLoc>] [at:<at>] [<directions>])`

- typeLoS: Empty | Farthest | Piece. Piece: the first pieces. Empty: the empty places before them. Farthest: the last empty place on each line. Default: Piece.
- typeLoc: Vertex | Edge | Cell. Changes nothing here. Default: that of the board.
- at: number. The place. Default: (last To).
- directions: directions. The lines. Default: Adjacent, which has the diagonals on a square board of cells.

Examples, as sites:

    (sites LineOfSight Empty at:(last To) Orthogonal)
    (sites LineOfSight at:(last To))

## sites Occupied

Gives: sites. Games: 429 (7 only with an option), such as board/space/group/Spao, board/space/blocking/Col, experimental/graph_theory/Nedilmarth.

The places with a piece of a player.

Form: `(sites Occupied by:<by> [container:<container>] [component:<component> | components:{<components> ..}] [top:<top>] [on:<on>])`

- by: (player ...). The player.
- by: RoleType word. The player.
- container: number. Another board or hand, as a number or name.
- container: text. Another board or hand, as a number or name.
- component: number. Only this piece, as a number or name.
- component: text. Only this piece, as a number or name.
- components: list of texts. Only pieces with these names.
- top: true or false. In games of stacks: True for stacks with a piece of the player on top, False for any piece in the stack. Default: True.
- on: Vertex | Edge | Cell. Default: that of the board.

Notes:

- On a board of cells the places in the hands of the player are in the set too. For the board alone write container:0, or join it with (sites Board) in an (intersection ...).
- Names are written without the number of the player and have to be the whole name.

Examples, as sites:

    (sites Occupied by:Mover)
    (sites Occupied by:Next component:"King")
    (sites Occupied by:Mover container:0)

## sites Outer

Gives: sites. Games: 53 (3 only with an option), such as board/space/territory/Flume, board/hunt/Juroku Musashi, board/war/leaping/orthogonal/T'oki.

The places at the edge of the board.

Form: `(sites Outer [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Outer)

## sites Pattern

Gives: sites. Games: 2, such as board/space/pattern/Archworm, board/space/territory/Stargazers.

The places of the shape that (is Pattern ...) finds.

Form: `(sites Pattern {<walk> ..} [<type>] [from:<from>] [what:<what> | whats:{<whats> ..}])`

- walk: list of F | L | R. The walk: F is a step ahead, L and R are turns.
- type: Vertex | Edge | Cell. Default: that of the board.
- from: number. Where the walk starts. Default: (last To).
- what: number. The piece that has to be on every place, as a number. Default: the piece at the start.
- whats: list of numbers. The pieces on the places in turn, as numbers.

Example, as sites:

    (sites Pattern {F R F R F})

## sites Pending

Gives: sites. Games: 20 (2 only with an option), such as board/hunt/Renard et les Poules, board/space/connection/Tara, board/war/leaping/lines/Zamma.

The places that the move before left with (set Pending (sites ...)).

Form: `(sites Pending [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Pending)

## sites Perimeter

Gives: sites. Games: 6 (1 only with an option), such as board/race/reach/Center, board/space/connection/Gale, board/space/line/Gekitai.

The places along the outline of the board.

Form: `(sites Perimeter [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Perimeter)

## sites Phase

Gives: sites. Games: 66 (1 only with an option), such as board/space/blocking/Lewthwaite's Game, board/war/replacement/stalemate/Clobber, board/space/territory/Paintbucket.

The places of one colour of the board, such as the dark squares of a chess board.

Form: `(sites Phase [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The colour as (phase of:...) gives it, counted from 0. It has to be given.

Example, as sites:

    (sites Phase 1)

## sites Playable

Gives: sites. Games: 5, such as board/space/line/Bravalath, board/space/connection/Abak, board/space/line/Andantino.

The places where a tile can go in games without a board: those next to the tiles that lie there. On a board they are the empty places next to a piece, or the centre at the start.

Form: `(sites Playable [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board. Not in this version.

Example, as sites:

    (sites Playable)

## sites Random

Gives: sites. Games: 9 (2 only with an option), such as puzzle/planning/Monty Hall Problem, board/race/reach/BreakBeer, board/war/replacement/checkmate/chess/Fischer Random Chess.

Places drawn at random from a set.

Form: `(sites Random [<region>] [num:<num>])`

- region: sites. The set. Default: the empty cells.
- num: number. How many. Default: 1.

Example, as sites:

    (sites Random (sites Empty) num:2)

## sites Right

Gives: sites. Games: 105 (7 only with an option), such as board/space/connection/Weave, board/space/blocking/Gurvan Xudag, puzzle/deduction/Sudoku X.

The places furthest to the right.

Form: `(sites Right [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Right Vertex)

## sites Row

Gives: sites. Games: 153 (2 only with an option), such as board/space/line/All Queens Chess, board/war/custodial/Maak Yek, board/race/score/Pasa.

The places of a row.

Form: `(sites Row [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The row, counted from 0 at the bottom. It has to be given.

Notes:

- The number has to be one that the board has: a column, phase or layer that is not there stops the game with an error.

Example, as sites:

    (sites Row 1)

## sites Side

Gives: sites. Games: 36 (1 only with an option), such as board/space/connection/Hex, board/space/group/Adere, board/war/replacement/checkmate/chess/Mini Hexchess.

The places of one side of the board, by its direction, or the side that belongs to a player.

Form: `(sites Side [<type>] [<player> | <role> | <direction>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- player: (player ...). The player whose side it is, as a number.
- role: RoleType word. The player whose side it is.
- direction: CompassDirection word. The direction of the side.

Notes:

- The side of a player is the one in the direction that is written with the player: (players {(player N) (player S)}).

Example, as sites:

    (sites Side NE)

## sites Start

Gives: sites. Games: 55 (1 only with an option), such as board/race/reach/The Pawn Game, board/war/replacement/checkmate/chaturanga/Chandaraki, board/war/replacement/checkmate/chess/Shatera.

The places where a piece was at the start of the game.

Form: `(sites Start <pid>)`

- pid: (piece ...). The piece.

Notes:

- The number of the piece has to depend on the game, as in (piece (what at:(from))) or (piece (mover)).

Example, as sites:

    (sites Start (piece (what at:(from))))

## sites State

Gives: sites. Games: 26, such as board/space/territory/Rolit, experimental/Freeze Frenzy, board/space/blocking/Shred.

The places whose piece has a state.

Form: `(sites State [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The state. It has to be given.

Example, as sites:

    (sites State 1)

## sites To

Gives: sites. Games: 21 (1 only with an option), such as board/hunt/Renard et les Poules, board/war/replacement/eliminate/target/Shogun, board/war/replacement/checkmate/chaturanga/Shatranj ar-Rumiya.

The places where a list of moves would end, such as everything a piece can reach.

Form: `(sites To <moves>)`

- moves: moves. The moves.

Example, as sites:

    (sites To (forEach Piece))

## sites ToClear

Gives: sites. Games: 63 (8 only with an option), such as board/war/leaping/lines/Sumi Naga Game (War), board/hunt/Kaooa, board/war/leaping/orthogonal/Zuz Mel (5x5).

The places with pieces that were captured with at:EndOfTurn in this turn and are still there.

Form: `(sites ToClear [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Notes:

- In a row of jumps where a piece may be jumped only once, the between part asks (not (is In (between) (sites ToClear))).

Example, as sites:

    (sites ToClear)

## sites Top

Gives: sites. Games: 498 (5 only with an option), such as board/space/blocking/T'uk T'uk, board/space/connection/Weave, board/race/fill/O-Pat-Kono.

The highest places of the board, the last row of a square board.

Form: `(sites Top [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as sites:

    (sites Top)

## sites Track

Gives: sites. Games: 193 (1 only with an option), such as board/sow/two_rows/Wari, board/sow/four_rows/Katro Bevohoka, board/sow/other/Pic.

The places of a track.

Form: `(sites Track [<pid> | <role>] [<name>] [from:<from>] [to:<to>])`

- pid: (player ...). Whose track, as a number.
- role: RoleType word. Whose track.
- name: text. The name of the track. With a player a part of the name is enough.
- from: number. The first place, together with to:. Without to: the whole track comes.
- to: number. The last place: only the places up to this one. If it lies before from: the track goes on from its end to its start.

Examples, as sites:

    (sites Track)
    (sites Track Mover "Track")

## sites Winning

Gives: sites. Games: 1 (1 only with an option).

The places where a player would win at once with one of some moves.

Form: `(sites Winning [<type>] [<pid> | <role>] [<moves>] [<name>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- pid: (player ...). The player, as a number.
- role: RoleType word. The player.
- moves: effect. The moves. They have to be given.
- name: text. Changes nothing.

Example, as sites:

    (sites Winning Next (add (to (sites Empty))))

## union (sites)

Gives: sites. Games: 269 (13 only with an option), such as board/race/fill/O-Pat-Kono, board/space/line/A Simple Game, board/sow/two_rows/Waurie.

The places of several sets together.

Form 1: `(union <region1> <region2>)` Two sets.

- region1: sites. The first region.
- region2: sites. The second region.

Form 2: `(union {<regions> ..})` Any number of sets, in braces.

- regions: list of sets of sites. The different regions.

Examples, as sites:

    (union (sites Top) (sites Bottom))
    (union {(sites Top) (sites Bottom) (sites Left)})

## forEach Team (sites)

Gives: sites. Not in this version: a file that uses it is refused.

All sets together, one for each team.

Form: `(forEach Team <region>)`

- region: sites. The region.

Not in this version, as sites:

    (forEach Team (forEach (team) (sites Occupied by:Player)))

## sites Angled

Gives: sites. Not in this version: a file that uses it is refused.

The slanted edges of the board.

Form: `(sites Angled)`

Not in this version, as sites:

    (sites Angled)

## sites Axial

Gives: sites. Not in this version: a file that uses it is refused.

The edges of the board that are level or upright.

Form: `(sites Axial)`

Not in this version, as sites:

    (sites Axial)

## sites Cell

Gives: sites. Not in this version: a file that uses it is refused.

The corners of a cell.

Form: `(sites Cell [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The number of the cell.

Not in this version, as sites:

    (sites Cell 1)

## sites ConcaveCorners

Gives: sites. Not in this version: a file that uses it is refused.

The corners of the board that point inwards.

Form: `(sites ConcaveCorners [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites ConcaveCorners)

## sites ConvexCorners

Gives: sites. Not in this version: a file that uses it is refused.

The corners of the board that point outwards.

Form: `(sites ConvexCorners [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites ConvexCorners)

## sites Edge

Gives: sites. Not in this version: a file that uses it is refused.

The ends of an edge.

Form: `(sites Edge [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. The number of the edge.

Not in this version, as sites:

    (sites Edge 1)

## sites Horizontal

Gives: sites. Not in this version: a file that uses it is refused.

The level edges of the board.

Form: `(sites Horizontal)`

Not in this version, as sites:

    (sites Horizontal)

## sites LastFrom

Gives: sites. Not in this version: a file that uses it is refused.

The place where the last move started, as a set.

Form: `(sites LastFrom [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites LastFrom)

## sites Loop

Gives: sites. Not in this version: a file that uses it is refused.

The places of a ring of pieces, or inside it.

Form: `(sites Loop [inside:<inside>] [<type>] [surround:<surround> | {<surroundList> ..}] [<directions>] [<colour>] [<start> | <regionStart>])`

- inside: condition. True to return the sites inside the loop. Default: False.
- type: Vertex | Edge | Cell. Default: that of the board.
- surround: RoleType word. Used to define the inside condition of the loop.
- surroundList: list of RoleType words. The list of items inside the loop.
- directions: directions. The direction of the connection. Default: Adjacent.
- colour: number. The owner of the looping pieces. Default: Mover.
- start: number. The starting point of the loop. Default: (last To).
- regionStart: sites. The region to start to detect the loop.

Not in this version, as sites:

    (sites Loop)

## sites Major

Gives: sites. Not in this version: a file that uses it is refused.

The larger cells of a board with cells of two sizes.

Form: `(sites Major [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites Major)

## sites Minor

Gives: sites. Not in this version: a file that uses it is refused.

The smaller cells of a board with cells of two sizes.

Form: `(sites Minor [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites Minor)

## sites Slash

Gives: sites. Not in this version: a file that uses it is refused.

The edges of the board that rise to the right.

Form: `(sites Slash)`

Not in this version, as sites:

    (sites Slash)

## sites Slosh

Gives: sites. Not in this version: a file that uses it is refused.

The edges of the board that rise to the left.

Form: `(sites Slosh)`

Not in this version, as sites:

    (sites Slosh)

## sites Vertical

Gives: sites. Not in this version: a file that uses it is refused.

The upright edges of the board.

Form: `(sites Vertical)`

Not in this version, as sites:

    (sites Vertical)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
