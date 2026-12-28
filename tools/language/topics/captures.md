Effects that take or change pieces. They stand in `(apply ...)` of a move, in `(then ...)`, or in `apply:` of a rule like `(sow ...)`. None of them is a move by itself: for a player who takes a piece off the board as a move, use `(move Remove ...)`.

Captures by surrounding are asked after the move, from the place where it ended:

```lud
(game "Small Tafl"
    (players 2)
    (equipment {
        (board (square 7))
        (piece "Hunter" Each (move Slide Orthogonal
            (then (custodial (from (last To)) Orthogonal
                (between (max 1) if:(is Enemy (who at:(between))) (apply (remove (between))))
                (to if:(is Friend (who at:(to))))
            ))
        ))
    })
    (rules
        (start { (place "Hunter1" (sites Bottom)) (place "Hunter2" (sites Top)) })
        (play (forEach Piece))
        (end (forEach Player if:(<= (count Pieces Player) 1) (result Player Loss)))
    )
)
```
