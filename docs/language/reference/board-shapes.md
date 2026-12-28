# Shapes of boards

The shape goes into `(board ...)`: `(board (hex 5))`. Sizes count the places that are played on, cells or, with `use:Vertex`, points. The exception is `(hex ...)`, which is always measured in cells.

## brick

Gives: board shape. Games: 3 (3 only with an option).

Bricks of two squares, each row moved by half a brick.

Form: `(brick [<shape>] <dimA> [<dimB>] [trim:<trim>])`

- shape: Square | Rectangle | Diamond | Prism | Spiral | Limping. The outline. Default: Square.
- dimA: size. The number of rows, or the size.
- dimB: size. The number of columns. Default: the number of rows.
- trim: true or false. Whether half bricks fill the edges. Default: False.

Examples, as board shape:

    (brick 4)
    (brick Diamond 4 trim:True)
    (brick Spiral 3)

## celtic

Gives: board shape. Games: 3 (1 only with an option), such as board/space/blocking/Shut Off His Lights, board/race/reach/Celticator.

Squares on their corners, with curved lines around them as in Celtic knots.

Form 1: `(celtic <rows> [<columns>])` By size.

- rows: size. The number of rows.
- columns: size. The number of columns. Default: the number of rows.

Form 2: `(celtic [<poly> | {<sides> ..}])` By outline: sides for T31212, T33336, T33434 and T4612, points for T33434 only.

- poly: (poly ...). The outline, as points.
- sides: list of sizes. The outline, as the lengths of its sides. A list that is too short is repeated.

Examples, as board shape:

    (celtic 3)
    (celtic (poly { {1 2} {1 6} {3 6} {3 4} {4 4} {4 2} }))
    (celtic { 4 3 -1 2 3 })

## concentric

Gives: board shape. Games: 68 (1 only with an option), such as board/space/line/Shisima, experimental/graph_theory/Nedilmarth, board/space/blocking/Dorvon Cag.

Rings around a middle: the boards of Merels games and round boards.

Form: `(concentric [<shape> | sides:<sides> | {<cells> ..}] [rings:<rings>] [steps:<steps>] [midpoints:<midpoints>] [joinMidpoints:<joinMidpoints>] [joinCorners:<joinCorners>] [stagger:<stagger>])`

- shape: Square | Triangle | Hexagon | Target. The shape of the rings.
- sides: size. The number of sides of the rings.
- cells: list of sizes. The number of places in each ring, from the inside.
- rings: size. The number of rings. Default: 3.
- steps: size. The number of places in a ring, for Target.
- midpoints: condition. Whether the middles of the sides are points. Default: True.
- joinMidpoints: condition. Whether the middles are joined to those of the next ring. Default: True.
- joinCorners: condition. Whether the corners are joined to those of the next ring. Default: False.
- stagger: condition. Whether every second ring is turned by half a place. Default: False. Not in this version.

Notes:

- The board of Nine Men's Morris is (board (concentric Square rings:3) use:Vertex): 24 points, numbered row by row from the bottom left.
- Shapes with sides have no cells: write use:Vertex.
- In a list the first number is the middle: 1 for a middle that is played on, 0 for one that is not. (concentric {1 8 8}) has 17 places with cells as with use:Vertex, (concentric {0 8}) has 9 cells and 8 points.
- Round boards have the directions In, Out, CW and CCW as well as those of the compass. Sides with corners only have those of the compass.

Examples, as board shape:

    (concentric Square rings:3)
    (concentric Triangle rings:3 joinMidpoints:False joinCorners:True)
    (concentric Hexagon rings:3 joinMidpoints:False joinCorners:True)
    (concentric sides:5 rings:3)
    (concentric { 8 })
    (concentric { 0 8 })
    (concentric { 1 4 8 } stagger:True)
    (concentric Target rings:4 steps:16)

Not in this version, as board shape:

    (concentric Target rings:4)

## graph

Gives: board shape. Games: 34 (5 only with an option), such as experimental/graph_theory/Nein Ari, math/graph/Wagner, board/war/leaping/lines/Egara Guti.

Any board, as a list of points and of the lines between them.

Form: `(graph vertices:{{<vertices> ..} ..} [edges:{{<edges> ..} ..}])`

- vertices: list of lists of written decimals. The points, each as {x y} or {x y z}, with x to the right and y up.
- edges: list of lists of whole numbers. The lines, each as {a b} with the numbers of its ends.

Notes:

- The points keep the numbers of the list, starting at 0.
- Cells are the areas inside the lines. Lines that cross without a point do not cut each other: see splitCrossings.
- For curved lines see edgesCurved in (add ...).

Examples, as board shape:

    (graph vertices:{{0 0} {2 0} {1 1} {1 2}} edges:{{0 1} {1 2} {2 0} {2 3}})
    (graph vertices:{ {0 0} {1.5 0 0.5} {0.5 1} } edges:{ {0 1} {0 2} {1 2} } )

## hex

Gives: board shape. Games: 147 (18 only with an option), such as board/space/connection/Y, board/space/line/Broken Line, board/space/blocking/Col.

Hexagons.

Form 1: `(hex [<shape>] <dimA> [<dimB>])` By size.

- shape: HexShapeType word. The outline. Default: Hexagon.
- dimA: size. The number of cells on a side.
- dimB: size. The second size, for Rectangle, Prism and a hexagon with sides of two lengths.

Form 2: `(hex [<poly> | {<sides> ..}])` By outline.

- poly: (poly ...). The outline, as points.
- sides: list of sizes. The outline, as the lengths of its sides, clockwise.

Notes:

- (hex 5) has 5 cells on each side and 61 in all; (hex Diamond 11) is the board of Hex; (hex 3 4) has sides of 3 and 4 cells in turn.
- The size is always in cells, also with use:Vertex, which then plays on the corners of the hexagons. For play on points in a hexagon use (tri Hexagon ...).
- Hexagons stand on a corner: the neighbours of a cell are E, W, NE, NW, SE and SW, and Diagonal directions go to the six cells behind the corners. (rotate 90 (hex 5)) turns it, and N and S are then neighbours.

Examples, as board shape:

    (hex 5)
    (hex Diamond 11)
    (hex Rectangle 4 6)
    (hex Triangle 7)
    (hex 3 4)
    (hex (poly { {1 2} {1 6} {3 6} } ))
    (hex { 4 3 -1 2 3 })

## poly

Gives: polygon. Games: 27 (4 only with an option), such as board/space/group/Make Muster, board/war/leaping/lines/Kolowis Awithlaknannai, board/hunt/Go with the Floe.

An outline, as a list of points.

Form 1: `(poly {{<pts> ..} ..} [rotns:<rotns>])` With decimal numbers.

- pts: list of lists of written decimals. The points, each as {x y}, in order around it.
- rotns: whole number. How many turned copies are joined to it.

Form 2: `(poly {{<pts> ..} ..} [rotns:<rotns>])` With sizes.

- pts: list of lists of sizes. The points, each as {x y}, in order around it.
- rotns: whole number. How many turned copies are joined to it.

Notes:

- On (square ...) and (rectangle ...) with cells the lines are at whole numbers and the bottom left corner is {0 0}. With use:Vertex the points are at whole numbers from {0 0}.
- It reaches a little further than its points, by about a tenth, so that places on its line are inside.

Example, as polygon:

    (poly { { 0 0 } { 0 2.5 } { 4.75 1 } })

## quadhex

Gives: board shape. Games: 2 (1 only with an option), such as board/space/territory/Quathaxx.

A hexagon cut into squares, as for chess with three players.

Form: `(quadhex <layers> [thirds:<thirds>])`

- layers: size. Half of the number of cells on a side.
- thirds: true or false. Whether it is cut into three parts instead of six. Default: False.

Notes:

- (quadhex 4) has 96 cells.

Example, as board shape:

    (quadhex 4)

## rectangle

Gives: board shape. Games: 306 (15 only with an option), such as board/space/line/Tic-Tac-Mo, board/space/blocking/Domineering, board/race/fill/O-Pat-Kono.

Squares in rows, with two sizes. The number of rows comes first.

Form: `(rectangle <dimA> [<dimB>] [diagonals:<diagonals>])`

- dimA: size. The number of rows.
- dimB: size. The number of columns. Default: the number of rows.
- diagonals: Implied | Solid | SolidNoSplit | Alternating | Concentric | Radiating. Which diagonal lines are drawn, see square. Default: Implied.

Example, as board shape:

    (rectangle 4 6)

## regular

Gives: board shape. Games: 10, such as experimental/graph_theory/Oriath, math/graph/Sim, puzzle/planning/Jiu Zi Xian Qi.

A polygon with equal sides, or a star.

Form: `(regular [Star] <numSides>)`

- numSides: size. The number of points.

Notes:

- Star joins each point to the one on the other side instead of the next.
- Write use:Vertex. The cell inside is only there with use:Cell.

Examples, as board shape:

    (regular 3)
    (regular Star 5)

## repeat

Gives: board shape. Games: 3, such as board/war/leaping/lines/Kolowis Awithlaknannai, math/Mastermind, board/war/leaping/lines/Awithlaknan Mosona.

Repeats a shape in rows and columns.

Form: `(repeat <rows> <columns> step:{{<step> ..} ..} [<poly> | {<polys> ..}])`

- rows: size. The number of rows.
- columns: size. The number of columns.
- step: list of lists of written decimals. Two steps {x y}: from a column to the next, and from a row to the next.
- poly: (poly ...). The shape.
- polys: list of (poly ...). Several shapes.

Example, as board shape:

    (repeat 3 4 step:{{-.5 .75} {1 0}} (poly {{0 0} {0 1} {1 1} {1 0}}))

## spiral

Gives: board shape. Games: 4, such as board/war/replacement/eliminate/all/Mehen, board/race/reach/Sik, board/race/reach/Sig wa Duqqan (Houmt Taourit).

A route that winds to the middle, as in Mehen.

Form: `(spiral turns:<turns> sites:<sites> [clockwise:<clockwise>])`

- turns: size. The number of turns.
- sites: size. The number of points.
- clockwise: true or false. Whether it turns clockwise from the middle. Default: True.

Notes:

- Place 0 is the middle. It has no cells: write use:Vertex.

Example, as board shape:

    (spiral turns:4 sites:80)

## square

Gives: board shape. Games: 553 (32 only with an option), such as board/space/line/Gomoku, puzzle/deduction/Latin Square, board/space/blocking/T'uk T'uk.

Squares in rows.

Form 1: `(square [<shape>] <dim> [diagonals:<diagonals> | pyramidal:<pyramidal>])` By size.

- shape: Square | Rectangle | Diamond | Limping. The outline. Diamond stands on a corner; Limping has one column more than rows. Default: Square.
- dim: size. The number of places on a side.
- diagonals: Implied | Solid | SolidNoSplit | Alternating | Concentric | Radiating. Which diagonal lines are drawn. Default: Implied.
- pyramidal: true or false. Whether balls can lie on balls: every four points that form a square carry one more.

Form 2: `(square [<poly> | {<sides> ..}] [diagonals:<diagonals>])` By outline: sides for T31212, T33336, T33434 and T4612, points for T33434 only.

- poly: (poly ...). The outline, as points.
- sides: list of sizes. The outline, as the lengths of its sides. A list that is too short is repeated.
- diagonals: Implied | Solid | SolidNoSplit | Alternating | Concentric | Radiating. Which diagonal lines are drawn. Default: Implied.

Notes:

- diagonals: only changes boards that are played on points, because it draws lines. Implied draws none. Alternating draws one in every cell, so that lines meet in every second point, as on an Alquerque board. Solid draws both with a new point in the middle of the cell. SolidNoSplit draws both without a point. Radiating draws those from the middle of the board, Concentric those across them.
- A diagonal line makes the two points orthogonal neighbours. Without one they are Diagonal neighbours but not Adjacent.
- (square Diamond 4) has 25 cells, whatever use: says.

Examples, as board shape:

    (square 8)
    (square Diamond 4)
    (square 5 diagonals:Alternating)
    (square 4 pyramidal:True)
    (square (poly { {1 2} {1 6} {3 6} {3 4} {4 4} {4 2} }))
    (square { 4 3 -1 2 3 })

## tiling

Gives: board shape. Games: 20 (11 only with an option), such as experimental/Flowers, board/space/territory/Lotus, board/space/connection/Onyx.

Tiles of more than one shape. The digits say which shapes meet in a corner: 488 is one square and two octagons.

Form 1: `(tiling <tiling> <dimA> [<dimB>])` By size.

- tiling: TilingType word. The tiling.
- dimA: size. The size.
- dimB: size. The second size. T488 and T33344 become longer, T3636 a parallelogram; others do not take one or take no notice. Default: the first.

Form 2: `(tiling <tiling> [<poly> | {<sides> ..}])` By outline: sides for T31212, T33336, T33434 and T4612, points for T33434 only.

- tiling: TilingType word. The tiling.
- poly: (poly ...). The outline, as points.
- sides: list of sizes. The outline, as the lengths of its sides. A list that is too short is repeated.

Notes:

- The size counts the large tiles on a side. (tiling T488 4) has 25 cells: 16 octagons and 9 squares.

Examples, as board shape:

    (tiling T3636 3)
    (tiling T488 6)
    (tiling T3464 2)
    (tiling T33434 {3 3 3})

Not in this version, as board shape:

    (tiling T3636 (poly { {1 2} {1 6} {3 6} } ))
    (tiling T3636 { 4 3 -1 2 3 })
    (tiling T3464 2 3)

## tri

Gives: board shape. Games: 37 (6 only with an option), such as board/space/connection/Y (Hex), board/space/territory/Inkblots, puzzle/deduction/Tridoku.

Triangles.

Form 1: `(tri [<shape>] <dimA> [<dimB>])` By size.

- shape: TriShapeType word. The outline. Default: Triangle.
- dimA: size. The number of places on a side.
- dimB: size. The second size, for Rectangle and Prism.

Form 2: `(tri [<poly> | {<sides> ..}])` By outline.

- poly: (poly ...). The outline, as points.
- sides: list of sizes. The outline, as the lengths of its sides, clockwise.

Notes:

- With use:Vertex the points are what hexagons are with (hex ...): every point has six neighbours, and (tri Hexagon 5) has 61 points.
- Of the cells every second one stands on its head: a cell has three neighbours across a line, and twelve that touch it.

Examples, as board shape:

    (tri 8)
    (tri Hexagon 3)
    (tri Diamond 4)
    (tri (poly { {1 2} {1 6} {3 6} {3 4} } ))
    (tri { 4 3 -1 2 3 })

## wedge

Gives: board shape. Games: 53, such as board/space/line/Tsoro Yemutatu (Triangle), board/war/leaping/lines/Lau Kata Kati, board/hunt/Adugo.

A triangle of points for the arms of Alquerque boards: the tip at the top, and below it rows of three points.

Form: `(wedge <rows> [<columns>])`

- rows: size. The number of rows, with the tip.
- columns: size. The number of points in a row. Default: 3.

Notes:

- The tip is place 0. (wedge 3) is 4 wide and 2 high, so that it fits under the middle of a (square 5) played on points. It has no cells: write use:Vertex.
- Turn it with (rotate 180 ...), move it with (shift ...) and join it with (merge ...).

Examples, as board shape:

    (wedge 3)
    (merge (shift 0 2 (square 5 diagonals:Alternating)) (wedge 3))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
