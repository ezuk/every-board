A match plays several games that the app already knows and adds up their results:

```lud
(match "Best of Three"
    (players 2)
    (games {
        (subgame "Tic-Tac-Toe" next:0)
    })
    (end (if (>= (matchScore Mover) 2) (result Mover Win)))
)
```
