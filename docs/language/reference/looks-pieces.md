# How pieces look

How the pieces look. The rules stand in `(metadata (graphics { ... }))` as those for the board. The name of a piece decides its drawing: `(piece "Pawn" Each)` needs nothing here.

## hiddenImage

Gives: graphics. Games: 2, such as puzzle/planning/Monty Hall Problem, board/race/reach/Geister.

The picture for a piece that the player cannot see.

Form: `(hiddenImage <image>)`

- image: text. The name of the picture, or "null" for none.

Example, as graphics:

    (hiddenImage "door")

## piece AddStateToName

Gives: graphics. Games: 2, such as math/hand/Morra, math/hand/Chopsticks.

Adds the state of a piece to its name when its drawing is looked for, so that every state has its own.

Form: `(piece AddStateToName [<roleType>] [piece:<piece>] [container:<container>] [state:<state>] [value:<value>] [<name>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- piece: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- name: text. Does nothing here.

Example, as graphics:

    (piece AddStateToName)

## piece Background

Gives: graphics. Games: 27, such as experimental/Ecosys, board/space/group/Brain Coral, board/race/reach/Geister.

A picture or letters under a piece.

Form: `(piece Background [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] [image:<image>] [text:<text>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- image: text. The name of a picture.
- text: text. Letters.
- fillColour: (colour ...). The colour of the picture. Default: that of the piece.
- edgeColour: (colour ...). The colour of its line. Default: that of the piece.
- scale: written decimal. Its size compared with the piece. Default: 1.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.
- rotation: whole number. How far it is turned clockwise, in degrees. Default: 0.
- offsetX: written decimal. How far to the right, as a part of the place. Default: 0.
- offsetY: written decimal. How far down. Default: 0.

Example, as graphics:

    (piece Background "Han" image:"octagon" fillColour:(colour White) edgeColour:(colour White))

## piece Colour

Gives: graphics. Games: 137 (1 only with an option), such as puzzle/deduction/N Queens, board/space/group/Spao, board/space/blocking/Slimetrail.

The colours of a piece.

Form: `(piece Colour [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] [fillColour:<fillColour>] [strokeColour:<strokeColour>] [secondaryColour:<secondaryColour>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece, with or without the number of the player. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- fillColour: (colour ...). Its colour. Default: that of the player.
- strokeColour: (colour ...). The colour of its line.
- secondaryColour: (colour ...). The colour of its dots or letters.

Notes:

- With state: a piece that turns over can show another colour.

Examples, as graphics:

    (piece Colour P2 "CounterStar" fillColour:(colour Red))
    (piece Colour "Disc" state:2 fillColour:(colour Black))

## piece ExtendName

Gives: graphics. Games: 19, such as board/war/replacement/checkmate/shogi/Tobi Shogi, board/war/replacement/checkmate/xiangqi/MiniXiangqi, board/war/leaping/lines/Zamma.

Adds letters to the name of a piece when its drawing is looked for.

Form: `(piece ExtendName [<roleType>] [piece:<piece>] [container:<container>] [state:<state>] [value:<value>] [<name>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- piece: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- name: text. The letters.

Example, as graphics:

    (piece ExtendName P2 "2")

## piece Families

Gives: graphics. Games: 172, such as board/war/replacement/eliminate/target/Capture the Queen, board/hunt/Wolf and Sheep, board/space/blocking/Gurvan Xudag.

Which set of drawings is used where several exist. The first one that is named counts.

Form: `(piece Families {<pieceFamilies> ..})`

- pieceFamilies: list of texts. The sets, the usual one first.

Notes:

- "Defined" and "Themed" are the usual drawings, "Abstract" makes every piece a plain counter. Any other name is added to the name of the piece when its drawing is looked for.

Example, as graphics:

    (piece Families {"Defined" "Microsoft" "Pragmata" "Symbola"})

## piece Foreground

Gives: graphics. Games: 44, such as experimental/Ecosys, board/race/score/Pasa, board/war/replacement/eliminate/all/Daldos.

A picture or letters over a piece.

Form: `(piece Foreground [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] [image:<image>] [text:<text>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- image: text. The name of a picture.
- text: text. Letters.
- fillColour: (colour ...). The colour of the picture. Default: that of the piece.
- edgeColour: (colour ...). The colour of its line. Default: that of the piece.
- scale: written decimal. Its size compared with the piece. Default: 1.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.
- rotation: whole number. How far it is turned clockwise, in degrees. Default: 0.
- offsetX: written decimal. How far to the right, as a part of the place. Default: 0.
- offsetY: written decimal. How far down. Default: 0.

Example, as graphics:

    (piece Foreground)

## piece Rename

Gives: graphics. Games: 34, such as puzzle/deduction/N Queens, board/space/line/Winkers, board/hunt/Uxrijn Ever.

Draws a piece as if it had another name. This is how a piece gets the drawing of your choice.

Form: `(piece Rename [<roleType>] [piece:<piece>] [container:<container>] [state:<state>] [value:<value>] [<name>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- piece: text. The piece, with or without the number of the player. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- name: text. The name of a drawing, see pictures.md.

Examples, as graphics:

    (piece Rename piece:"Disc" "star")
    (piece Rename piece:"Die" "Triangle")

## piece Rotate

Gives: graphics. Games: 30, such as board/race/reach/Bombardment, board/race/escape/Dodgem, board/war/replacement/checkmate/shogi/Hasami Shogi.

Turns the drawing of a piece.

Form: `(piece Rotate [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] degrees:<degrees>)`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- degrees: whole number. How far, clockwise.

Example, as graphics:

    (piece Rotate P2 degrees:90)

## piece Scale

Gives: graphics. Games: 275, such as board/space/line/Spline, board/space/group/Spao, board/space/blocking/Col.

The size of a piece compared with its place. 0.9 is usual.

Form: `(piece Scale [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] [<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>])`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- container: whole number. Only on this board or hand, by number.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- scale: written decimal. Its size.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.

Examples, as graphics:

    (piece Scale "Pawn" .5)
    (piece Scale "Disc" .5)

## piece Style

Gives: graphics. Games: 15, such as puzzle/planning/N Puzzles, board/race/escape/Kints, board/race/reach/Nebakuthana.

Draws a piece by special rules.

Form: `(piece Style [<roleType>] [<pieceName>] <componentStyleType>)`

- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- componentStyleType: ComponentStyleType word. The style.

Example, as graphics:

    (piece Style ExtendedShogi)

## show Piece

Gives: graphics. Games: 23 (1 only with an option), such as experimental/Ecosys, board/space/territory/Chucka, board/war/replacement/eliminate/all/Tank Tactics.

Writes the state or the value of a piece on it.

Form: `(show Piece <showDataType> [<roleType>] [<pieceName>] [<location>] [offsetImage:<offsetImage>] [valueOutline:<valueOutline>] [scale:<scale>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- showDataType: State | Value. Which number.
- roleType: RoleType word. The player whose piece it is. Default: everybody.
- pieceName: text. The piece. Default: all.
- location: None | CornerLeft | CornerRight | Top | Middle. Where it is written. Default: CornerLeft.
- offsetImage: true or false. Whether the drawing makes room for it. Default: False.
- valueOutline: true or false. Does nothing here: the number always has a rim.
- scale: written decimal. Its size. Default: 1.
- offsetX: written decimal. How far to the right. Default: 0.
- offsetY: written decimal. How far down. Default: 0.

Examples, as graphics:

    (show Piece State)
    (show Piece Value)

## stackType

Gives: graphics. Games: 140, such as board/space/line/Connect Four, board/hunt/Bagha Guti, puzzle/planning/Tower of Hanoi.

How several pieces on one place are drawn.

Form: `(stackType [<roleType>] [<name>] [<index>] [<graphElementType>] [sites:{<sites> ..} | site:<site>] [state:<state>] [value:<value>] <stackType> [<scale>] [limit:<limit>])`

- roleType: RoleType word. The player whose board or hand it is.
- name: text. "Board" or "Hand".
- index: whole number. The board or hand, by number.
- graphElementType: Vertex | Edge | Cell. The kind of place. Default: that of the board.
- sites: list of whole numbers. Only on these places.
- site: whole number. Only on this place.
- state: whole number. Only with this state.
- value: whole number. Only with this value.
- stackType: PieceStackType word. The way.
- scale: written decimal. How far apart the pieces lie. Default: 1.
- limit: whole number. For Backgammon: how many lie in one column. Default: 5.

Examples, as graphics:

    (stackType Ground)
    (stackType "Board" Count)
    (stackType Backgammon)

## suitRanking

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

The order of the suits of cards.

Form: `(suitRanking {<suitRanking> ..})`

Example, as graphics:

    (suitRanking {Spades Hearts Diamonds Clubs})

## piece Hidden

Gives: graphics. Not in this version: a file that uses it is refused.

Refused, here as in Java. For a piece that nobody sees use (piece Rename piece:"Name" "null").

Form 1: `(piece Hidden [<roleType>] [piece:<piece>] [container:<container>] [state:<state>] [value:<value>] [<name>])` For setting the name of a piece.

- roleType: RoleType word. Player whose index is to be matched.
- piece: text. Base piece name to match.
- container: whole number. Container index to match.
- state: whole number. State to match.
- value: whole number. Value to match.
- name: text. Text to use.

Form 2: `(piece Hidden [<roleType>] [<pieceName>] [container:<container>] [state:<state>] [value:<value>] [image:<image>] [text:<text>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])` For setting the background or foreground image of a piece.

- roleType: RoleType word. Player whose index is to be matched.
- pieceName: text. Base piece name to match.
- container: whole number. Container index to match.
- state: whole number. State to match.
- value: whole number. Value to match.
- image: text. Name of the image to draw.
- text: text. Text string to draw.
- fillColour: (colour ...). Colour for the inner sections of the image. Default value is the fill colour of the component.
- edgeColour: (colour ...). Colour for the edges of the image. Default value is the edge colour of the component.
- scale: written decimal. Scale for the drawn image relative to the cell size of the container. Default: 1.0.
- scaleX: written decimal. Scale for the drawn image, relative to the cell size of the container, along x-axis. Default: 1.0.
- scaleY: written decimal. Scale for the drawn image, relative to the cell size of the container, along y-axis. Default: 1.0.
- rotation: whole number. Amount of rotation for drawn image.
- offsetX: written decimal. Offset distance percentage to push the image to the right. Default: 0.
- offsetY: written decimal. Offset distance percentage to push the image down. Default: 0.

Wrong, as graphics:

    (piece Hidden)

## ComponentStyleType

Special ways of drawing pieces.
Taken by piece Style.

- Piece: The usual way.
- Text: Its name as letters.
- Tile: A tile that fills its place.
- Card: The usual way.
- Die: A die.
- Domino: A domino.
- LargePiece: The same as Tile.
- ExtendedShogi: A wooden piece of shogi with the sign on it, turned to the player.
- ExtendedXiangqi: A round piece of xiangqi with the sign on it.
- NativeAmericanDice: The sticks that some American games use as dice.

## PieceStackType

The ways to draw several pieces on one place.
Taken by stackType.

- Default: One on top of the other, each a little higher.
- Ground: Side by side: up to four in the corners of the place, more in rows.
- GroundDynamic: Like Ground, but two pieces lie next to each other.
- Reverse: The same as Default.
- Fan: Spread like cards in a hand.
- FanAlternating: Spread to the left and to the right in turn.
- None: All in the same spot, so that only the top one is seen.
- Backgammon: In a column from the edge of the board, five and then on top of them.
- Count: One piece of each kind, with the number of pieces.
- DefaultAndCount: Like Default, with the number of pieces.
- CountColoured: One piece of each kind, with a number for each player.
- Ring: In a ring around the middle of the place.
- TowardsCenter: In a row to the middle of the board.

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
