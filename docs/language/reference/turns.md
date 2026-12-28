# Phases, turns and repetition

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

## automove

Gives: rule for every move. Games: 1, such as board/space/connection/Trax.

Fills by itself every place that only one move is left for, after each move, as in Trax.

Form: `(automove)`

Example, as rule for every move:

    (automove)

## gravity

Gives: rule for every move. Games: 5, such as board/space/pattern/Spyramid, board/space/connection/Spought, board/space/line/Spline+.

Lets balls roll down after each move, on boards of balls on balls, until each lies on other balls or on the ground.

Form: `(gravity [PyramidalDrop])`

Example, as rule for every move:

    (gravity)

## meta

Gives: meta. Games: 63 (5 only with an option), such as board/space/line/Broken Line, board/space/connection/Hex, board/space/blocking/Un.

Rules about all moves of the game: the pie rule, positions that may not come back, what passing does.

Form: `(meta {<rules> ..} | <rule>)`

- rules: list of rules for every move. Several rules.
- rule: rule for every move. One rule.

Notes:

- It stands first in (rules ...), before (start ...).

Examples, as meta:

    (meta (swap))
    (meta {(swap) (no Repeat)})

## nextPhase

Gives: next phase. Games: 354 (5 only with an option), such as board/space/line/Ngrin, board/space/blocking/Un, board/space/connection/Master Y.

Goes on to another phase when a condition is true after a move.

Form: `(nextPhase [<role> | <indexPlayer>] [<cond>] [<phaseName>])`

- role: RoleType word. Who changes phase: Mover for the player who just moved, P1, P2 or, without it, everybody.
- indexPlayer: (player ...). Who changes phase, by number.
- cond: condition. When. Default: after the first move.
- phaseName: text. The phase to go to. Default: the next one in the list, and after the last the first.

Notes:

- The condition is asked after the move and before the turn passes on, so Mover is still the player who moved and Next the one who moves next.
- Write the name when the rule is for everybody. Without a name and a player, the players can end up in different phases, here as in Java.

Examples, as next phase:

    (nextPhase Mover (is Empty (handSite Mover)) "Movement")
    (nextPhase (= (count Moves) 10) "Movement")

## no Repeat

Gives: rule for every move. Games: 13, such as board/space/territory/BlooGo, experimental/YavaGo, board/space/connection/Gonnect.

Forbids moves that bring back a position.

Form: `(no Repeat [<repetitionType>])`

- repetitionType: SituationalInTurn | PositionalInTurn | Positional | Situational. Positional: the same pieces on the same places. Situational: with the same player to move as well. With InTurn: only positions of the same turn count. Default: Positional.

Notes:

- This is the ko rule of Go in its strict form. To end the game instead when a position comes back, use (is Repeat ...) in the end rules.

Examples, as rule for every move:

    (no Repeat)
    (no Repeat Situational)

## passEnd

Gives: rule for every move. Games: 7, such as board/war/replacement/eliminate/all/Tank Tactics, experimental/Dogtown Clans, board/space/connection/Bide.

Says what happens when all players pass in turn. Without it the game is a draw then.

Form: `(passEnd <type>)`

- type: Draw | NoEnd. NoEnd: the game goes on. Draw: a draw.

Notes:

- With it, end rules with (all Passed) can decide the game, as at the end of Go. They are asked before the draw, so a rule such as (if (all Passed) (byScore)) also works without it.

Example, as rule for every move:

    (passEnd NoEnd)

## phase (phase)

Gives: phase. Games: 364 (4 only with an option), such as board/space/line/Ngrin, board/space/blocking/Un, board/space/connection/Master Y.

A part of the game with moves of its own, such as placing pieces first and moving them later. Each player is in a phase; all begin in the first one.

Form: `(phase <name> [<role>] [<mode>] <play> [<end>] [<nextPhase> | {<nextPhases> ..}])`

- name: text. Its name, for (nextPhase ...).
- role: RoleType word. The player whose phase it is at the start. Default: the first phase in the list is that of everybody.
- mode: mode. How turns go in this phase. Leave it out: the mode of the game counts.
- play: (play ...). The moves.
- end: (end ...). End rules that are asked only in this phase, before those of the whole game.
- nextPhase: next phase. When to go on to another phase.
- nextPhases: list of next phase. Several of them. The first that is true counts.

Notes:

- Phases go into the rules like this: (rules (start ...) phases:{(phase ...) (phase ...)} (end ...)). A phase without next phase lasts to the end of the game.
- After each move every player's phase is checked, not only that of the one who moved.

Examples, as phase:

    (phase "Movement" (play (forEach Piece)))
    (phase "Placement" (play (move (from (handSite Mover)) (to (sites Empty)))) (nextPhase Mover (is Empty (handSite Mover)) "Movement"))

## pin

Gives: rule for every move. Games: 5, such as board/space/pattern/Spyramid, board/space/connection/Spought, board/space/line/Spline+.

Forbids to take away or move a ball that carries more than one other, on boards of balls on balls.

Form: `(pin SupportMultiple)`

Example, as rule for every move:

    (pin SupportMultiple)

## swap

Gives: rule for every move. Games: 38 (5 only with an option), such as board/space/line/Broken Line, board/space/connection/Hex, board/space/blocking/Un.

The pie rule: the second player can take over the side of the first player instead of making a first move.

Form: `(swap)`

Notes:

- The choice comes once, at the first move of the last player.

Example, as rule for every move:

    (swap)

## no Suicide

Gives: rule for every move. Not in this version: a file that uses it is refused.

Forbids moves that lose the game at once.

Form: `(no Suicide)`

Not in this version, as rule for every move:

    (no Suicide)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
