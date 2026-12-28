# Sowing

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

## sow

Gives: effect. Games: 210, such as board/sow/two_rows/Waurie, puzzle/planning/Chuka, board/sow/other/Sowing.

Takes the pieces from a place and drops them one by one on the places that follow on a track, as in Mancala games. Then it can capture. It is what follows after the choice of a hole: (move Select (from (sites Mover) if:(< 0 (count at:(from)))) (then (sow))).

Form: `(sow [<type>] [<start>] [count:<count>] [numPerHole:<numPerHole>] [<trackName>] [owner:<owner>] [if:<if>] [sowEffect:<sowEffect>] [apply:<apply>] [includeSelf:<includeSelf>] [origin:<origin>] [skipIf:<skipIf>] [backtracking:<backtracking> | forward:<forward>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- start: number. Where the pieces come from. Default: (last To).
- count: number. How many are sown. Default: all pieces at the start.
- numPerHole: number. How many go on each place. Default: 1.
- trackName: text. The track to follow, by name. Default: the first one of the board.
- owner: number. Whose track, by the number of the player. Its name has to contain the given name.
- if: condition. Whether something is captured, asked after the sowing with (to) for the last place. Default: True.
- sowEffect: moves. Another effect for each place where pieces are dropped, with (to) for the place.
- apply: effect. The capture. Without it nothing is captured, and if, backtracking and forward do nothing.
- includeSelf: true or false. False to skip the start when the sowing comes round to it. Default: True.
- origin: condition. True to drop the first piece on the start. Default: False.
- skipIf: condition. Which places are skipped, with (to) for the place.
- backtracking: condition. After a capture, go back place by place and capture again while this and the condition of if: are true.
- forward: condition. After a capture, go on place by place and capture again while this and the condition of if: are true.

Notes:

- The board needs a track: mancalaBoard takes one, such as (mancalaBoard 2 6 store:None (track "Track" "0,E,N,W" loop:True)), or with stores, where the holes begin at 1, (mancalaBoard 2 6 (track "Track" "1,E,N,W" loop:True)). For a sowing that goes round it has to have loop:True.
- In if: and apply: use (to) for the last place, not (last To), which is still the place that was chosen. The next move of the turn, the end rules and (nextPhase ...) get it with the definition "LastHoleSowed". In the (then ...) of the sowing that is still the chosen hole: store it there with apply:(and (set Var "last" (to)) ...) and read (var "last").
- Captured pieces are moved with (fromTo (from (to)) (to (handSite Mover)) count:(count at:(to))) or (to (mapEntry (mover))) for a store.
- The holes are points, not cells. The seeds in a hand are counted with (count Cell at:(handSite Mover)); without Cell the answer is 0.
- To sow on with the pieces of the last hole (relay sowing), let the player move again with apply:(if (> (count at:(to)) 1) (moveAgain)), and let the next move start there: (move Select (from (if ("SameTurn") ("LastHoleSowed") (sites Mover)) if:(< 0 (count at:(from)))) (then (sow ...))).
- In a (then ...) of the sowing (to) is nothing, and a condition with it is false without a message.

Examples, as consequence:

    (sow)
    (sow (last To) count:3 includeSelf:False)
    (sow if:(and (is In (to) (sites Top)) (or (= (count at:(to)) 2) (= (count at:(to)) 3))) apply:(fromTo (from (to)) (to (handSite Mover)) count:(count at:(to))) includeSelf:False backtracking:True)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
