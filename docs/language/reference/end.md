# Endings and scores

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

## byScore

Gives: result. Games: 211 (2 only with an option), such as board/space/group/Spao, board/space/territory/Inkblots, board/sow/two_rows/Wari.

Ends the game: the player with the highest score wins, and equal scores share a rank.

Form: `(byScore [{<finalScore> ..}] [misere:<misere>])`

- finalScore: list of (score ...). Scores to set first, one for each player.
- misere: condition. True: the lowest score wins. Default: False.

Notes:

- It needs scores: from (addScore ...) or (set Score ...) during the game, or worked out here for each player.

Examples, as result:

    (byScore)
    (byScore {(score P1 (count Pieces P1)) (score P2 (count Pieces P2))})

## end

Gives: end. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

Says when the game ends and who wins. The rules are asked after every move, in order.

Form: `(end <endRule> | {<endRules> ..})`

- endRule: end rule. One rule.
- endRules: list of end rules. Several rules.

Notes:

- They are asked after the move and before the turn passes on: Mover is the player who has just moved, Next the one who would move next. A player who cannot move loses with (if (no Moves Next) (result Next Loss)).
- With two players a win for one is a loss for the other. With more, a win or loss only takes that player out and the others play on until one is left.
- The first rule that gives a player a result counts for that player.
- Without a rule for it a game is a draw when all players pass in turn, after 1,250 turns for each player, or after 10,000 moves.
- If nothing is set up and the very first move is a pass, the game ends as a draw at once, here as in Java.

Examples, as end:

    (end (if (is Line 3) (result Mover Win)))
    (end {(if (is Line 3) (result Mover Win)) (if (is Full) (result Mover Draw))})

## forEach (end rule)

Gives: end rule. Games: 86 (1 only with an option), such as board/space/connection/Three-Player Hex, board/war/leaping/lines/Ratti-Chitti-Bakri, board/space/line/Splade.

Asks an end rule for every player, or for every track, and gives each its result.

Form: `(forEach [<type> | Track] if:<if> <result>)`

- type: RoleType word. NonMover: all players but the one who moved. Any other word: all players. Default: all players.
- if: condition. The condition, with Player or (player) for the player.
- result: result. The result, with Player for the player.

Examples, as end rule:

    (forEach Player if:(no Pieces Player) (result Player Loss))
    (forEach NonMover if:(is Blocked Player) (result Player Loss))

## if (end rule)

Gives: end rule. Games: 1223, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

Ends the game with a result when a condition is true.

Form: `(if <test> [<sub> | {<subs> ..}] [<result>])`

- test: condition. The condition.
- sub: (if ...). A further rule, asked only when the condition is true.
- subs: list of (if ...). Several further rules, of which the first that is true counts.
- result: result. The result, or the one that is left when no further rule is true.

Notes:

- A (byScore ...) or (payoffs ...) as the result that is left after further rules is not counted, here as in Java: write it as a further rule of its own, (if True (byScore)).

Examples, as end rule:

    (if (no Moves Next) (result Next Loss))
    (if (all Passed) {(if (> (score P1) (score P2)) (result P1 Win)) (if (> (score P2) (score P1)) (result P2 Win))} (result Mover Draw))

## payoff

Gives: payoff. No game uses it.

The payoff of a player in (payoffs ...).

Form: `(payoff <role> <payoff>)`

- role: RoleType word. The player.
- payoff: decimal number. The payoff.

Example, as payoff:

    (payoff P1 5.5)

## payoffs

Gives: result. No game uses it.

Ends the game: the player with the highest payoff wins. Payoffs are decimal numbers.

Form: `(payoffs {<finalPayoffs> ..})`

- finalPayoffs: list of (payoff ...). The payoff of each player.

Example, as result:

    (payoffs {(payoff P1 5.5) (payoff P2 1.2)})

## result

Gives: result. Games: 1116 (4 only with an option), such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

The result of a player or of everybody.

Form: `(result <who> <result>)`

- who: RoleType word. The player: Mover, Next, P1, All and so on, or a team such as Team1 or TeamMover.
- result: Win | Loss | Draw | Tie | Abandon | Crash. Win, Loss or Draw. A Draw ends the game for everybody who has no result yet. Tie ends the game without any ranks: use Draw.

Notes:

- (result Mover Draw) and (result All Draw) are the same.
- For teams only Win works: (result Team1 Loss) does nothing. Let the other team win instead.

Examples, as result:

    (result Mover Win)
    (result Next Loss)
    (result Mover Draw)

## score (score)

Gives: score. Games: 134 (1 only with an option), such as board/space/territory/Inkblots, board/space/group/Omega, board/sow/two_rows/Wari.

The final score of a player in (byScore ...).

Form: `(score <role> <score>)`

- role: RoleType word. The player.
- score: number. The score.

Example, as score:

    (score P1 (count Pieces P1))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
