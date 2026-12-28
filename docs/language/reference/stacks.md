# Stacks and large pieces

What happens when a piece lands on another depends on the game as a whole:

- Usually it replaces the other one, whoever owns it.
- In a game with stacks it lies on top, and the other one stays below, so every capture needs its `(apply (remove (to)))`. One of these anywhere in the rules makes a game one with stacks: `stack:True`, `(place Stack ...)`, `(size Stack ...)`, `(count Stack ...)`, `(topLevel ...)`, `(level)`, `(where Level ...)`, `top:` in `(forEach Piece ...)` even as `top:False`, `level:` in the `(from ...)` of `(fromTo ...)` or in the `(to ...)` of `(add ...)`, and `largeStack:True` of a board. `level:` elsewhere, `byLevel:` and `(sites Occupied ... top:)` do not.
- In a game with a `(hand ...)`, `(sow ...)`, `(count at:...)`, or a `count:` above 1 where pieces are placed, pieces of the same kind and owner that meet become a pile. `(count at:...)` is their number, and a move takes one of them. A different piece is still replaced.

In a stack the bottom piece is level 0. Without a level `(who at:...)`, `(state at:...)` and `(remove ...)` mean the top piece, but `(what at:...)` the bottom one: write `(what at:... level:(topLevel at:...))`. With `stack:True` a move takes the whole stack.

```lud
(game "Towers"
    (players 2)
    (equipment {
        (board (square 5))
        (piece "Disc" Each (move Step Orthogonal (to if:(is Occupied (to))) stack:True))
    })
    (rules
        (start { (place Stack "Disc1" (sites Phase 0) count:1) (place Stack "Disc2" (sites Phase 1) count:1) })
        (play (forEach Piece top:True))
        (end (if (no Moves Next) (byScore {
            (score P1 (count Sites in:(sites Occupied by:P1)))
            (score P2 (count Sites in:(sites Occupied by:P2)))
        })))
    )
)
```

A large piece is made with `(tile ...)` and covers several places with one piece. Boards with `pyramidal:True` let balls lie on balls.

## count SitesPlatformBelow

Gives: number. Games: 3, such as puzzle/planning/Spalone, board/space/connection/Spire, board/race/reach/Spinimax.

How many of the balls that carry a ball are of a player or kind, on boards of balls on balls.

Form: `(count SitesPlatformBelow [<type>] [in:<in> | at:<at> | <name>] [who:<who>] [what:<what> | whats:{<whats> ..}])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. Places, of which the first counts.
- at: number. The place of the carried ball. Default: (to).
- name: text. Changes nothing here.
- who: RoleType word. Whose balls count.
- what: number. The kind that counts, as a number.
- whats: list of numbers. The kinds that count, as numbers.

Example, as number:

    (count SitesPlatformBelow)

## count Stack

Gives: number. Games: 5, such as experimental/Veloop (Hex), board/space/territory/Pyrga, board/war/leaping/orthogonal/Seesaw.

How many pieces of the stacks on some places pass a condition.

Form: `(count Stack [<stackDirection>] [<type>] at:<at> | to:<to> [if:<if>] [stop:<stop>])`

- stackDirection: FromBottom | FromTop. From which end the stack is read. Default: FromBottom.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- to: sites. Several places.
- if: condition. The condition, with (to) for the place and (level) for the level. Default: True.
- stop: condition. Ends the count at the first level where it is true. That level does not count. Default: False.

Examples, as number:

    (count Stack at:(last To) if:(= (who at:(to) level:(level)) (mover)))
    (count Stack FromTop at:(last To) if:(= (who at:(to) level:(level)) (mover)) stop:(!= (who at:(to) level:(level)) (mover)))

## dominoes

Gives: equipment. Games: 1, such as dominoes/Block.

A set of dominoes: every pair of numbers from 0 to 6, once each.

Form: `(dominoes [upTo:<upTo>])`

- upTo: whole number. The highest number. Default: 6.

Notes:

- Deal them with (deal Dominoes 7) in the start rules, which needs a hand for each player that is large enough. A domino covers eight places of the grid: use (boardless Square).

Example, as equipment:

    (dominoes)

## forEach Level (effect)

Gives: effect. Games: 47, such as board/race/reach/Siga (Sri Lanka), board/war/replacement/eliminate/all/Udat Pagada, board/race/escape/Pachih.

Does something for every level of a stack.

Form: `(forEach Level [<type>] <site> [<stackDirection>] <moves> [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- site: number. The place.
- stackDirection: FromBottom | FromTop. Where it begins. Default: FromTop.
- moves: moves. What is done, with (level) for the level.

Notes:

- Read the pieces with level:(level). Without it (what at:...) is the bottom piece and (who at:...) the top one.

Example, as consequence:

    (forEach Level (last To) (if (= (who at:(last To) level:(level)) (mover)) (addScore Mover 1)))

## forEach Level (sites)

Gives: sites. Games: 1, such as math/So Long Sucker.

The levels of a stack that pass a condition, as a set of numbers.

Form: `(forEach Level [<type>] at:<at> [<stackDirection>] [if:<if>] [startAt:<startAt>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- stackDirection: FromBottom | FromTop. Where it begins. Default: FromTop.
- if: condition. The condition, with (level) for the level.
- startAt: number. The level to begin at.

Examples, as sites:

    (forEach Level at:(site))
    (forEach Level at:(last To) if:(= (who at:(last To) level:(level)) (mover)))

## is Flat

Gives: condition. Games: 29, such as board/space/line/Spline, board/space/group/Spao, board/space/pattern/Spyramid.

Whether a ball at a place would lie on something: on the board, or on four balls.

Form: `(is Flat [<value>])`

- value: number. The place. Default: (to).

Notes:

- For boards of balls on balls, (square 4 pyramidal:True): (move Add (to (sites Empty) if:(is Flat))).

Example, as condition:

    (is Flat)

## is Path

Gives: condition. Games: 5, such as math/graph/Sim, math/graph/MaxMatch, math/graph/DisPath.

Whether the lines of a player make a path or a circle of a length.

Form: `(is Path <type> [from:<from>] <who> | <role> length:<length> [closed:<closed>])`

- type: Vertex | Edge | Cell. What the path is made of. Write Edge.
- from: number. Where the path begins. Default: (last To). Not in this version.
- who: (player ...). The player, as (player ...). Not in this version.
- role: RoleType word. The player whose lines count.
- length: range. How many lines it has.
- closed: condition. Whether it has to be a circle. Default: False.

Examples, as condition:

    (is Path Edge Mover length:(exact 4))
    (is Path Edge Mover length:(exact 3) closed:True)

## is PipsMatch

Gives: condition. Games: 1, such as dominoes/Block.

Whether the numbers of a domino are the same as those next to it on its neighbours.

Form: `(is PipsMatch [<value>])`

- value: number. The place. Default: (last To).

Example, as condition:

    (is PipsMatch)

## is PyramidCorners

Gives: condition. Games: 1, such as board/space/pattern/Spyramid.

Whether four pieces are the corners of a square on a board of balls on balls, seen from a place.

Form: `(is PyramidCorners [{<walk> ..}] [<type>] [from:<from>] [what:<what> | whats:{<whats> ..}] [froms:<froms>])`

- walk: list of F | L | R. The way from one corner to the next.
- type: Vertex | Edge | Cell. Default: that of the board.
- from: number. The place. Default: (last To).
- what: number. The piece, by number. Default: that on the place.
- whats: list of numbers. The pieces of the corners, by number.
- froms: sites. Several places.

Example, as condition:

    (is PyramidCorners)

## is SidesMatch

Gives: condition. Games: 1, such as board/space/connection/Trax.

Whether the lines of a tile go on in the tiles next to it, with the same colours.

Form: `(is SidesMatch [<value>])`

- value: number. The place of the tile. Default: (last To).

Example, as condition:

    (is SidesMatch)

## last LevelTo

Gives: number. Games: 8, such as board/race/reach/Sik, board/race/escape/Tsun K'i, board/race/reach/Sig wa Duqqan (Houmt al-Arbah).

The level at which the last move ended.

Form: `(last LevelTo [afterConsequence:<afterConsequence>])`

- afterConsequence: condition. Whether the effects of the move count as well. Default: False.

Notes:

- After (move Add ...) it is the level of the new piece. After the move of a piece it is the level written in its (to ... level:...), and without one it is 0, also when the piece has come to lie on others. (topLevel at:(last To)) is the level on top.

Example, as number:

    (last LevelTo)

## level

Gives: number. Games: 70, such as board/race/reach/Gyan Chaupar, board/race/escape/Uturu Uturu Kaida, board/war/replacement/eliminate/all/Udat Pagada.

The level that the rules are at, inside (forEach Level ...) and in from: and to: with levels.

Form: `(level)`

Example, as number:

    (level)

## noStackOn

Gives: rule for every move. Games: 3, such as board/space/pattern/Spyramid, board/space/connection/Spought, board/space/line/Spline+.

Forbids every move that puts a ball on places where a ball is not carried.

Form: `(noStackOn Fallen)`

Example, as rule for every move:

    (noStackOn Fallen)

## path

Gives: path. Games: 1, such as board/space/connection/Trax.

One line on a tile, from side to side.
Side 0 is the one to the north, and the others follow clockwise.

Form: `(path from:<from> [slotsFrom:<slotsFrom>] to:<to> [slotsTo:<slotsTo>] colour:<colour>)`

- from: whole number. The side where it begins.
- slotsFrom: whole number. Which of the places on that side. Default: 0.
- to: whole number. The side where it ends.
- slotsTo: whole number. Which of the places on that side. Default: 0.
- colour: whole number. The number of the player whose line it is.

Example, as path:

    (path from:0 to:2 colour:1)

## pathExtent

Gives: number. Games: 1, such as board/space/connection/Trax.

How far the longest line of a colour through a place reaches across the board, as a number of rows or columns.

Form: `(pathExtent [<colour>] [<start> | <regionStart>])`

- colour: number. The number of the player whose line it is. Default: (mover).
- start: number. The place. Default: (last To).
- regionStart: sites. Several places.

Example, as number:

    (pathExtent (mover))

## place Stack

Gives: start rule. Games: 134 (1 only with an option), such as board/space/line/Agilidade, board/hunt/Bagha Guti, board/sow/other/Sowing.

Puts a stack on a place at the start.

Form: `(place Stack <item> | items:{<items> ..} [<container>] [<type>] [<loc> | {<locs> ..} | <region> | coord:<coord> | {<coords> ..}] [count:<count> | counts:{<counts> ..}] [state:<state>] [rotation:<rotation>] [value:<value>])`

- item: text. The name of one piece, for a stack of the same.
- items: list of texts. The names of the pieces, from the bottom up.
- container: text. "Hand" for the hands.
- type: Vertex | Edge | Cell. Default: that of the board.
- loc: number. The place, by number.
- locs: list of numbers. The places, by number.
- region: sites. The places, as a set.
- coord: text. The place, by name.
- coords: list of texts. The places, by name.
- count: number. How many of the same piece, or of each of the items. Default: 1.
- counts: list of numbers. The heights of the stacks of one piece, one number for each place.
- state: number. The state of the pieces. Default: 0.
- rotation: number. The rotation of the pieces. Default: 0.
- value: number. The value of the pieces. Default: 0.

Notes:

- With items: there can be only one place, and counts: does nothing. For more places write (forEach Site (sites {0 1}) (place Stack items:{"Disc1" "Disc2"} (site))).
- The names have the number of the player at their end, as in (place ...).

Examples, as start rule:

    (place Stack items:{"Counter2" "Counter1"} 0)
    (place Stack "Disc1" coord:"A1" count:5)
    (place Stack "Disc1" (sites Bottom) count:2)

## rotation

Gives: number. Games: 1, such as board/war/replacement/eliminate/target/Kriegsspiel.

Which way a piece is turned, as a number of steps clockwise. 0 is the way it stands at the start.

Form: `(rotation [<type>] at:<at> [level:<level>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. The level. Default: 0.

Example, as number:

    (rotation at:(last To))

## rotations

Gives: list of numbers. Games: 1, such as board/space/connection/Trax.

The turns that lead to some directions, for a tile that can be laid in several ways.

Form: `(rotations <directionOfRotation> | {<directionsOfRotation> ..})`

- directionOfRotation: AbsoluteDirection word. The directions.
- directionsOfRotation: list of AbsoluteDirection words. The directions.

Examples, as list of numbers:

    (rotations Orthogonal)
    (rotations {N E})

## set Rotation

Gives: effect. Games: 1, such as board/war/replacement/eliminate/target/Kriegsspiel.

Turns a piece. As a move it lets the player choose; in (then ...) all turns it gives are done, so that only the last one counts.

Form: `(set Rotation [<to>] [{<directions> ..} | <direction>] [previous:<previous>] [next:<next>] [(then ...)])`

- to: (to ...). The piece, as (to place). Default: (to (from)). In (then ...) that is nothing: write (to (last To)).
- directions: list of numbers. The ways it can be turned, as numbers of steps clockwise from the start.
- direction: number. The way it is turned.
- previous: condition. Whether one step to the left of now is possible too. Default: True.
- next: condition. Whether one step to the right of now is possible too. Default: True.

Notes:

- Always write previous:False next:False beside a direction. Without them one step to each side is added, so that (then (set Rotation (to (last To)) 3)) ends with a step to the right instead of 3.
- The rotation changes what Forward means for the piece.

Examples, as consequence:

    (set Rotation)
    (set Rotation (to (last To)) next:False)

## sites LargePiece

Gives: sites. Games: 1, such as board/war/replacement/eliminate/all/Battleships.

All places that a large piece covers.

Form: `(sites LargePiece [<type>] at:<at>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. Its first place.

Example, as sites:

    (sites LargePiece at:(last To))

## sites Support

Gives: sites. Games: 2, such as board/space/territory/Spirit, board/space/territory/Spargo.

The places of balls that carry another ball.

Form: `(sites Support [<type>] [<index>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- index: number. Does nothing here.

Example, as sites:

    (sites Support)

## size Stack

Gives: number. Games: 88, such as board/space/line/Connect Four, board/sow/other/Sowing, board/space/territory/Lava.

How many pieces lie on a place, or on several places together.

Form: `(size Stack [<type>] [in:<in> | at:<at>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. Several places.
- at: number. One place. Default: (last To).

Examples, as number:

    (size Stack at:(last To))
    (size Stack in:(sites Occupied by:Mover))

## take Domino

Gives: effect. Games: 1, such as dominoes/Block.

Takes a domino at random from those that are left and puts it in the hand of the player.

Form: `(take Domino [(then ...)])`

Example, as consequence:

    (take Domino)

## tile

Gives: equipment. Games: 17, such as board/space/blocking/Domineering, board/space/line/Bravalath, board/space/territory/Paintbucket.

A piece that covers several places, or a tile with lines from side to side.

Form: `(tile <name> [<role>] [{<walk> ..} | {{<walks> ..} ..}] [numSides:<numSides>] [slots:{<slots> ..} | slotsPerSide:<slotsPerSide>] [{<paths> ..}] [<flips>] [<generator>] [maxState:<maxState>] [maxCount:<maxCount>] [maxValue:<maxValue>])`

- name: text. The name.
- role: RoleType word. The owner.
- walk: list of F | L | R. The shape, as steps from its first place: F goes on by one place, L and R turn.
- walks: list of lists of F | L | R. Several walks from the same place, for shapes with branches.
- numSides: whole number. The number of sides of a tile. Write 4 on a square board.
- slots: list of whole numbers. How many lines each side takes.
- slotsPerSide: whole number. How many lines every side takes. Default: 1.
- paths: list of (path ...). The lines.
- flips: (flips ...). The states that (flip ...) changes into each other.
- generator: moves. What the tile can do, for (forEach Piece).
- maxState: whole number. The largest state.
- maxCount: whole number. The largest pile.
- maxValue: whole number. The largest value.

Notes:

- {F F R F} covers four places: the first one and one for each F.
- The state of a large piece is the way it is turned. (move Add (to ...)) offers every way that fits; (piece (mover) state:0) allows only the first.
- It is the first place that (what at:...) and (last To) speak of. The others are not empty either; (sites LargePiece at:...) lists all.

Examples, as equipment:

    (tile "Vert" P2 {F} numSides:4)
    (tile "Ell" Each {F F R F} numSides:4)
    (tile "TileX" numSides:4 { (path from:0 to:2 colour:1) (path from:1 to:3 colour:2) })

## topLevel

Gives: number. Games: 25, such as puzzle/planning/Tower of Hanoi, board/war/replacement/eliminate/all/Tablas Astronomias, board/space/line/Gobblet Gobblers.

The level of the top piece of a place. The bottom is 0.

Form: `(topLevel [<type>] at:<at>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.

Notes:

- It is one less than (size Stack ...). For an empty place it is 0 as well.

Example, as number:

    (topLevel at:(last To))

## where Level

Gives: number. Games: 7, such as board/race/reach/Sik, experimental/Netted, board/race/reach/Sig wa Duqqan (Houmt al-Arbah).

The level of a piece on a place, or -1 if it is not there.

Form 1: `(where Level <namePiece> <indexPlayer> | <role> [state:<state>] [<type>] at:<at> [fromTop:<fromTop>])` By name and owner.

- namePiece: text. The name of the piece, without the number of the player.
- indexPlayer: number. The number of its owner.
- role: RoleType word. Its owner.
- state: number. The state it has to have.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- fromTop: condition. Whether the search begins at the top. Default: True.

Form 2: `(where Level <what> [<type>] at:<at> [fromTop:<fromTop>])` By number.

- what: number. The number of the piece.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- fromTop: condition. Whether the search begins at the top. Default: True.

Examples, as number:

    (where Level "Pawn" Mover at:(last To))
    (where Level (id "King" Next) at:(last To))

## domino

Gives: equipment. Not in this version: a file that uses it is refused.

One domino.

Form: `(domino <name> <role> value:<value> value2:<value2> [<generator>])`

- name: text. The name.
- role: RoleType word. The owner.
- value: whole number. The first number.
- value2: whole number. The second number.
- generator: moves. What it can do.

Not in this version, as equipment:

    (domino "Domino45" Shared value:4 value2:5)

## last LevelFrom

Gives: number. Not in this version: a file that uses it is refused.

The level from which the last move started.

Form: `(last LevelFrom [afterConsequence:<afterConsequence>])`

- afterConsequence: condition. Whether the effects of the move count as well. Default: False.

Not in this version, as number:

    (last LevelFrom)

## size LargePiece

Gives: number. Not in this version: a file that uses it is refused.

How many places large pieces cover.

Form: `(size LargePiece [<type>] in:<in> | at:<at>)`

- type: Vertex | Edge | Cell. Default: that of the board.
- in: sites. The places to look at.
- at: number. The place.

Not in this version, as number:

    (size LargePiece at:(last To))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
