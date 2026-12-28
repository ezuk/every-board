A puzzle for one player, in which every place gets a value and all rules have to hold at the end. Its play is `(play (satisfy {...}))`. A puzzle with moves, such as peg solitaire, is an ordinary game for one player.

```lud
(game "Small Sudoku"
    (players 1)
    (equipment {
        (board (square 4) (values Cell (range 1 4)))
        (regions {Columns Rows})
        (regions { (sites {0 1 4 5}) (sites {2 3 6 7}) (sites {8 9 12 13}) (sites {10 11 14 15}) })
    })
    (rules
        (start (set { {0 1} {6 2} {9 3} {15 4} }))
        (play (satisfy (all Different)))
        (end (if (is Solved) (result P1 Win)))
    )
)
(metadata (graphics { (board Style Sudoku) }))
```
