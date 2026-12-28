A game has a name, players, equipment and rules. This is a complete one:

```lud
(game "Five in a Row"
    (players 2)
    (equipment {
        (board (square 9))
        (piece "Stone" Each)
    })
    (rules
        (play (move Add (to (sites Empty))))
        (end (if (is Line 5) (result Mover Win)))
    )
)
```

In a turn the engine works out the list of all moves that `(play ...)` gives. The player takes one of them. Its effects are done, first those of `(apply ...)` and then those of `(then ...)`. After that the end rules are asked. If none ends the game, the turn passes to the next player.

Everything in the rules is a number to compare: a place, a player (P1 is 1, nobody is 0), a kind of piece, a state, a value. -1 stands for nothing or nowhere.
