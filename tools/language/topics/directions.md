Directions are words. Some belong to the board (`N`, `Orthogonal`, `Diagonal`, `Adjacent`), some to the piece (`Forward`, `FL`), which need a player or piece that faces somewhere: `(players {(player N) (player S)})`.

On a square board of cells `Adjacent` is all eight neighbours, `Orthogonal` the four across a side and `Diagonal` the four at the corners. Most rules take `Adjacent` if nothing is written, so moves and lines include the diagonals unless you say otherwise.

On a square board played on points, `(board (square 9) use:Vertex)`, `Adjacent` is only the points that a line leads to, which is four of them. There `(is Line 5)` does not count a diagonal row, and `(move Step ...)` and `(move Slide ...)` go along the lines. Write `All` for all eight: `(is Line 5 All)`. With `(square 9 diagonals:Alternating)` and on boards with a `(wedge ...)` the slanting lines that are drawn count as lines, so leave the direction out there: `All` also goes to points that no line leads to. The line of `describe` that begins with "Orthogonal is" shows what counts.

On hexagons `N`, `NE` and the like are not what they seem: `(hex 5)` has the neighbours `E`, `W`, `NNE`, `NNW`, `SSE` and `SSW`. See AbsoluteDirection below.

One word stands alone, `(move Step Forward ...)`. Several of the piece need `(directions {Forward Backward})`.
