# Conditions: is

Conditions that ask one thing. They stand in `if:`, in `(if ...)`, in the end rules and in every place that wants a condition. `(not ...)` turns one round.

Many ask about the last move if no place is given: `(is Line 5)`, `(is Loop)` and `(is Connected ...)` begin at `(last To)`. They are meant for `(then ...)` and the end rules.

## is Active

Gives: condition. Games: 11, such as board/race/reach/Ashere, board/war/replacement/checkmate/chaturanga/Chatrang, board/war/replacement/checkmate/chess/Four-Player Chess.

Whether a player is still in the game.

Form: `(is Active <index> | <role>)`

- index: number. The player, as a number.
- role: RoleType word. The player, as a word.

Examples, as condition:

    (is Active P1)
    (is Active (next))

## is Blocked

Gives: condition. Games: 1, such as board/space/connection/Three-Player Hex.

Whether a player has no way left to connect some regions, over the own pieces and empty places.

Form: `(is Blocked [<number>] [<type>] [at:<at>] [<directions>] {<regions> ..} | <role> | <regionType>)`

- number: number. How many of the regions have to be connected. Default: all of them.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. Changes nothing.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- regions: list of sets of sites. The regions.
- role: RoleType word. The player whose regions of the equipment are meant.
- regionType: RegionTypeStatic word. A kind of region, such as Sides or Corners.

Example, as condition:

    (is Blocked {(sites Top) (sites Bottom)})

## is CaterpillarTree

Gives: condition. Games: 1 (1 only with an option).

Whether the edges of a player are a tree in which every point is on one path or next to it.

Form: `(is CaterpillarTree [<who> | <role>])`

- who: (player ...). The player.
- role: RoleType word. The player, as a word.

Example, as condition:

    (is CaterpillarTree Mover)

## is Connected

Gives: condition. Games: 40, such as board/space/connection/Y, experimental/Havabu, board/space/group/Adere.

Whether the group of pieces at a place connects some regions, as in Hex. It looks at the pieces of the owner of that place.

Form: `(is Connected [<number>] [<type>] [at:<at>] [<directions>] {<regions> ..} | <role> | <regionType>)`

- number: number. How many of the regions have to be connected. Default: all of them.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. A place in the group. Default: (last To).
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- regions: list of sets of sites. The regions.
- role: RoleType word. The player whose regions of the equipment are meant.
- regionType: RegionTypeStatic word. A kind of region, such as Sides or Corners.

Notes:

- For a role each player needs regions in the equipment: (regions P1 {(sites Side NE) (sites Side SW)}).
- It looks at one group only, so ask it after each move, in the end rules: (end (if (is Connected Mover) (result Mover Win))).
- A player who connects by the move of the opponent is not seen by (is Connected Mover).

Examples, as condition:

    (is Connected Mover)
    (is Connected {(sites Top) (sites Bottom)})
    (is Connected 3 Orthogonal Sides)

## is Crossing

Gives: condition. No game uses it.

Whether two edges cross each other.

Form: `(is Crossing <edge1> <edge2>)`

- edge1: number. The first edge.
- edge2: number. The second edge.

Example, as condition:

    (is Crossing (last To) (to))

## is Cycle

Gives: condition. Games: 9, such as board/sow/two_rows/Unnee Tugalluulax, board/space/blocking/Game of Dwarfs, board/war/replacement/eliminate/target/Let's Catch the Lion.

Whether the game goes in a circle: the last positions of a turn have now come three times, with the same moves between them. It is for ending a game that would never end.

Form: `(is Cycle)`

Notes:

- (meta (no Repeat)) forbids to repeat a position. (is Repeat) asks whether the position was there before.

Example, as condition:

    (is Cycle)

## is Decided

Gives: condition. Games: 8, such as board/war/replacement/eliminate/all/Surakarta, board/sow/two_rows/Oware, board/race/fill/Suffragetto.

Whether more than half of the players voted for a proposal, when all had voted.

Form: `(is Decided <string>)`

- string: text. The proposal.

Example, as condition:

    (is Decided "End")

## is Empty

Gives: condition. Games: 705 (3 only with an option), such as board/space/blocking/Tugul Shodra, board/space/line/Shisima, board/race/fill/O-Pat-Kono.

Whether nothing is on a place.

Form: `(is Empty [<type>] <at>)`

- type: Vertex | Edge | Cell. Graph element type. Default: that of the board.
- at: number. The place.

Notes:

- As a set of places use (sites Empty): (to (sites Empty)) is much faster than (to (sites Board) if:(is Empty (to))).

Examples, as condition:

    (is Empty (to))
    (is Empty Vertex (to))

## is Enemy

Gives: condition. Games: 536 (4 only with an option), such as board/war/replacement/stalemate/Clobber, board/war/replacement/eliminate/target/Capture the Queen, board/race/reach/Jeson Mor.

Whether a player is an enemy of the player to move.

Form: `(is Enemy <index> | <role>)`

- index: number. The player, as a number: (who at:...) for the owner of a piece.
- role: RoleType word. The player, as a word.

Notes:

- Always (is Enemy (who at:(to))), never (is Enemy (to)), which compares the number of the place with the players and does not complain.
- It is false for an empty place and for neutral pieces, whose owner is player 0.

Examples, as condition:

    (is Enemy (who at:(last To)))
    (is Enemy Next)

## is Even

Gives: condition. Games: 36, such as board/space/blocking/Snailtrail, board/space/line/Connect6, board/space/connection/Gale.

Whether a number is even.

Form: `(is Even [<value>])`

- value: number. The number. It has to be given.

Example, as condition:

    (is Even (last To))

## is Freedom

Gives: condition. Games: 1, such as board/space/territory/Spargo.

Whether a place of a set has an empty place directly north, south, west or east of it that touches the ground: made for balls that are stacked in the holes between others. For groups as in Go use (count Liberties ...) or the definition "HasFreedom".

Form: `(is Freedom [<type>] <in> [<toPlace>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The places.
- toPlace: number. A place that counts as occupied.

Example, as condition:

    (is Freedom (sites Occupied by:Mover))

## is Friend

Gives: condition. Games: 251 (5 only with an option), such as board/race/reach/Jeson Mor, puzzle/planning/Peg Solitaire, board/war/custodial/El-Mthaltha.

Whether a player is the player to move or in the same team.

Form: `(is Friend <index> | <role>)`

- index: number. The player, as a number: (who at:...) for the owner of a piece.
- role: RoleType word. The player, as a word.

Notes:

- Always (is Friend (who at:(to))), never (is Friend (to)).
- (not (is Friend (who at:(to)))) is true for enemies, neutral pieces and empty places: the usual condition for the end of a chess move.

Examples, as condition:

    (is Friend (who at:(last To)))
    (not (is Friend (who at:(to))))

## is Full

Gives: condition. Games: 21 (1 only with an option), such as board/space/line/Tic-Tac-Die, board/space/group/Odd, board/space/territory/Flume.

Whether no place of the board is empty.

Form: `(is Full)`

Example, as condition:

    (is Full)

## is In

Gives: condition. Games: 622 (13 only with an option), such as board/space/connection/Tabu Y, board/space/line/T'mbl, experimental/Havabu.

Whether a place is in a set of places, or a number in a list.

Form: `(is In [<site> | {<sites> ..}] <region> | <array>)`

- site: number. The place or number. Default: (to).
- sites: list of numbers. Several places: all of them have to be in the set.
- region: sites. The set of places.
- array: list of numbers. The list of numbers.

Examples, as condition:

    (is In (to) (sites Top))
    (is In (last To) (sites Next "Home"))
    (is In {(last To) (last From)} (sites Bottom))

## is LastTo

Gives: condition. Games: 2, such as board/race/reach/Celticator, board/race/reach/Quoridor.

Whether the last move ended on a kind of place, such as an edge. It does not ask for a number: for that write (= (last To) ...).

Form: `(is LastTo <type>)`

- type: Vertex | Edge | Cell.

Example, as condition:

    (is LastTo Edge)

## is Line

Gives: condition. Games: 148 (1 only with an option), such as board/space/line/Gomoku, experimental/Flowers, puzzle/deduction/Takuzu.

Whether there is a row of pieces through a place, in a straight line without gaps.

Form: `(is Line [<type>] <length> [<direction>] [through:<through> | throughAny:<throughAny>] [<who> | what:<what> | whats:{<whats> ..}] [exact:<exact>] [contiguous:<contiguous>] [if:<if>] [byLevel:<byLevel>] [top:<top>] [throughHowMuch:<throughHowMuch>] [isVisible:<isVisible>] [useOpposites:<useOpposites>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- length: number. How many pieces the row needs. A longer row counts too, unless exact:True.
- direction: AbsoluteDirection word. The kind of line. Default: Adjacent, which has the diagonals on a square board of cells.
- through: number. The place that the row goes through. Default: (last To).
- throughAny: sites. Places, one of which has to be in the row.
- who: RoleType word. Whose pieces. Default: the piece that the last move put there.
- what: number. The piece, as a number.
- whats: list of numbers. The pieces that can be in the row, as numbers.
- exact: condition. True if a longer row does not count. Default: False.
- contiguous: condition. False if the row may have gaps. Default: True.
- if: condition. What has to be true for each place, with (to) for it. Default: True.
- byLevel: condition. In games of stacks: look for rows of pieces at the same height or going up. Default: False.
- top: condition. In games of stacks: only the top pieces count. Default: False.
- throughHowMuch: number. How many of the kinds of piece in whats: the row needs.
- isVisible: condition. In games of balls on balls: only count balls that are seen from above. Default: False.
- useOpposites: condition. False to look in one direction only from the place, so that the row has to start there. Default: True.

Notes:

- It asks about the last move, so it belongs into the end rules or a (then ...): (end (if (is Line 5) (result Mover Win))).
- On a square board of cells (is Line 3) counts diagonals: write Orthogonal if they do not count. On points it does not: write (is Line 3 All) if they do.
- Without who and what the row has to be of the same piece as the last one, not just of the same player. With several kinds of piece write the role: (is Line 4 Mover).

Examples, as condition:

    (is Line 3)
    (is Line 5 Orthogonal)
    (is Line 3 through:(last To) Mover)
    (is Line 5 exact:True)

## is Loop

Gives: condition. Games: 5, such as board/space/connection/Havannah, board/space/line/Andantino, board/space/line/CustAndantino.

Whether the last piece closed a ring of pieces of its owner.

Form: `(is Loop [<type>] [surround:<surround> | {<surroundList> ..}] [<directions>] [<colour>] [<start> | <regionStart>] [path:<path>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- surround: RoleType word. Whose pieces, or empty places with Neutral, have to be inside the ring.
- surroundList: list of RoleType words. Several of them.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- colour: number. Whose ring, as a number. Default: the player to move.
- start: number. A place in the ring. Default: (last To).
- regionStart: sites. Several places to start from.
- path: true or false. True to follow the lines on tiles, as in Trax. Default: False.

Notes:

- It is reliable on hexagons and on cells. On a square board played on points it misses rings that are closed at a corner.

Examples, as condition:

    (is Loop)
    (is Loop (mover) path:True)

## is Mover

Gives: condition. Games: 266 (6 only with an option), such as board/hunt/Wolf and Sheep, board/space/line/Tic-Tac-Die, board/space/blocking/L Game.

Whether a player is the one to move.

Form: `(is Mover <index> | <role>)`

- index: number. The player, as a number.
- role: RoleType word. The player, as a word.

Notes:

- (is Mover (prev)) is true when the same player moved before, so this is not the start of a turn. The definition "SameTurn" is the same as (is Prev Mover).

Examples, as condition:

    (is Mover P1)
    (is Mover (prev))

## is Next

Gives: condition. Games: 56 (1 only with an option), such as board/space/group/Omega, board/race/fill/Lelac, board/space/pattern/Hexade.

Whether a player is the next to move.

Form: `(is Next <index> | <role>)`

- index: number. The player, as a number.
- role: RoleType word. The player, as a word.

Notes:

- (is Next Mover) is true after (moveAgain).

Examples, as condition:

    (is Next P1)
    (is Next Mover)

## is Occupied

Gives: condition. Games: 227 (2 only with an option), such as experimental/HopThrough, board/race/reach/Center, board/space/group/Groups.

Whether something is on a place.

Form: `(is Occupied [<type>] <at>)`

- type: Vertex | Edge | Cell. Graph element type. Default: that of the board.
- at: number. The place.

Example, as condition:

    (is Occupied (to))

## is Odd

Gives: condition. Games: 20, such as board/space/group/Odd, board/space/connection/Gale, experimental/graph_theory/OddEvenTree.

Whether a number is odd.

Form: `(is Odd [<value>])`

- value: number. The number. It has to be given.

Example, as condition:

    (is Odd (last To))

## is Pattern

Gives: condition. Games: 7, such as board/space/connection/Crossway, board/space/line/Teeko, board/space/pattern/Hexade.

Whether pieces stand in a shape, which is described as a walk from a place, with its rotations.

Form: `(is Pattern [{<walk> ..}] [<type>] [from:<from>] [what:<what> | whats:{<whats> ..}] [froms:<froms>])`

- walk: list of F | L | R. The walk: F is a step ahead, L and R are turns.
- type: Vertex | Edge | Cell. Default: that of the board.
- from: number. Where the walk starts. Default: (last To).
- what: number. The piece that has to be on every place, as a number. Default: the piece at the start.
- whats: list of numbers. The pieces on the places in turn, as numbers.
- froms: sites. Several places to start from.

Notes:

- {F R F R F} is a square of four pieces.

Example, as condition:

    (is Pattern {F R F R F})

## is Pending

Gives: condition. Games: 94 (1 only with an option), such as board/war/leaping/orthogonal/Choko, board/race/escape/Laquet, board/sow/four_rows/Katro Bevohoka.

Whether the move before set something as pending with (set Pending).

Form: `(is Pending)`

Notes:

- (set Pending) in a (then ...) and (is Pending) in the next move tell the next move that something special happened. It is forgotten as soon as the next move is made: ask in the play, not in the (then ...) of that move.

Example, as condition:

    (is Pending)

## is Prev

Gives: condition. Games: 511 (11 only with an option), such as board/space/line/Fart (5x5), board/space/blocking/L Game, board/hunt/Coyote.

Whether a player made the last move.

Form: `(is Prev <index> | <role>)`

- index: number. The player, as a number.
- role: RoleType word. The player, as a word.

Notes:

- (is Prev Mover) is how to ask whether the turn goes on after (moveAgain).
- At the start of the game nobody has moved: (prev) is then 0, unless (set NextPlayer ...) or the like changed it.

Example, as condition:

    (is Prev Mover)

## is Proposed

Gives: condition. Games: 16 (3 only with an option), such as board/war/replacement/eliminate/all/Surakarta, board/sow/two_rows/Enindji, board/space/group/Abrobad.

Whether something has been proposed and the vote on it is still open.

Form: `(is Proposed <string>)`

- string: text. The proposal.

Example, as condition:

    (is Proposed "End")

## is RegularGraph

Gives: condition. Games: 5, such as experimental/graph_theory/Oriath, experimental/graph_theory/Windir, experimental/graph_theory/Nein Ari.

Whether every point of the board has the same number of edges of a player.

Form: `(is RegularGraph <who> | <role> [k:<k> | odd:<odd> | even:<even>])`

- who: (player ...). The player.
- role: RoleType word. The player, as a word.
- k: number. This has to be the number.
- odd: condition. True: the number has to be odd.
- even: condition. True: the number has to be even.

Example, as condition:

    (is RegularGraph Mover)

## is Related

Gives: condition. Games: 3, such as board/space/blocking/Mu Torere, board/war/replacement/checkmate/chaturanga/Shatranj ar-Rumiya, board/space/territory/Residuel.

Whether two places are next to each other, or one place next to a place of a set.

Form: `(is Related <relationType> [<type>] <siteA> <siteB> | <region>)`

- relationType: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. The kind of neighbour.
- type: Vertex | Edge | Cell. Default: that of the board.
- siteA: number. The first place.
- siteB: number. The second place.
- region: sites. The set of places.

Examples, as condition:

    (is Related Orthogonal (to) (last To))
    (is Related Adjacent (to) (sites Occupied by:Next))

## is Repeat

Gives: condition. Games: 1, such as experimental/Tennessee Waltz.

Whether the position was there before.

Form: `(is Repeat [<repetitionType>])`

- repetitionType: SituationalInTurn | PositionalInTurn | Positional | Situational. What has to be the same. Positional: the pieces. Situational: the pieces and the player to move. With InTurn only the positions of this turn count. Default: Positional.

Example, as condition:

    (is Repeat Positional)

## is SpanningTree

Gives: condition. Games: 1, such as experimental/graph_theory/SpanRups.

Whether the edges of a player are a tree that reaches every point of the board.

Form: `(is SpanningTree [<who> | <role>])`

- who: (player ...). The player.
- role: RoleType word. The player, as a word.

Example, as condition:

    (is SpanningTree Mover)

## is Target

Gives: condition. Games: 4, such as puzzle/planning/N Puzzles, puzzle/planning/Insanity, puzzle/planning/Tower of Hanoi.

Whether the board has exactly the given pieces, as in puzzles where pieces have to be brought into a certain order.

Form: `(is Target [<containerIdFn> | <containerName>] {<configuration> ..} [<specificSite> | {<specificSites> ..}])`

- containerIdFn: number. Another board or hand, as a number. Default: 0, the board.
- containerName: text. Another board or hand, by name.
- configuration: list of whole numbers. The numbers of the pieces, one for each place in order, with 0 for an empty place.
- specificSite: whole number. The only place that counts.
- specificSites: list of whole numbers. The places that count. The list of pieces is then for them.

Example, as condition:

    (is Target {2 2 2 2 0 0 1 1 1 1})

## is Threatened

Gives: condition. Games: 121 (1 only with an option), such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/replacement/checkmate/chess/1D Chess, board/war/replacement/checkmate/xiangqi/MiniXiangqi.

Whether an enemy could move to a place now, such as the place of a king that is in check.

Form: `(is Threatened [<what>] [<type>] [at:<at> | in:<in>] [<specificMoves>])`

- what: number. The piece in danger, as a number: (id "King" Mover).
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place. Default: where the piece is, or all pieces without a piece.
- in: sites. The places.
- specificMoves: moves. The moves that count as a danger. Default: all moves of the enemies in the play of the game.

Notes:

- (do ... ifAfterwards:(not (is Threatened ...))) forbids moves that leave the own king in check. The definitions "IsInCheck" and "Checkmate" are the usual form.
- The enemies' moves are worked out for it, with everything in the play of the game. It is false inside itself: a piece that may not move because its own king would be in check still gives check.

Examples, as condition:

    (is Threatened (id "King" Mover) at:(to))
    (is Threatened (id "King" Mover))
    (is Threatened at:(last To))

## is Tree

Gives: condition. Games: 2, such as experimental/graph_theory/Nedilmarth, experimental/graph_theory/OddEvenTree.

Whether the edges of a player have no loop. Several separate trees count as well.

Form: `(is Tree [<who> | <role>])`

- who: (player ...). The player.
- role: RoleType word. The player, as a word.

Example, as condition:

    (is Tree Mover)

## is TreeCentre

Gives: condition. Games: 1, such as experimental/graph_theory/Ilpion.

Whether the last move was at the centre of the tree that the edges of a player make.

Form: `(is TreeCentre [<who> | <role>])`

- who: (player ...). The player.
- role: RoleType word. The player, as a word.

Example, as condition:

    (is TreeCentre Mover)

## is Triggered

Gives: condition. Games: 27 (2 only with an option), such as board/space/blocking/Tron, board/space/territory/Atari Go, board/war/custodial/ArdRi.

Whether anything was set for a player with (trigger ...), and the player is still in the game.

Form: `(is Triggered <event> <index> | <role>)`

- event: text. The name of the event, for the reader.
- index: number. The player, as a number.
- role: RoleType word. The player, as a word.

Notes:

- The name is not looked at: any trigger for the player makes it true, here as in Java.

Example, as condition:

    (is Triggered "Lost" Next)

## is Visited

Gives: condition. Games: 10, such as board/race/fill/Salta, board/war/custodial/Castello, board/war/direction/linear/Fanorona.

Whether the moving piece has been on a place already in this turn, when a turn has several moves.

Form: `(is Visited [<value>])`

- value: number. The place. It has to be given.

Example, as condition:

    (is Visited (to))

## is Within

Gives: condition. Games: 19 (1 only with an option), such as board/space/line/Splice, board/war/custodial/Breakthru, board/war/leaping/orthogonal/Louis XVI.

Whether a piece is on a place, or on one of a set.

Form: `(is Within [<what>] [<type>] [at:<at> | in:<in>] [<specificMoves>])`

- what: number. The piece, as a number: (id "King" Mover). It has to be given.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place. Default: (last To).
- in: sites. The places.
- specificMoves: moves. Changes nothing.

Example, as condition:

    (is Within (id "King" Mover) in:(sites Top))

## is Acute

Gives: condition. Not in this version: a file that uses it is refused.

Whether a place and two others that pass a condition make an angle below 90 degrees.

Form: `(is Acute [<type>] at:<at> <left> <right>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The site to look the angle.
- left: condition. The condition on the left site.
- right: condition. The condition on the right site.

Not in this version, as condition:

    (is Acute at:(last To) (is Enemy (who at:(site))) (is Enemy (who at:(site))))

## is LastFrom

Gives: condition. Not in this version: a file that uses it is refused.

Whether the last move started from a kind of place.

Form: `(is LastFrom <type>)`

- type: Vertex | Edge | Cell.

Not in this version, as condition:

    (is LastFrom Vertex)

## is Obtuse

Gives: condition. Not in this version: a file that uses it is refused.

Whether a place and two others that pass a condition make an angle above 90 degrees.

Form: `(is Obtuse [<type>] at:<at> <left> <right>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The site to look the angle.
- left: condition. The condition on the left site.
- right: condition. The condition on the right site.

Not in this version, as condition:

    (is Obtuse at:(last To) (is Enemy (who at:(site))) (is Enemy (who at:(site))))

## is Reflex

Gives: condition. Not in this version: a file that uses it is refused.

Whether a place and two others that pass a condition make an angle above 180 degrees.

Form: `(is Reflex [<type>] at:<at> <left> <right>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The site to look the angle.
- left: condition. The condition on the left site.
- right: condition. The condition on the right site.

Not in this version, as condition:

    (is Reflex at:(last To) (is Enemy (who at:(site))) (is Enemy (who at:(site))))

## is Right

Gives: condition. Not in this version: a file that uses it is refused.

Whether a place and two others that pass a condition make a right angle.

Form: `(is Right [<type>] at:<at> <left> <right>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The site to look the angle.
- left: condition. The condition on the left site.
- right: condition. The condition on the right site.

Not in this version, as condition:

    (is Right at:(last To) (is Enemy (who at:(site))) (is Enemy (who at:(site))))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
