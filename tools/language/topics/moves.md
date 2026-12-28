These rules make the moves that a player can choose from. They stand in `(play ...)` or in a piece, where `(forEach Piece)` asks for them. In a piece, the start is the place of the piece and need not be written.

What happens besides the move itself goes into `(apply ...)` of a part, for what belongs to the move such as a capture, or into `(then ...)`, for what follows. The same names without `move`, such as `(remove ...)` or `(hop ...)`, are effects: see captures.md and effects-moving.md.

Say where a move may end. A step or hop without a condition goes onto any place, also one that is taken: write `(to if:(is Empty (to)))`. A slide goes over empty places by itself, and `(to if:(is Enemy (who at:(to))) (apply (remove (to))))` lets it end on an enemy as well. A capture has to be said: a piece that lands on another without `(apply (remove (to)))` replaces it all the same, except in a game with stacks (stacks.md), where it then lies on top.

```lud
(game "Small Chess"
    (players {(player N) (player S)})
    (equipment {
        (board (square 5))
        (piece "Pawn" Each
            (or
                (move Step Forward (to if:(is Empty (to))))
                (move Step (directions {FR FL}) (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
            )
        )
        (piece "Rook" Each (move Slide Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to))))))
        (piece "King" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))
    })
    (rules
        (start {
            (place "Pawn1" (sites Row 1)) (place "Pawn2" (sites Row 3))
            (place "Rook1" {"A1" "E1"}) (place "Rook2" {"A5" "E5"})
            (place "King1" {"C1"}) (place "King2" {"C5"})
        })
        (play (forEach Piece))
        (end {
            (if (no Pieces Next "King") (result Mover Win))
            (if (no Moves Next) (result Mover Draw))
        })
    )
)
```
