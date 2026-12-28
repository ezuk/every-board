Start rules stand in `(start {...})` before the play and are done once, in order. Pieces are named with the number of their player: "Pawn1", "Pawn2". Without start rules the board is empty.

A piece can only stand in a hand that the equipment has. To give each player pieces to bring in, write `(hand Each)` and `(place "Stone1" "Hand1" count:9)`, or let `(move Add ...)` take new pieces out of nowhere.
