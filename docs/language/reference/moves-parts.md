# The parts of a move

The parts of a move say where it starts, what it passes and where it ends. Each can have a condition (`if:`) and an effect (`(apply ...)`).

Inside them `(from)`, `(between)` and `(to)` are the places of the move that is being worked out. In `(then ...)` and in the end rules the move is over: there it is `(last From)` and `(last To)`.

## apply

Gives: apply. Games: 597 (5 only with an option), such as board/war/replacement/stalemate/Clobber, board/war/replacement/eliminate/target/Capture the Queen, board/space/territory/Paintbucket.

Says what else happens when the move is made: something is removed, a state changes and so on. It is done before the piece moves, unlike (then ...).

Form 1: `(apply if:<if>)` A condition without an effect of its own.

- if: condition. In a to part of (move Step ...), (move Leap ...), (move) and (move Add ...): the effect is only done if this is true, and the move is a choice either way. In (move Slide ...): the move is only a choice if this is true. In (move Hop ...) leave it out: with it the hop only ends where the condition of the to part fails and this one is true.

Form 2: `(apply <effect>)` Always done.

- effect: effect. What happens.

Form 3: `(apply if:<if> <effect>)` Done if the condition is true.

- if: condition. In a to part of (move Step ...), (move Leap ...), (move) and (move Add ...): the effect is only done if this is true, and the move is a choice either way. In (move Slide ...): the move is only a choice if this is true. In (move Hop ...) leave it out: with it the hop only ends where the condition of the to part fails and this one is true.
- effect: effect. What happens.

Notes:

- A piece that is captured by replacement does not need to be removed first, but (apply (remove (to))) makes it a capture that rules can see, such as (sites ToClear) or a sound. Both ways leave the same board.
- (apply (if A B C)) chooses between two effects.
- In (move Add (to (sites ...) (apply ...))) with a set of places every choice comes twice, here as in Java. Use (then ...) there.
- Several effects go into (and ...) with braces for more than two: (apply (and (remove (to)) (addScore Mover 1))).

Examples, as apply:

    (apply (remove (to)))
    (apply if:(is Enemy (who at:(to))) (remove (to)))
    (apply if:(is Mover P1))

## between (between)

Gives: between. Games: 380 (2 only with an option), such as board/space/blocking/Un, experimental/HopThrough, board/space/group/Groups.

Says something about the places between the start and the end of a slide or hop, or about the pieces that are captured by a line.

Form: `(between [before:<before>] [<range>] [after:<after>] [if:<if>] [trail:<trail>] [<effect>])`

- before: number. In a hop: how many empty places can come before the jumped row. Default: 0.
- range: range. How many places: the length of a slide, of the jumped row or of the captured line.
- after: number. In a hop: how many empty places can come after the jumped row, before the end. Default: 0.
- if: condition. What has to be on each place, which is (between) in this condition.
- trail: number. In a slide: a piece, by number, that is left on every place that is passed.
- effect: (apply ...). What happens on each place.

Notes:

- Rules that take a between part use only some of these arguments. The others change nothing.

Examples, as between:

    (between if:(is Enemy (who at:(between))) (apply (remove (between))))
    (between before:(count Rows) after:(count Rows) if:(is Enemy (who at:(between))))

## flips

Gives: flips. Games: 4, such as board/space/territory/Reversi, board/space/line/Minefield, board/war/custodial/Ludus Latrunculorum.

Makes a piece two-sided, for (flip ...): the numbers are the two values of its state.

Form: `(flips <flipA> <flipB>)`

- flipA: whole number. One state.
- flipB: whole number. The other state.

Example, as flips:

    (flips 0 1)

## from (from)

Gives: from. Games: 910 (12 only with an option), such as board/space/line/Selbia, board/space/connection/Chameleon, board/space/territory/Paintbucket.

Says where a move starts: one place or a set of places, and what has to be true there.

Form: `(from [<type>] [<region> | <loc>] [level:<level>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- region: sites. The places. Only (move ...), (move Select ...) and (fromTo ...) take a set.
- loc: number. The place. Default: (from), the piece whose moves are worked out.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.
- if: condition. What has to be true, with (from) for the place.

Notes:

- A place without a type is one of the kind the board is played on: Cell, or Vertex with use:Vertex.

Examples, as from:

    (from (last To))
    (from (last To) if:(is Occupied (from)))

## piece (piece for a move)

Gives: piece for a move. Games: 328 (3 only with an option), such as experimental/graph_theory/Windir, board/space/blocking/Domineering, board/space/line/Tic Tactics.

Names a piece, or several, for a rule that places or changes pieces.

Form: `(piece <nameComponent> | <component> | {<nameComponents> ..} | {<components> ..} [state:<state>])`

- nameComponent: text. Its full name, with the number of the player: "Disc1", or "Dot0" for a neutral piece.
- component: number. Its number, such as (id "Disc1") or (mover) for the first piece of the player.
- nameComponents: list of texts. Several names.
- components: list of numbers. Several numbers.
- state: number. The state that the piece gets. Default: 0.

Notes:

- For the piece of whoever moves write (piece (id "Disc" Mover)). A name without its number, (piece "Disc"), is no piece: the move does not exist, and nothing tells you. Only (promote ...) and (move Promote ...) want it so, with a role such as Mover behind the piece.

Examples, as piece for a move:

    (piece "Disc1")
    (piece {"Disc1" "King1"})
    (piece (id "Disc" Mover) state:1)

## player (player for a move)

Gives: player for a move. Games: 67, such as board/race/fill/Bajr, board/war/replacement/eliminate/all/Triad, board/race/reach/Zonesh.

Names a player by number, for a rule that needs one.

Form: `(player <index>)`

- index: number. The number, such as (mover), (next) or 2.

Examples, as player for a move:

    (player (mover))
    (player 2)

## then

Gives: then. Games: 970 (10 only with an option), such as board/space/group/Spao, board/space/blocking/Snailtrail, board/space/connection/Master Y.

Says what happens after a move: captures, scores, another turn. In it (last To) is where the move ended and (last From) where it started.

Form: `(then <moves> [applyAfterAllMoves:<applyAfterAllMoves>])`

- moves: effect. What happens. Several effects go into (and ...), with braces for more than two.
- applyAfterAllMoves: true or false. In a game with moves at the same time: wait until all moves are made. Default: False.

Notes:

- The move is already made: what was captured by replacement is gone, and (to) and (from) are no longer the places of the move. Write (last To) and (last From).
- Every move that is found in it is done, one after the other: (then (forEach Site ... (remove (site)))) removes them all.
- These rules lose a (then ...) that stands inside them, as in Java: surround, directional, set NextPlayer, set Counter, set Pot, set Pending, trigger, max, forEach Player, firstMoveOnTrack, avoidStoredState. Put what follows around them with (and ...).

Example, as then:

    (then (moveAgain))

## to (to)

Gives: to. Games: 1218, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

Says where a move ends: which places are allowed and what happens there.

Form: `(to [<type>] [<region> | <loc>] [level:<level>] [<rotations>] [if:<if>] [<effect>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- region: sites. The places. Rules that go in a direction, such as (move Step ...), ignore them.
- loc: number. The place.
- level: number. The height in a stack where the piece goes, counted from 0 at the bottom. Default: on top.
- rotations: (rotations ...). The directions that the piece can have after the move, each a choice of its own.
- if: condition. What has to be true, with (to) for the place. In a slide: where it can stop on top of the empty places.
- effect: (apply ...). What happens there, before the piece arrives.

Examples, as to:

    (to if:(is Empty (to)))
    (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
