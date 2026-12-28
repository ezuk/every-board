# Changing and joining boards

Rules that take a shape and give another, inside `(board ...)`. Positions are measured with the points of the shape: `(square 4)` for cells has its points at 0 to 4 in both directions, and `(shift 3 0 ...)` moves a shape three squares to the right.

After joining and cutting, places keep the numbers they got, which may be out of order: put `(renumber ...)` around the whole if the numbers matter. Look at the result before writing rules with numbers or coordinates.

## add (board shape)

Gives: board shape. Games: 77 (6 only with an option), such as board/space/blocking/Pong Hau K'i, board/space/line/Nzengue (Small), board/hunt/Hund efter Hare (Vendsyssel).

Adds points, lines and cells to a shape.

Form: `(add [<graph>] [vertices:{{<vertices> ..} ..}] [edges:{{{<edges> ..} ..} ..} | edges:{{<edges> ..} ..}] [edgesCurved:{{{<edgesCurved> ..} ..} ..}] [cells:{{{<cells> ..} ..} ..} | cells:{{<cells> ..} ..}] [connect:<connect>])`

- graph: board shape. The shape. Default: nothing.
- vertices: list of lists of decimal numbers. The points to add, each as {x y}.
- edges: list of lists of decimal numbers. The lines to add.
- edges: list of lists of sizes. The lines to add.
- edgesCurved: list of lists of decimal numbers. Curved lines, each with four pairs: both ends, and the direction in which the line leaves each end.
- cells: list of lists of decimal numbers. The cells to add.
- cells: list of lists of sizes. The cells to add.
- connect: true or false. Whether the points of vertices: are joined to all points about as near as the points of the shape are to each other. Default: False.

Notes:

- edges: takes places, {{x y} {x y}} for a line, or the numbers of points, {a b}. cells: takes the corners of a cell in the same two ways. Points that are not there yet are added.
- Give the corners of a cell clockwise, as in the examples. The other way round the new cell has no neighbours, and takes them from the cell beside it. With numbers of points the lines around it have to be there already, with places they are added.
- The parts are done in this order: curved lines, points, lines, cells.
- New points get the next numbers. (renumber ...) puts all in order.

Examples, as board shape:

    (add (square 4) vertices:{ {1 2} })
    (add edges:{ {{0 0} {1 1}} })
    (add (square 4) cells:{ {{1 1} {1 2} {3 2} {3 1}} })
    (add (square 2) edgesCurved:{ {{0 0} {1 0} {1 2} {-1 2}} })

## clip

Gives: board shape. Games: 1, such as board/space/connection/Fractal.

Takes away the points inside an outline, with the lines and cells that need them. It is the opposite of (keep ...).

Form: `(clip <graph> <poly>)`

- graph: board shape. The shape.
- poly: (poly ...). The outline.

Notes:

- Java's comment says that it clips the graph to the shape, but here as in Java what is inside goes.
- Curved lines become straight.

Example, as board shape:

    (clip (square 4) (poly { { 1 1 } { 1 3 } { 4 0 } }))

## complete

Gives: board shape. Games: 4, such as experimental/graph_theory/Oriath, math/graph/Sim, experimental/graph_theory/Windir.

Joins every point to every other.

Form: `(complete <graph> [eachCell:<eachCell>])`

- graph: board shape. The shape.
- eachCell: true or false. Whether only the points of each cell are joined. Default: False.

Examples, as board shape:

    (complete (hex 1))
    (complete (hex 3) eachCell:True)

## dual

Gives: board shape. Games: 14 (5 only with an option), such as experimental/Flowers, board/space/group/Meridians, board/space/connection/ConHex.

Puts a point in the middle of each cell and joins those whose cells share a line.

Form: `(dual <graph>)`

- graph: board shape. The shape.

Notes:

- Write use:Vertex, unless the new cells are wanted.

Example, as board shape:

    (dual (square 5))

## hole

Gives: board shape. Games: 14, such as board/race/escape/Royal Game of Ur, board/war/replacement/eliminate/all/Udat Pagada, board/race/reach/Pasit.

Takes away the cells whose middle is inside an outline.

Form: `(hole <graph> <poly>)`

- graph: board shape. The shape.
- poly: (poly ...). The outline.

Notes:

- For play on cells. The points of the cells stay.
- The cells that are left are numbered anew without gaps, but keep their names: in a (square 4) without its middle, "D2" is place 5.

Example, as board shape:

    (hole (square 8) (poly { { 2.5 2.5 } { 2.5 5.5 } { 4.5 5.5 } { 4.5 4.5 } {5.5 4.5 } { 5.5 2.5 } }))

## intersect

Gives: board shape. Games: 2, such as board/space/line/Pentalath, board/space/connection/Bipod.

The points and lines that all the shapes have.

Form 1: `(intersect <graphA> <graphB>)` Of two.

- graphA: board shape. The first shape.
- graphB: board shape. The second shape.

Form 2: `(intersect {<graphs> ..})` Of several.

- graphs: list of board shapes. The shapes.

Examples, as board shape:

    (intersect (square 4) (rectangle 2 5))
    (intersect { (rectangle 6 2) (square 4) (rectangle 7 2) })

## keep

Gives: board shape. Games: 5 (1 only with an option), such as board/hunt/Go with the Floe, board/space/connection/Onyx, board/race/fill/Camelot.

Takes away the points outside an outline, with the lines and cells that need them.

Form: `(keep <graph> <poly>)`

- graph: board shape. The shape.
- poly: (poly ...). The outline.

Notes:

- Curved lines become straight.

Example, as board shape:

    (keep (square 4) (poly { { 1 1 } { 1 3 } { 4 0 } }))

## makeFaces

Gives: board shape. Games: 1, such as board/hunt/Bagh Guti.

Works out the cells from the lines again.

Form: `(makeFaces <graph>)`

- graph: board shape. The shape.

Example, as board shape:

    (makeFaces (square 5))

## merge

Gives: board shape. Games: 149, such as experimental/graph_theory/Nedilmarth, board/space/line/Agilidade, board/war/leaping/lines/Lau Kata Kati.

Joins shapes. Points at the same place become one.

Form 1: `(merge <graphA> <graphB> [connect:<connect>])` Of two.

- graphA: board shape. The first shape.
- graphB: board shape. The second shape.
- connect: true or false. Whether points of the shapes that are about one step from each other are joined by a line. Default: False.

Form 2: `(merge {<graphs> ..} [connect:<connect>])` Of several.

- graphs: list of board shapes. The shapes.
- connect: true or false. Whether points of the shapes that are about one step from each other are joined by a line. Default: False.

Notes:

- Move the parts with (shift ...) first. A (square 3) that is played on points is 2 wide.
- The points of the first shape come first in the numbers. (renumber (merge ...)) puts them in order from the bottom left.

Examples, as board shape:

    (merge (square 5 diagonals:Alternating) (shift 0 4 (square 5 diagonals:Alternating)))
    (merge { (rectangle 6 2) (square 4) (rectangle 7 2) })

## remove (board shape)

Gives: board shape. Games: 93 (17 only with an option), such as board/space/blocking/Tugul Shodra, board/space/line/Nzengue (Small), board/hunt/Hund efter Hare (Vendsyssel).

Takes away points, lines and cells.

Form 1: `(remove <graph> [cells:{{{<cells> ..} ..} ..} | cells:{<cells> ..}] [edges:{{{<edges> ..} ..} ..} | edges:{{<edges> ..} ..}] [vertices:{{<vertices> ..} ..} | vertices:{<vertices> ..}] [trimEdges:<trimEdges>])` The parts that are named.

- graph: board shape. The shape.
- cells: list of lists of written decimals. The cells to take away.
- cells: list of sizes. The cells to take away.
- edges: list of lists of written decimals. The lines to take away.
- edges: list of lists of sizes. The lines to take away.
- vertices: list of lists of written decimals. The points to take away.
- vertices: list of sizes. The points to take away.
- trimEdges: true or false. Whether lines without a cell go as well when cells are taken away. Default: True.

Form 2: `(remove <graph> <poly> [trimEdges:<trimEdges>])` All points inside an outline, with what needs them.

- graph: board shape. The shape.
- poly: (poly ...). The outline inside which all points go.
- trimEdges: true or false. Whether lines without a cell go as well when cells are taken away. Default: True.

Notes:

- cells: takes numbers, or the corners of each cell. edges: takes pairs of points, by number or by place. vertices: takes numbers or places.
- Cells go first, then lines, then points. The numbers in one list are those from before; those of the next list are not, because what is left is numbered anew. Use one kind, or one (remove ...) inside another.
- The name of a place that is gone is left out of (sites {"B1" ...}) without a word.

Examples, as board shape:

    (remove (square 4) vertices:{ { 0.0 3.0 } { 0.5 2 } })
    (remove (square 4) cells:{ 0 1 2 } edges:{ {0 1} {1 2} } vertices:{ 1 4 })
    (remove (square 8) (poly { { 2.5 2.5 } { 2.5 5.5 } { 4.5 5.5 } { 4.5 4.5 } {5.5 4.5 } { 5.5 2.5 } }))

## renumber

Gives: board shape. Games: 14 (5 only with an option), such as board/war/leaping/lines/Game of Solomon, board/space/pattern/Archworm, board/war/replacement/checkmate/xiangqi/Xiang Hex.

Numbers the places in order, from the left to the right and from the bottom up.

Form: `(renumber [<siteTypeA>] [<siteTypeB>] [<siteTypeC>] <graph>)`

- siteTypeA: Vertex | Edge | Cell. The first kind of place. Without one all kinds are numbered. Default: that of the board.
- siteTypeB: Vertex | Edge | Cell. The second kind of place. Default: that of the board.
- siteTypeC: Vertex | Edge | Cell. The third kind of place. Default: that of the board.
- graph: board shape. The shape.

Notes:

- Needed after (merge ...), (add ...) and (rotate ...) if the numbers matter, as for tracks.

Examples, as board shape:

    (renumber (merge (rectangle 2 5) (square 5)))
    (renumber Vertex (merge (rectangle 2 5) (square 5)))

## rotate

Gives: board shape. Games: 104 (8 only with an option), such as board/space/line/Yavalath, board/space/blocking/Dodo, experimental/YavaGo.

Turns a shape about its middle, against the clock.

Form: `(rotate <degreesFn> <graph>)`

- degreesFn: decimal number. By how many degrees.
- graph: board shape. The shape.

Notes:

- The places keep their numbers, but the directions are those after the turn: after (rotate 90 (hex 5)) a cell has neighbours in N and S. (renumber (rotate ...)) numbers them from the bottom left again.

Examples, as board shape:

    (rotate 90 (hex 5))
    (rotate 45 (square 5))

## scale

Gives: board shape. Games: 39, such as board/space/line/Score Four, experimental/graph_theory/Nedilmarth, board/hunt/Hund efter Hare (Vendsyssel).

Stretches a shape.

Form: `(scale <scaleX> [<scaleY>] [<scaleZ>] <graph>)`

- scaleX: decimal number. How many times as wide.
- scaleY: decimal number. How many times as high. Default: scaleX.
- scaleZ: decimal number. How many times as deep. Default: 1.
- graph: board shape. The shape.

Examples, as board shape:

    (scale 2 (square 5))
    (scale 2 3.5 (square 5))

## shift

Gives: board shape. Games: 155, such as experimental/graph_theory/Nedilmarth, board/space/line/Pentalath, board/war/leaping/lines/Lau Kata Kati.

Moves a shape.

Form: `(shift <dx> <dy> [<dz>] <graph>)`

- dx: decimal number. How far to the right.
- dy: decimal number. How far up.
- dz: decimal number. How far to the front. Default: 0.
- graph: board shape. The shape.

Notes:

- Only useful for a part of (merge ...), (union ...) or (intersect ...).

Example, as board shape:

    (shift 0 2 (square 5))

## skew

Gives: board shape. Games: 2, such as board/space/line/Score Four, board/space/line/Agilidade.

Slants a shape.

Form: `(skew <amount> <graph>)`

- amount: written decimal. How far. 1 makes 45 degrees.
- graph: board shape. The shape.

Example, as board shape:

    (skew .5 (square 5))

## splitCrossings

Gives: board shape. Games: 8, such as puzzle/planning/Jiu Zi Xian Qi, board/hunt/Hyvn aetter Hare, board/war/leaping/lines/Game of Solomon.

Puts a point wherever two lines cross.

Form: `(splitCrossings <graph>)`

- graph: board shape. The shape.

Example, as board shape:

    (splitCrossings (merge (rectangle 2 5) (square 5)))

## subdivide

Gives: board shape. Games: 3, such as experimental/graph_theory/Windir, board/space/connection/Onyx, experimental/graph_theory/Onek Rong.

Cuts every cell into triangles that meet in its middle.

Form: `(subdivide <graph> [min:<min>])`

- graph: board shape. The shape.
- min: size. Only cells with at least so many sides. Default: 1.

Example, as board shape:

    (subdivide (tiling T3464 2) min:6)

## trim

Gives: board shape. Games: 15 (6 only with an option), such as board/space/pattern/Archworm, board/race/reach/There and Back, experimental/Morpharaoh.

Takes away points without lines, and lines that hang loose.

Form: `(trim <graph>)`

- graph: board shape. The shape.

Example, as board shape:

    (trim (dual (square 5)))

## union (board shape)

Gives: board shape. Games: 7, such as board/space/line/Notakto, puzzle/deduction/Hoshi, math/hand/Rock-Paper-Scissors.

Puts shapes side by side as separate boards, even where they overlap.

Form 1: `(union <graphA> <graphB> [connect:<connect>])` Of two.

- graphA: board shape. The first shape.
- graphB: board shape. The second shape.
- connect: true or false. Whether points that are near are joined. Default: False.

Form 2: `(union {<graphs> ..} [connect:<connect>])` Of several.

- graphs: list of board shapes. The shapes.
- connect: true or false. Whether points that are near are joined. Default: False.

Notes:

- Points at the same place stay two points without a line between them. Usually (merge ...) is wanted.
- The numbers of the second shape follow those of the first.

Examples, as board shape:

    (union (square 5) (square 3))
    (union { (rectangle 6 2) (square 4) (rectangle 7 2) })

## layers

Gives: board shape. Not in this version: a file that uses it is refused.

Puts several copies of a shape on top of each other.

Form: `(layers <layers> <graph>)`

- layers: size. The number of copies.
- graph: board shape. The shape.

Not in this version, as board shape:

    (layers 3 (square 3))

## recoordinate

Gives: board shape. Not in this version: a file that uses it is refused.

Names the places anew.

Form: `(recoordinate [<siteTypeA>] [<siteTypeB>] [<siteTypeC>] <graph>)`

- siteTypeA: Vertex | Edge | Cell. First site type to recoordinate (Vertex/Edge/Cell). Default: that of the board.
- siteTypeB: Vertex | Edge | Cell. Second site type to recoordinate (Vertex/Edge/Cell). Default: that of the board.
- siteTypeC: Vertex | Edge | Cell. Third site type to recoordinate (Vertex/Edge/Cell). Default: that of the board.
- graph: board shape. The shape.

Not in this version, as board shape:

    (recoordinate (merge (rectangle 2 5) (square 5)))
    (recoordinate Vertex (merge (rectangle 2 5) (square 5)))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
