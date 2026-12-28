Phases give a game parts with moves of their own. Each player is in a phase, and can be in another one than the others.

```lud
(game "Three on a Side"
    (players 2)
    (equipment {
        (board (square 3 diagonals:Alternating) use:Vertex)
        (hand Each)
        (piece "Counter" Each (move Step (to if:(is Empty (to)))))
    })
    (rules
        (start { (place "Counter" "Hand" count:3) })
        phases:{
            (phase "Placing"
                (play (move (from (handSite Mover)) (to (sites Empty))))
                (nextPhase Mover (is Empty (handSite Mover)) "Moving")
            )
            (phase "Moving" (play (forEach Piece)))
        }
        (end {
            (if (is Line 3) (result Mover Win))
            (if (no Moves Next) (result Mover Win))
        })
    )
)
```

A turn has one move. `(then (moveAgain))` gives the same player another one, and `(is Prev Mover)` tells that a move is not the first of the turn. Rules for every move of the game, such as a ban on repetition, stand in `(meta ...)`.
