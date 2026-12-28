Pieces, hands and dice stand in `(equipment {...})`. A piece has a name, an owner, perhaps a direction, and perhaps its moves: `(piece "Rook" Each (move Slide Orthogonal ...))`. `(forEach Piece)` in the play then gives the moves of all pieces of the player.

`(piece "Rook" Each)` makes one kind for each player, called "Rook1" and "Rook2". Start rules, `(id "Rook1")` and the `(piece "Rook1")` of a move want the name with the number. With an owner beside it the name goes without: `(id "Rook" Next)`. The piece of whoever moves is `(piece (id "Rook" Mover))`.

A piece on the board can carry a state (`(state at:...)`), a value (`(value Piece at:...)`), a rotation and a number of equal pieces (`(count at:...)`). They are 0, but the count is 1.

A piece whose name has a drawing is shown with it: see pictures.md. Any other name is shown as a counter with the name on it, and `(piece Rename ...)` in the metadata lends it a drawing.

A hand has places like the board. `(sites Hand P1)` gives them, `(handSite P1)` the first of them.
