End rules are asked after every move, while the turn still belongs to the player who moved. So `Mover` is the one who has just moved and `Next` the one who would move now. "A player who cannot move loses" is `(if (no Moves Next) (result Next Loss))`.

Check that every way to end in the rulebook has a rule, also the draw. A game that cannot end by its rules runs until the limit of turns.

```lud
(game "Fill and Count"
    (players 2)
    (equipment { (board (hex 3)) (piece "Disc" Each) })
    (rules
        (play (move Add (to (sites Empty)) (then (addScore Mover (count Sites in:(intersection (sites Around (last To)) (sites Occupied by:Mover)))))))
        (end (if (is Full) (byScore)))
    )
)
```
