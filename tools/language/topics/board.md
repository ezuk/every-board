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
