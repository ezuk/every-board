# Numbers: counting and measuring

Numbers that are counted or measured on the board. They stand wherever a number is wanted, often in a comparison: `(> (count Pieces Mover) 3)`.

## count (number)

Gives: number. Games: 370 (1 only with an option), such as board/space/line/Tuk Tak, board/space/blocking/Gurvan Xudag, board/sow/two_rows/Waurie.

How many pieces are on a place, or on several together: the size of a pile, of the hand of a player, of a hole in Mancala.

Form: `(count [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The places.
- at: number. The place. Default: (last To).
- name: text. Changes nothing here.
- who: RoleType word. Changes nothing here.
- what: number. Changes nothing here.
- whats: list of numbers. Changes nothing here.

Notes:

- It counts pieces. (count Sites in:...) counts places, and (count Pieces ...) the pieces of a player.
- For a hand beside a board that is played on points or lines, and beside every mancala board, write (count Cell at:(handSite Mover)). Without Cell it is 0.

Examples, as number:

    (count at:(to))
    (count in:(sites Top))
    (count Cell at:(handSite Mover))

## count Active

Gives: number. Games: 7, such as board/space/line/Splade, board/race/reach/Ashere, board/war/replacement/checkmate/chess/Four-Player Chess.

How many players are still in the game.

Form: `(count Active [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Active)

## count Cells

Gives: number. Games: 2 (1 only with an option), such as math/graph/Dots and Boxes.

How many cells the board has.

Form: `(count Cells [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Cells)

## count Columns

Gives: number. Games: 6, such as math/graph/Contagion, board/space/connection/Tara, board/race/reach/Squadro.

How many columns the board has.

Form: `(count Columns [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as number:

    (count Columns)

## count Groups

Gives: number. Games: 26 (2 only with an option), such as board/space/blocking/Bamboo, board/space/group/Groups, math/graph/Wagner.

How many groups of connected pieces there are.

Form: `(count Groups [<type>] [<directions>] [<throughAny>] [if:<if>] [min:<min>] [isVisible:<isVisible>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- throughAny: sites. Changes nothing.
- if: condition. Which places belong to groups, with (to) for the place. Default: occupied ones.
- min: number. Smaller groups do not count. Default: 0.
- isVisible: condition. Changes nothing.

Notes:

- Without a condition pieces of both players are in one group. For one player: if:(is Mover (who at:(to))).

Example, as number:

    (count Groups Orthogonal if:(is Mover (who at:(to))))

## count Liberties

Gives: number. Games: 12, such as board/space/territory/BlooGo, board/space/line/Pentalath, board/space/blocking/NoGo.

How many empty places are next to the group of a place, as in Go.

Form: `(count Liberties [<type>] [at:<at>] [<directions>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. A place of the group. Default: (last To).
- directions: directions. What counts as next to each other. Default: Adjacent, which has the diagonals on a square board of cells: Go needs Orthogonal.
- if: condition. One more condition for the places of the group, with (to) for the place. They always have the same piece as the first one.

Example, as number:

    (count Liberties Orthogonal)

## count Moves

Gives: number. Games: 65 (10 only with an option), such as board/space/blocking/Snailtrail, board/war/replacement/eliminate/target/Capture the Queen, board/space/line/Connect6.

How many moves have been made since the start of the game.

Form: `(count Moves [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Moves)

## count MovesThisTurn

Gives: number. Games: 32 (2 only with an option), such as board/space/connection/Master Y, board/space/line/Unfair, board/space/group/Omega.

How many moves in a row the player to move has made, for turns of several moves.

Form: `(count MovesThisTurn [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Notes:

- In the first move of a turn it is 0. In its (then ...) it is still 0.

Example, as number:

    (count MovesThisTurn)

## count Orthogonal

Gives: number. Games: 2, such as experimental/Skirt, board/space/blocking/Garrisons.

How many orthogonal neighbours a place has.

Form: `(count Orthogonal [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. Places, of which the first counts.
- at: number. The place. Default: (last To).
- name: text. Changes nothing here.
- who: RoleType word. Changes nothing here.
- what: number. Changes nothing here.
- whats: list of numbers. Changes nothing here.

Example, as number:

    (count Orthogonal at:(to))

## count Pieces

Gives: number. Games: 214 (2 only with an option), such as puzzle/planning/Peg Solitaire, board/war/leaping/lines/Nei-Pat-Kono, board/space/territory/Inkblots.

How many pieces a player has, on the board and in hands together.

Form: `(count Pieces [<type>] [<role> | of:<of>] [<name>] [in:<in>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- role: RoleType word. Whose pieces. Default: All.
- of: number. Whose pieces, as a number.
- name: text. Only pieces whose name contains this text. "Bag": the dominoes that are left.
- in: sites. Only pieces on these places count.
- if: condition. Only pieces on places that pass this condition count, with (site) for the place.

Notes:

- The condition uses (site). With (to) the count is wrong without a message.
- To count on the board only, write in:(sites Board).
- A pile of pieces in a hand counts with all its pieces.

Examples, as number:

    (count Pieces Mover)
    (count Pieces Next in:(sites Board))
    (count Pieces Mover "King")

## count Players

Gives: number. Games: 10, such as board/space/line/Andantino, board/space/group/Omega, board/space/connection/Trax.

How many players the game has.

Form: `(count Players [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Players)

## count Rows

Gives: number. Games: 51 (1 only with an option), such as board/space/line/Spline, puzzle/deduction/Takuzu, board/war/leaping/lines/Nei-Pat-Kono.

How many rows the board has.

Form: `(count Rows [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Example, as number:

    (count Rows)

## count Sites

Gives: number. Games: 261 (7 only with an option), such as board/space/blocking/Roots, board/space/line/Bravalath, board/race/reach/Center.

How many places are in a set.

Form: `(count Sites [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The places.
- at: number. Not a place: the number of a board or hand, whose places are counted.
- name: text. A board or hand by name, whose places are counted.
- who: RoleType word. Changes nothing here.
- what: number. Changes nothing here.
- whats: list of numbers. Changes nothing here.

Notes:

- Always write in: with it. (count Sites at:(to)) does not count what is on a place: that is (count at:(to)).

Examples, as number:

    (count Sites in:(sites Empty))
    (count Sites in:(sites Around (last To) if:(is Enemy (who at:(to)))))

## count SizeBiggestGroup

Gives: number. Games: 4, such as board/space/group/Spaiji, board/space/connection/Spaji, puzzle/planning/Spuzzle.

How many places the largest group of connected pieces has.

Form: `(count SizeBiggestGroup [<type>] [<directions>] [<throughAny>] [if:<if>] [min:<min>] [isVisible:<isVisible>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- throughAny: sites. Only groups with one of these places count.
- if: condition. Which places belong to groups, with (to) for the place. Default: occupied ones.
- min: number. Changes nothing.
- isVisible: condition. In games of balls on balls: only count balls that are seen from above. Default: False.

Example, as number:

    (count SizeBiggestGroup Orthogonal if:(is Mover (who at:(to))))

## count SizeBiggestLine

Gives: number. Games: 1, such as board/space/line/Spline+.

How many places the longest row of pieces has.

Form: `(count SizeBiggestLine [<type>] [<directions>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: AbsoluteDirection word. The directions of the connection between elements in the line. Default: Adjacent.
- if: condition. Which places belong to a row, with (to) for the place. Default: occupied ones.

Example, as number:

    (count SizeBiggestLine Orthogonal)

## count Steps

Gives: number. Games: 53 (3 only with an option), such as board/race/reach/Center, board/space/pattern/Hexade, board/space/territory/Lava.

How many steps lie between two places, or between a place and the nearest place of a set, whatever stands on the way.

Form: `(count Steps [<type>] [<relation>] [<stepMove>] [newRotation:<newRotation>] <site1> [<site2> | <region2>])`

- type: Vertex | Edge | Cell. Graph element type. Default: that of the board.
- relation: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. What counts as a step. Default: Adjacent, which has the diagonals on a square board of cells.
- stepMove: (step ...). Steps as a piece would make them, such as (step Orthogonal (to if:(is Empty (to)))). Then places in the way do matter.
- newRotation: number. How the piece turns with each step. Not in this version.
- site1: number. The first place.
- site2: number. The second place.
- region2: sites. The set of places.

Notes:

- The distances are worked out once for the whole game, with one meaning of a step. If a file writes Adjacent in one place and Orthogonal in another, all of them mean Adjacent, here as in Java.
- It is 0 if there is no way at all, and Infinity with a step move that cannot get there.

Examples, as number:

    (count Steps (last From) (last To))
    (count Steps Orthogonal (last To) (sites Top))

## count StepsOnTrack

Gives: number. Games: 1 (1 only with an option).

How many steps lie between two places on a track.

Form: `(count StepsOnTrack [<role> | <player> | <name>] [<site1>] [<site2>])`

- role: RoleType word. Whose track. Default: Mover.
- player: (player ...). Whose track, as a number.
- name: text. The track, by name. It has to belong to the player.
- site1: number. The first place. It has to be given.
- site2: number. The second place. It has to be given.

Example, as number:

    (count StepsOnTrack (last From) (last To))

## count Turns

Gives: number. Games: 29 (7 only with an option), such as board/space/line/Tic Tactics, board/hunt/Ludus Coriovalli, board/space/blocking/Ratio.

How many turns have been played, where all moves of a player in a row are one turn.

Form: `(count Turns [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Turns)

## count Value

Gives: number. Games: 3, such as board/race/reach/Shing Quon Tu, board/space/group/Brood, board/space/group/Manifold.

How often a number is in a list.

Form: `(count Value <of> in:<in>)`

- of: number. The number.
- in: list of numbers. The list.

Example, as number:

    (count Value 1 in:(values Remembered))

## count Vertices

Gives: number. Games: 3, such as board/race/reach/Ishighan, experimental/Skirt, board/space/blocking/Garrisons.

How many points the board has, which are the corners of its cells.

Form: `(count Vertices [<type>])`

- type: Vertex | Edge | Cell. Changes nothing. Default: that of the board.

Example, as number:

    (count Vertices)

## countSizeBiggestGroup

Gives: number. No game uses it.

The same as (count SizeBiggestGroup ...), which games use.

Form: `(countSizeBiggestGroup [<type>] [<directions>] [<throughAny>] [if:<if> | isVisible:<isVisible>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. The directions of the connection between elements in the group. Default: Adjacent.
- throughAny: sites. Only groups with one of these places count.
- if: condition. Which pieces belong to groups, with (to) for the place.
- isVisible: condition. In games of balls on balls: only count balls that are seen from above. Default: False.

Example, as number:

    (countSizeBiggestGroup)

## players All

Gives: list of numbers. Games: 1, such as experimental/Windflowers.

The numbers of all players, and two more: 0 for nobody and one behind the last player, here as in Java.

Form: `(players All [of:<of>] [if:<if>])`

- of: number. Changes nothing.
- if: condition. Only players who pass this condition, with (player) for the number. Default: True.

Notes:

- For the players alone write (players All if:(and (> (player) 0) (<= (player) (count Players)))), or use (forEach Player ...).

Example, as list of numbers:

    (players All if:(is Active (player)))

## players Ally

Gives: list of numbers. No game uses it.

The numbers of the other players in the team of a player.

Form: `(players Ally [of:<of>] [if:<if>])`

- of: number. The player. Default: the player to move.
- if: condition. Only players who pass this condition, with (player) for the number. Default: True.

Example, as list of numbers:

    (players Ally)

## players Enemy

Gives: list of numbers. No game uses it.

The numbers of the enemies of a player.

Form: `(players Enemy [of:<of>] [if:<if>])`

- of: number. The player. Default: the player to move.
- if: condition. Only players who pass this condition, with (player) for the number. Default: True.

Example, as list of numbers:

    (players Enemy)

## players Friend

Gives: list of numbers. Games: 1 (1 only with an option).

The numbers of the players in the team of a player, with the player.

Form: `(players Friend [of:<of>] [if:<if>])`

- of: number. The player. Default: the player to move.
- if: condition. Only players who pass this condition, with (player) for the number. Default: True.

Example, as list of numbers:

    (players Friend)

## players NonMover

Gives: list of numbers. No game uses it.

The numbers of all players but the one to move, and 0 for nobody, here as in Java.

Form: `(players NonMover [of:<of>] [if:<if>])`

- of: number. Changes nothing.
- if: condition. Only players who pass this condition, with (player) for the number. Default: True.

Notes:

- For the players alone write (players NonMover if:(> (player) 0)) or (players Enemy).

Example, as list of numbers:

    (players NonMover)

## players Team1 to Team16

Gives: list of numbers. No game uses it.

The players of a team, as a list.

Form: `(players <playerType> [if:<if>])`

- playerType: PlayersTeamType word. The player type to return.
- if: condition. The condition to keep the players. Default: True.

Example, as list of numbers:

    (players Team1)

## size Array

Gives: number. Games: 53 (3 only with an option), such as board/space/group/Spao, board/space/connection/Spought, experimental/Ecosys.

How many numbers a list has.

Form: `(size Array <array>)`

- array: list of numbers. The list.

Example, as number:

    (size Array (values Remembered))

## size Group

Gives: number. Games: 18, such as board/space/blocking/Bamboo, board/space/group/Manalath, math/graph/Two-Colour.

How many places the group of connected pieces around a place has.

Form: `(size Group [<type>] at:<at> [<directions>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. A place of the group.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- if: condition. Which places belong to the group, with (to) for the place. Default: those with the same piece as the place.

Example, as number:

    (size Group at:(last To) Orthogonal)

## size Territory

Gives: number. Games: 10, such as board/space/territory/Weiqi, board/space/territory/One-Eyed Go, board/space/territory/Go.

How many empty places are closed in by the pieces of a player, as at the end of Go.

Form: `(size Territory [<type>] <role> | <player> [<direction>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- role: RoleType word. The player.
- player: (player ...). The player, as a number.
- direction: AbsoluteDirection word. What counts as next to each other. Default: Adjacent, which has the diagonals on a square board of cells: Go needs Orthogonal.

Example, as number:

    (size Territory P1)

## sizes Group

Gives: list of numbers. Games: 18 (1 only with an option), such as board/space/group/Spao, experimental/Ecosys, board/space/territory/Bug.

The sizes of the groups of connected pieces, as a list.

Form: `(sizes Group [<type>] [<directions>] [<role> | of:<of> | if:<if>] [min:<min>] [isVisible:<isVisible>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- directions: directions. What counts as connected. Default: Adjacent, which has the diagonals on a square board of cells.
- role: RoleType word. Whose groups. Default: All.
- of: number. Whose groups, as a number.
- if: condition. Which places belong to groups, with (to) for the place.
- min: number. Smaller groups are left out. Default: 0.
- isVisible: condition. In games of balls on balls: only count balls that are seen from above. Default: False.

Notes:

- (max (sizes Group Orthogonal Mover)) is the size of the largest group.
- With if: the list is empty in games with ordinary pieces, here as in Java. Write a role instead.

Example, as list of numbers:

    (sizes Group Orthogonal P1)

## count Adjacent

Gives: number. Not in this version: a file that uses it is refused.

How many neighbours a place has.

Form: `(count Adjacent [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The region to count.
- at: number. The site from which to compute the count. Default: (last To).
- name: text. The name of the container from which to count the number of sites or the name of the piece to count only pieces of that type.
- who: RoleType word. Player id the counted items belong to.
- what: number.
- whats: list of numbers.

Notes:

- (count Sites in:(sites Around (to))) is the same number.

Not in this version, as number:

    (count Adjacent)

## count Diagonal

Gives: number. Not in this version: a file that uses it is refused.

How many diagonal neighbours a place has.

Form: `(count Diagonal [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The region to count.
- at: number. The site from which to compute the count. Default: (last To).
- name: text. The name of the container from which to count the number of sites or the name of the piece to count only pieces of that type.
- who: RoleType word. Player id the counted items belong to.
- what: number.
- whats: list of numbers.

Notes:

- (count Sites in:(sites Around (to) Diagonal)) is the same number.

Not in this version, as number:

    (count Diagonal)

## count Edges

Gives: number. Not in this version: a file that uses it is refused.

How many edges the board has.

Form: `(count Edges [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as number:

    (count Edges)

## count LegalMoves

Gives: number. Not in this version: a file that uses it is refused.

How many moves the player to move has.

Form: `(count LegalMoves [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as number:

    (count LegalMoves)

## count Neighbours

Gives: number. Not in this version: a file that uses it is refused.

How many neighbours of any kind a place has.

Form: `(count Neighbours [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The region to count.
- at: number. The site from which to compute the count. Default: (last To).
- name: text. The name of the container from which to count the number of sites or the name of the piece to count only pieces of that type.
- who: RoleType word. Player id the counted items belong to.
- what: number.
- whats: list of numbers.

Not in this version, as number:

    (count Neighbours)

## count Phases

Gives: number. Not in this version: a file that uses it is refused.

How many phases the game has.

Form: `(count Phases [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as number:

    (count Phases)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
