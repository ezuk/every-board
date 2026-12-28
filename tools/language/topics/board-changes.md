Rules that take a shape and give another, inside `(board ...)`. Positions are measured with the points of the shape: `(square 4)` for cells has its points at 0 to 4 in both directions, and `(shift 3 0 ...)` moves a shape three squares to the right.

After joining and cutting, places keep the numbers they got, which may be out of order: put `(renumber ...)` around the whole if the numbers matter. Look at the result before writing rules with numbers or coordinates.
