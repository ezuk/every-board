In sowing games the seeds of a hole are dropped one by one along a track. The board has the track, the number of seeds in a hole is `(count at:...)`, and all seeds are one shared piece.

```lud
(game "Small Sowing"
    (players 2)
    (equipment {
        (mancalaBoard 2 6 store:None (track "Track" "0,E,N,W" loop:True))
        (regions P1 (sites Bottom))
        (regions P2 (sites Top))
        (piece "Seed" Shared)
        (hand Each)
    })
    (rules
        (start (set Count 4 to:(sites Track)))
        (play
            (move Select
                (from (sites Mover) if:(> (count at:(from)) 0))
                (then
                    (sow
                        if:(and (is In (to) (sites Next)) (or (= (count at:(to)) 2) (= (count at:(to)) 3)))
                        apply:(fromTo (from (to)) (to (handSite Mover)) count:(count at:(to)))
                        includeSelf:False
                        backtracking:True
                    )
                )
            )
        )
        (end (if (no Moves Next) (byScore {(score P1 (count Cell at:(handSite P1))) (score P2 (count Cell at:(handSite P2)))})))
    )
)
```

`(mancalaBoard 2 6)` without `store:None` has a store at each end that is place 0 and place 13, and all numbers of holes move up by one.
