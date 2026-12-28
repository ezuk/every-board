Hidden information says what a player cannot see. The rules of the game still know everything. The computer player of this app goes by what its player can see. It cannot play a game in which pieces are hidden and all players move at the same time.

```lud
(game "Blind Steps"
    (players 2)
    (equipment {
        (board (square 5))
        (piece "Spy" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))
        (piece "King" Each (move Step (to if:(is Empty (to)))))
    })
    (rules
        (start {
            (place "Spy1" {"A1" "B1" "D1" "E1"}) (place "King1" {"C1"})
            (place "Spy2" {"A5" "B5" "D5" "E5"}) (place "King2" {"C5"})
            (set Hidden What (sites Bottom) to:P2)
            (set Hidden What (sites Top) to:P1)
        })
        (play (forEach Piece))
        (end (if (no Pieces Next "King") (result Mover Win)))
    )
)
```
