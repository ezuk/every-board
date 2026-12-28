# Conditions: all, no, can, was and logic

Conditions that compare numbers and sets, join other conditions, or ask about all places, pieces or players. The ones that begin with `is` are in conditions-is.md. The signs have names too, which mean the same: `equals`, `notEqual`, `gt`, `ge`, `lt`, `le`.

A piece at a place is asked for by number: `(= (what at:(to)) (id "King" Next))`. A player is asked for with `(is Enemy (who at:(to)))` or `(= (who at:(to)) (mover))`.

## !=

Gives: condition. Games: 376 (4 only with an option), such as board/space/group/Omega, puzzle/planning/Chuka, board/space/line/3D Tic-Tac-Toe.

Whether two numbers, or two sets of places, are different.

Form 1: `(!= <valueA> <valueB> | <roleB>)` Two numbers, or a number and a player.

- valueA: number. The first number.
- valueB: number. The second number.
- roleB: RoleType word. A player, for the second number.

Form 2: `(!= <regionA> <regionB>)` Two sets of places.

- regionA: sites. The first set.
- regionB: sites. The second set.

Examples, as condition:

    (!= (mover) (next))
    (!= (who at:(to)) Mover)
    (!= (sites Occupied by:Mover) (sites Mover))

## <

Gives: condition. Games: 353 (7 only with an option), such as board/space/line/Connect Four, puzzle/deduction/Futoshiki, board/war/leaping/lines/Bis Gutiya.

Whether the first number is smaller than the second.

Form: `(< <valueA> <valueB>)`

- valueA: number. The first number.
- valueB: number. The second number.

Example, as condition:

    (< (mover) (next))

## <=

Gives: condition. Games: 194 (3 only with an option), such as board/space/line/Bravalath, board/space/blocking/Bamboo, board/race/reach/Center.

Whether the first number is smaller than the second or the same.

Form: `(<= <valueA> <valueB>)`

- valueA: number. The first number.
- valueB: number. The second number.

Example, as condition:

    (<= (mover) (next))

## =

Gives: condition. Games: 949 (8 only with an option), such as board/space/group/Spao, board/space/line/Shisima, board/race/fill/O-Pat-Kono.

Whether two numbers, or two sets of places, are the same.

Form 1: `(= <valueA> <valueB> | <roleB>)` Two numbers, or a number and a player.

- valueA: number. The first number.
- valueB: number. The second number.
- roleB: RoleType word. A player, for the second number.

Form 2: `(= <regionA> <regionB>)` Two sets of places, which have to be exactly the same. To ask whether a set has all of another write (= (intersection A B) B).

- regionA: sites. The first set.
- regionB: sites. The second set.

Examples, as condition:

    (= (count Pieces Next) 2)
    (= (who at:(to)) P1)
    (= (sites Occupied by:Mover) (sites Next))

## >

Gives: condition. Games: 294 (4 only with an option), such as board/space/line/Pentalath, board/sow/two_rows/Waurie, board/space/blocking/NoGo.

Whether the first number is larger than the second.

Form: `(> <valueA> <valueB>)`

- valueA: number. The first number.
- valueB: number. The second number.

Example, as condition:

    (> (mover) (next))

## >=

Gives: condition. Games: 135 (11 only with an option), such as board/race/escape/Grand Trictrac, board/space/territory/BlooGo, puzzle/planning/Knight's Tour.

Whether the first number is larger than the second or the same.

Form: `(>= <valueA> <valueB>)`

- valueA: number. The first number.
- valueB: number. The second number.

Example, as condition:

    (>= (mover) (next))

## all Different (condition)

Gives: condition. Games: 1, such as board/space/pattern/Quantik.

Whether the places of a set pass a condition and all have different pieces.

Form: `(all Different <region> if:<if>)`

- region: sites. The places.
- if: condition. The condition for each, with (site) for the place.

Notes:

- Two empty places count as the same.

Example, as condition:

    (all Different (sites Around (last To)) if:(is Occupied (site)))

## all Groups

Gives: condition. Games: 2, such as board/space/group/Symple, board/space/group/Abande.

Whether every group of connected pieces passes a condition.

Form: `(all Groups [<type>] [<directions>] [of:<of>] if:<if>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. The directions of the connection between elements in the group. Default: Adjacent.
- of: condition. Which pieces belong to groups, with (to) for the place. Default: the pieces of the player to move.
- if: condition. The condition for each group, with (sites) for its places.

Example, as condition:

    (all Groups Orthogonal if:(= 3 (count Sites in:(sites))))

## all Passed

Gives: condition. Games: 78 (3 only with an option), such as board/space/territory/Weiqi, math/graph/MaxMatch, experimental/graph_theory/Onek Rong.

Whether every player passed in the last round, one after the other.

Form: `(all Passed)`

Notes:

- In a game with one player it is true after one pass.

Example, as condition:

    (all Passed)

## all Sites

Gives: condition. Games: 346 (4 only with an option), such as board/space/blocking/First Attack, board/space/line/Tuk Tak, board/sow/two_rows/Waurie.

Whether every place of a set passes a condition.

Form: `(all Sites <region> if:<if>)`

- region: sites. The places.
- if: condition. The condition for each, with (site) for the place.

Notes:

- It is true for a set without places.
- Inside the condition write (site), not (to).

Example, as condition:

    (all Sites (sites Occupied by:Mover) if:(is In (site) (sites Top)))

## and (condition)

Gives: condition. Games: 780 (17 only with an option), such as board/space/line/Shisima, board/space/blocking/Gopher, board/hunt/Wolf and Sheep.

Whether all of the conditions are true. They are asked in order, up to the first that is not true, so put the quick ones first.

Form 1: `(and <a> <b>)` Two conditions.

- a: condition. The first condition.
- b: condition. The second condition.

Form 2: `(and {<list> ..})` Any number of conditions, in braces.

- list: list of conditions. The conditions.

Examples, as condition:

    (and (is Mover P1) (is Empty (last From)))
    (and {(is Mover P1) (is Empty (last From)) (not (is Pending))})

## can Move

Gives: condition. Games: 302 (13 only with an option), such as board/space/blocking/NoGo, board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/leaping/lines/Sumi Naga Game (War).

Whether a rule for moves finds any move now.

Form: `(can Move <moves>)`

- moves: moves. The moves.

Notes:

- After a jump: (then (if (can Move (hop (from (last To)) ...)) (moveAgain))).

Examples, as condition:

    (can Move (forEach Piece))
    (can Move (hop (from (last To)) (between if:(is Enemy (who at:(between)))) (to if:(is Empty (to)))))

## if (condition)

Gives: condition. Games: 138 (3 only with an option), such as puzzle/deduction/Anti-Knight Sudoku, board/space/line/Triodi (Chios), board/space/blocking/Ho-Bag Gonu.

The answer of one condition or of another, depending on a third.

Form: `(if <cond> <ok> [<notOk>])`

- cond: condition. What decides.
- ok: condition. The answer if it is true.
- notOk: condition. The answer if it is not. Default: False.

Example, as condition:

    (if (is Mover (next)) (is Pending))

## no Moves

Gives: condition. Games: 472 (6 only with an option), such as board/space/blocking/Domineering, board/war/replacement/stalemate/Clobber, board/space/line/Order and Chaos.

Whether a player cannot make any move. (end (if (no Moves Next) (result Next Loss))) ends a game when the next player is stuck.

Form: `(no Moves <playerFn>)`

- playerFn: RoleType word. The player.

Notes:

- In the end rules, which come after a move, ask for Next: (no Moves Mover) is about the player who has just moved.
- For Next the moves are worked out anew. For any other player it only tells whether that player was stuck when last to move, here as in Java. If nobody can move, ask for (all Passed). In a game for one player ask for Next too.
- The play of the game is worked out for that player, and a (move Pass) written in it is a move. In a game that lets players pass, (no Moves ...) is therefore never true: ask for the other moves instead, as in (not (can Move (forEach Piece Next))). The pass that the game makes for a player who is stuck does not count.

Example, as condition:

    (no Moves Next)

## no Pieces

Gives: condition. Games: 323 (4 only with an option), such as board/war/replacement/eliminate/target/Capture the Queen, board/space/territory/Paintbucket, board/race/reach/Jeson Mor.

Whether there are no pieces left, of a player, of a kind or in a set of places. Pieces in hands count too.

Form: `(no Pieces [<type>] [<role> | of:<of>] [<name>] [in:<in>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- role: RoleType word. Whose pieces. Default: All.
- of: number. Whose pieces, as a number.
- name: text. The kind of piece. Every piece counts whose name contains this text.
- in: sites. Only these places count.

Notes:

- "King" also finds "KingRook1". Give pieces names that do not contain each other.

Examples, as condition:

    (no Pieces Next)
    (no Pieces Next in:(sites Board))
    (no Pieces Next "King")

## not

Gives: condition. Games: 628 (16 only with an option), such as board/space/connection/Tabu Y, experimental/Havabu, puzzle/deduction/Takuzu.

Whether a condition is not true.

Form: `(not <a>)`

- a: condition. The condition.

Example, as condition:

    (not (is In (last To) (sites Mover)))

## or (condition)

Gives: condition. Games: 466 (19 only with an option), such as board/space/connection/Havannah, experimental/Havabu, board/space/line/Tic Tactics.

Whether one of the conditions is true. They are asked in order, up to the first that is true.

Form 1: `(or <a> <b>)` Two conditions.

- a: condition. The first condition.
- b: condition. The second condition.

Form 2: `(or {<list> ..})` Any number of conditions, in braces.

- list: list of conditions. The conditions.

Examples, as condition:

    (or (is Mover P1) (is Full))
    (or {(is Mover P1) (is Full) (is Pending)})

## was Pass

Gives: condition. Games: 14 (1 only with an option), such as board/space/connection/Sponnect, board/race/escape/Doblet, board/sow/four_rows/Ngolo.

Whether the last move was a pass.

Form: `(was Pass)`

Example, as condition:

    (was Pass)

## all Values

Gives: condition. Not in this version: a file that uses it is refused.

Whether every number of a list passes a condition.

Form: `(all Values <array> if:<if>)`

- array: list of numbers. The array to check.
- if: condition. The condition to check.

Not in this version, as condition:

    (all Values (values Remembered) if:(> 2 (value)))

## toBool

Gives: condition. Not in this version: a file that uses it is refused.

Turns a number into a condition: 0 is false, everything else is true.

Form: `(toBool <number> | <floatFn>)`

- number: number. The int function.
- floatFn: decimal number. The float function.

Not in this version, as condition:

    (toBool (count Moves))
    (toBool (sqrt 2))

## xor

Gives: condition. Not in this version: a file that uses it is refused.

Whether exactly one of two conditions is true.

Form: `(xor <a> <b>)`

- a: condition. First condition.
- b: condition. Second condition.

Notes:

- Write (!= ...) of two numbers or (or (and A (not B)) (and B (not A))) instead.

Not in this version, as condition:

    (xor (= (who at:(last To)) (mover)) (!= (who at:(last From)) (mover)))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
