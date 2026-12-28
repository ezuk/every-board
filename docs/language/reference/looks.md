# How a game looks

How the board looks. These rules stand in `(metadata (graphics { ... }))` behind the game and change nothing in the play. A game without them is drawn plainly: start with one line, `(board Style ...)`, and the colours that the rulebook names.

Colours: `(colour Red)`, `(colour 200 180 140)`, `(colour "#c8b48c")`. A picture is one of the names in pictures.md.

## board Background

Gives: graphics. Games: 80 (1 only with an option), such as board/space/blocking/Lewthwaite's Game, board/space/line/Roll-Ing to Four, board/space/group/Make Muster.

A picture behind the board. Without a name it is a plain slab around it.

Form: `(board Background [image:<image>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- image: text. The name of a picture.
- fillColour: (colour ...). Its colour. Default: that of Phase0.
- edgeColour: (colour ...). The colour of its line. Default: that of OuterEdges.
- scale: written decimal. Its size compared with the board. Default: 1.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.
- rotation: whole number. How far it is turned clockwise, in degrees. Default: 0.
- offsetX: written decimal. How far to the right, as a part of the board. Default: 0.
- offsetY: written decimal. How far down, as a part of the board. Default: 0.

Example, as graphics:

    (board Background image:"octagon" fillColour:(colour White) edgeColour:(colour White) scale:1.2)

## board Checkered

Gives: graphics. Games: 12, such as board/war/replacement/eliminate/all/Triad, board/war/replacement/checkmate/chaturanga/Tsatsarandi, board/race/fill/Barca.

Gives neighbouring cells different colours.

Form: `(board Checkered [<value>])`

- value: true or false. Whether it does. Default: True.

Notes:

- The colours are those of Phase0, Phase1 and so on. Style Chess does it by itself.

Example, as graphics:

    (board Checkered)

## board Colour

Gives: graphics. Games: 330 (2 only with an option), such as puzzle/deduction/Latin Square, board/space/line/Broken Line, board/space/blocking/T'uk T'uk.

The colour of a part of the board.

Form: `(board Colour <boardGraphicsType> <colour>)`

- boardGraphicsType: BoardGraphicsType word. The part.
- colour: (colour ...). The colour.

Examples, as graphics:

    (board Colour Phase0 (colour 235 210 170))
    (board Colour InnerEdges (colour DarkBrown))

## board Curvature

Gives: graphics. No game uses it.

How far curved lines bend.

Form: `(board Curvature <curveOffset>)`

- curveOffset: written decimal. The bend, as a part of the length of the line.

Example, as graphics:

    (board Curvature 0.45)

## board Foreground

Gives: graphics. Games: 1, such as board/war/replacement/eliminate/all/MensaSpiel.

A picture in front of the board. Without a name it is a plain slab around it.

Form: `(board Foreground [image:<image>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- image: text. The name of a picture.
- fillColour: (colour ...). Its colour. Default: that of Phase0.
- edgeColour: (colour ...). The colour of its line. Default: that of OuterEdges.
- scale: written decimal. Its size compared with the board. Default: 1.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.
- rotation: whole number. How far it is turned clockwise, in degrees. Default: 0.
- offsetX: written decimal. How far to the right, as a part of the board. Default: 0.
- offsetY: written decimal. How far down, as a part of the board. Default: 0.

Example, as graphics:

    (board Foreground)

## board Placement

Gives: graphics. Games: 8, such as board/space/line/Quarto, board/race/reach/Paradis, board/space/pattern/Quantik.

The size of the board in its room, 1 as usual.

Form: `(board Placement [scale:<scale>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- scale: written decimal. The size.
- offsetX: written decimal. Does nothing here: the app places the board.
- offsetY: written decimal. Does nothing here.

Example, as graphics:

    (board Placement scale:0.8)

## board Style

Gives: graphics. Games: 605, such as experimental/graph_theory/Oriath, board/space/line/Gomoku, math/graph/Sim.

What kind of board it is. It decides how lines and cells are drawn and where the pieces of special boards stand.

Form: `(board Style <containerStyleType> [replaceComponentsWithFilledCells:<replaceComponentsWithFilledCells>])`

- containerStyleType: ContainerStyleType word. The style. Default: Board on cells, Graph on points and edges, Puzzle for puzzles.
- replaceComponentsWithFilledCells: true or false. Whether cells are filled with the colour of their owner instead of carrying a piece. Default: False.

Notes:

- Choose the style for how it draws, not for its name: Chess for every board of dark and light squares, Go for thin lines with stones on the points, Graph for lines with round points, Tafl and Shogi for one colour of cells.
- A board made with (mancalaBoard ...) gets Mancala by itself.

Examples, as graphics:

    (board Style Chess)
    (board Style Go)

## board StyleThickness

Gives: graphics. Games: 90 (1 only with an option), such as board/space/line/Broken Line, math/graph/Wagner, puzzle/planning/Peg Solitaire.

How thick a part of the board is drawn, 1 as usual.

Form: `(board StyleThickness <boardGraphicsType> <thickness>)`

- boardGraphicsType: BoardGraphicsType word. The part. For InnerVertices and OuterVertices it is the size of the points.
- thickness: written decimal. How many times as thick. The most is 10.

Examples, as graphics:

    (board StyleThickness OuterEdges 2.0)
    (board StyleThickness InnerVertices 0)

## colour

Gives: colour. Games: 624 (1 only with an option), such as experimental/graph_theory/Oriath, board/space/line/Gomoku, puzzle/deduction/Latin Square.

A colour.

Form 1: `(colour <r> <g> <b>)` By red, green and blue.

- r: whole number. Red, 0 to 255.
- g: whole number. Green, 0 to 255.
- b: whole number. Blue, 0 to 255.

Form 2: `(colour <r> <g> <b> <a>)` By red, green, blue and how solid it is.

- r: whole number. Red, 0 to 255.
- g: whole number. Green, 0 to 255.
- b: whole number. Blue, 0 to 255.
- a: whole number. How solid it is: 0 cannot be seen, 255 hides what is below.

Form 3: `(colour <hexCode>)` By digits.

- hexCode: text. Six digits, with or without #.

Form 4: `(colour <type>)` By name.

- type: UserColourType word. A name.

Examples, as colour:

    (colour 255 0 0)
    (colour 255 0 0 127)
    (colour "#00ff1a")
    (colour DarkBlue)

## graphics

Gives: all graphics. Games: 1147, such as experimental/graph_theory/Oriath, board/space/line/Gomoku, puzzle/deduction/Latin Square.

How the game looks: colours, the style of the board, pictures and marks.

Form: `(graphics [<item> | {<items> ..}])`

- item: graphics. One setting.
- items: list of graphics. The settings.

Notes:

- It never changes the rules. A setting that this version cannot follow is passed over without a word.
- When two settings say the same thing about the same piece or part, the first one counts.
- Ready-made definitions are not filled in here: write the settings out.

Example, as all graphics:

    (graphics { (board Style Chess) (player Colour P1 (colour White)) (player Colour P2 (colour Black)) })

## no Board

Gives: graphics. Games: 9, such as math/nim/Chomp, puzzle/planning/Monty Hall Problem, math/hand/Rock-Paper-Scissors.

Leaves the board out, so that only pieces and marks are seen.

Form: `(no Board [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (no Board)

## no Curves

Gives: graphics. Games: 2, such as board/space/line/Shisima, board/space/blocking/Mu Torere.

Draws curved lines straight.

Form: `(no Curves [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (no Curves)

## player Colour

Gives: graphics. Games: 343 (1 only with an option), such as experimental/graph_theory/Oriath, board/space/line/Gomoku, board/space/blocking/Domineering.

The colour of a player: of the pieces, the name and the marks.

Form: `(player Colour <roleType> <colour>)`

- roleType: RoleType word. The player. Neutral and Shared work as well.
- colour: (colour ...). The colour.

Example, as graphics:

    (player Colour P1 (colour White))

## player Name

Gives: graphics. Games: 7, such as board/space/line/Tic-Tac-Mo, board/war/replacement/checkmate/chess/Spartan Chess, board/race/fill/Suffragetto.

What a player is called, instead of "Player 1".

Form: `(player Name <roleType> <name>)`

- roleType: RoleType word. The player.
- name: text. The name.

Example, as graphics:

    (player Name P1 "Fox")

## region Colour

Gives: graphics. Games: 86 (2 only with an option), such as board/space/connection/Y (Hex), puzzle/deduction/Sudoku X, board/space/group/Gygoreg.

The colour of some places.

Form: `(region Colour [<region>] [<roleType>] [<graphElementType>] [{<sites> ..} | <site>] [<sites>] [regionSiteType:<regionSiteType>] [<colour>] [scale:<scale>])`

- region: text. The name of a region.
- roleType: RoleType word. The player whose region it is.
- graphElementType: Vertex | Edge | Cell. What is coloured: Cell fills cells, Edge draws lines, Vertex draws points. Default: that of the board.
- sites: list of whole numbers. The places.
- site: whole number. One place.
- sites: sites. The places, as a set.
- regionSiteType: Vertex | Edge | Cell. What kind of place the region is made of. With Edge regionSiteType:Cell the outline of the cells is drawn. Default: that of the board.
- colour: (colour ...). The colour. Default: for lines that of their owner.
- scale: written decimal. How thick lines are. Default: 1.

Notes:

- The places can depend on the position: a rule such as (sites Occupied by:P1) is asked again after every move.

Examples, as graphics:

    (region Colour "Home" Edge regionSiteType:Cell (colour Black))
    (region Colour (sites Corners) (colour LightGrey))
    (region Colour P1 Edge regionSiteType:Cell (colour Red))

## show AsHoles

Gives: graphics. Games: 6, such as board/sow/four_rows/Katro Bevohoka, board/sow/two_rows/Toguz Kumalak, board/sow/two_rows/Deka.

Draws some holes of a sowing board square or oval.

Form 1: `(show AsHoles {<indices> ..} <type>)` Holes by number, with their shape.

- indices: list of whole numbers. The holes, by number.
- type: Square | Oval. The shape.

Form 2: `(show AsHoles [<type>] [<additionalValue>])` Changes nothing.

- type: Vertex | Edge | Cell. Does nothing here. Default: that of the board.
- additionalValue: whole number. Does nothing here.

Example, as graphics:

    (show AsHoles {5 10} Square)

## show Check

Gives: graphics. Games: 65, such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/replacement/checkmate/chess/1D Chess, board/war/replacement/eliminate/target/Shogun.

Marks a piece while it can be taken.

Form: `(show Check [<roleType>] [<pieceName>])`

- roleType: RoleType word. Whose piece. Default: everybody's.
- pieceName: text. The name of the piece, without the number.

Example, as graphics:

    (show Check "King")

## show Cost

Gives: graphics. Games: 4, such as experimental/graph_theory/Ciri Amber, experimental/graph_theory/Onek Rong, experimental/graph_theory/OddEvenTree.

Writes the cost of each place on it.

Form: `(show Cost [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (show Cost)

## show CurvedEdges

Gives: graphics. No game uses it.

Whether curved lines are drawn.

Form: `(show CurvedEdges [<value>])`

- value: true or false. Whether they are. Default: True.

Example, as graphics:

    (show CurvedEdges False)

## show Edges

Gives: graphics. Games: 264, such as experimental/graph_theory/Oriath, math/graph/Sim, board/space/blocking/Tugul Shodra.

How a group of the board's own lines looks, or Hidden to leave them out.

Form: `(show Edges [<type>] [<relationType>] [connection:<connection>] [<style>] [<colour>])`

- type: All | Inner | Outer | Interlayer. Lines inside the board, on its outline, or all. Default: All.
- relationType: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. Which neighbours they join. Default: All.
- connection: true or false. Whether it is about lines that join the middles of cells. Default: False.
- style: Thin | Thick | ThinDotted | ThickDotted | ThinDashed | ThickDashed | Hidden. How they look. Default: ThinDotted.
- colour: (colour ...). The colour. Default: LightGrey.

Examples, as graphics:

    (show Edges Diagonal Hidden)
    (show Edges Diagonal Thin)
    (show Edges Inner Hidden)

## show Line

Gives: graphics. Games: 26 (1 only with an option), such as puzzle/deduction/Sudoku Mine, board/hunt/Hund efter Hare (Thy), board/race/fill/Shanzak Kammar.

Extra lines on the board between places.

Form: `(show Line {{<lines> ..} ..} [<siteType>] [<style>] [<colour>] [scale:<scale>] [curve:{<curve> ..}] [<curveType>])`

- lines: list of lists of whole numbers. The lines, each as {from to} with the numbers of two places.
- siteType: Vertex | Edge | Cell. The kind of place. Default: Vertex.
- style: Thin | Thick | ThinDotted | ThickDotted | ThinDashed | ThickDashed | Hidden. How they look. Default: Thick.
- colour: (colour ...). The colour.
- scale: written decimal. How thick they are. Default: 1.
- curve: list of written decimals. Bends the line towards two points {x1 y1 x2 y2}. For Bezier they are places on the board, from 0 to 1.
- curveType: Spline | Bezier. How curve: is read. Default: Spline.

Examples, as graphics:

    (show Line {{1 0} {2 4}})
    (show Line {{0 1}} Cell Thick (colour Red))

## show LocalStateHoles

Gives: graphics. Games: 23, such as board/sow/other/Pic, board/sow/two_rows/Gamacha (Nobility), board/sow/four_rows/Musoro Tsoro.

Rings the holes whose state is the number of a player, in the colour of that player.

Form: `(show LocalStateHoles [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (show LocalStateHoles)

## show PlayerHoles

Gives: graphics. Games: 1, such as board/sow/two_rows/Toguz Kumalak.

Rings the hole whose number a player holds as (value Player ...).

Form: `(show PlayerHoles [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (show PlayerHoles)

## show RegionOwner

Gives: graphics. Games: 3, such as board/war/leaping/lines/Game of Solomon, board/race/reach/Tri EinStein Wurfelt Nicht, board/race/reach/EinStein Wurfelt Nicht.

Shows the regions of each player in their colour.

Form: `(show RegionOwner [<value>])`

- value: true or false. Whether it does. Default: True.

Example, as graphics:

    (show RegionOwner)

## show Score

Gives: graphics. Games: 13, such as board/space/group/Odd, board/war/replacement/eliminate/all/Surakarta, board/space/territory/Phantom Go.

When the score is shown, and as what.

Form: `(show Score [<whenScore>] [<roleType>] [<scoreReplacement>] [<scoreSuffix>])`

- whenScore: Always | Never | AtEnd. When. Default: Always.
- roleType: RoleType word. Whose score. Default: everybody's.
- scoreReplacement: number. A number to show instead of the score.
- scoreSuffix: text. Words after the number.

Notes:

- Only games with scores show them. A game that uses the score for its own counting can hide it with Never.

Examples, as graphics:

    (show Score Never)
    (show Score Always P1 " stones")

## show StraightEdges

Gives: graphics. No game uses it.

Whether straight lines are drawn.

Form: `(show StraightEdges [<value>])`

- value: true or false. Whether they are. Default: True.

Example, as graphics:

    (show StraightEdges False)

## show Symbol

Gives: graphics. Games: 147 (2 only with an option), such as board/space/blocking/Lewthwaite's Game, board/space/connection/Weave, board/space/line/Roll-Ing to Four.

A picture or a few letters on places of the board, under the pieces.

Form: `(show Symbol [<imageName>] [text:<text>] [<region>] [<roleType>] [<graphElementType>] [{<sites> ..} | <site>] [<sites>] [<boardGraphicsType>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- imageName: text. The name of a picture, see pictures.md.
- text: text. Letters instead of a picture.
- region: text. The name of a region.
- roleType: RoleType word. The player whose region it is.
- graphElementType: Vertex | Edge | Cell. The kind of place. Default: that of the board.
- sites: list of whole numbers. The places.
- site: whole number. One place.
- sites: sites. The places, as a set.
- boardGraphicsType: BoardGraphicsType word. Does nothing here.
- fillColour: (colour ...). The colour of the picture.
- edgeColour: (colour ...). The colour of its line.
- scale: written decimal. Its size compared with the place. Default: 1.
- scaleX: written decimal. Its width.
- scaleY: written decimal. Its height.
- rotation: whole number. How far it is turned clockwise, in degrees. Default: 0.
- offsetX: written decimal. How far to the right, as a part of the place. Default: 0.
- offsetY: written decimal. How far down. Default: 0.

Examples, as graphics:

    (show Symbol "water" Cell 15 scale:0.85)
    (show Symbol "star" "Home" fillColour:(colour Gold))
    (show Symbol text:"Start" Cell 0)

## adversarialPuzzle

Gives: graphics. It can be written, but changes nothing in this version. Games: 2, such as puzzle/planning/Chess Puzzle, puzzle/planning/Shogi Puzzle.

Says that the game is a puzzle with several players.

Form: `(adversarialPuzzle [<adversarialPuzzle>])`

Example, as graphics:

    (adversarialPuzzle)

## drawHint Default

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(drawHint Default)`

Example, as graphics:

    (drawHint Default)

## drawHint NextTo

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(drawHint NextTo)`

Example, as graphics:

    (drawHint NextTo)

## drawHint None

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(drawHint None)`

Example, as graphics:

    (drawHint None)

## drawHint TopLeft

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(drawHint TopLeft)`

Example, as graphics:

    (drawHint TopLeft)

## hand Placement

Gives: graphics. It can be written, but changes nothing in this version. Games: 19, such as board/race/fill/Lelac, experimental/Or Thella, board/race/reach/Paradis.

Where a hand is drawn. The app places the hands itself.

Form: `(hand Placement <player> [scale:<scale>] [offsetX:<offsetX>] [offsetY:<offsetY>] [vertical:<vertical>])`

Example, as graphics:

    (hand Placement P1 scale:1.0 offsetX:0.5 offsetY:0.5 vertical:True)

## hintLocation BetweenVertices

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(hintLocation BetweenVertices)`

Example, as graphics:

    (hintLocation BetweenVertices)

## hintLocation Default

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

Where Ludii draws the hints of a puzzle.

Form: `(hintLocation Default)`

Example, as graphics:

    (hintLocation Default)

## no Animation

Gives: graphics. It can be written, but changes nothing in this version. Games: 1, such as board/space/line/Connect Four.

For Ludii's moving pieces.

Form: `(no Animation [<value>])`

Example, as graphics:

    (no Animation)

## no Sunken

Gives: graphics. It can be written, but changes nothing in this version. Games: 16, such as puzzle/deduction/Futoshiki, board/hunt/Neg Tugal Tuux, puzzle/planning/Labirintus.

For Ludii's drawing of points.

Form: `(no Sunken [<value>])`

Example, as graphics:

    (no Sunken)

## show EdgeDirections

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

For arrows on lines in Ludii.

Form: `(show EdgeDirections [<value>])`

Example, as graphics:

    (show EdgeDirections)

## show Pits

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

For the marks of holes in Ludii.

Form: `(show Pits [<value>])`

Example, as graphics:

    (show Pits)

## show PossibleMoves

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

The app shows the possible moves by itself.

Form: `(show PossibleMoves [<value>])`

Example, as graphics:

    (show PossibleMoves)

## show SiteIndex

Gives: graphics. It can be written, but changes nothing in this version. No game uses it.

For the numbers of places in Ludii.

Form 1: `(show SiteIndex {<indices> ..} <type>)` For showing properties on the holes.

Form 2: `(show SiteIndex [<type>] [<additionalValue>])` For showing the index of sites on the board.

Example, as graphics:

    (show SiteIndex Cell 5)

## board Hidden

Gives: graphics. Not in this version: a file that uses it is refused.

Refused, here as in Java. (no Board) leaves the board out.

Form: `(board Hidden [image:<image>] [fillColour:<fillColour>] [edgeColour:<edgeColour>] [scale:<scale>] [scaleX:<scaleX>] [scaleY:<scaleY>] [rotation:<rotation>] [offsetX:<offsetX>] [offsetY:<offsetY>])`

- image: text. Name of the image to draw. Default value is an outline around the board.
- fillColour: (colour ...). Colour for the inner sections of the image. Default value is the phase 0 colour of the board.
- edgeColour: (colour ...). Colour for the edges of the image. Default value is the outer edge colour of the board.
- scale: written decimal. Scale for the drawn image relative to the size of the board. Default: 1.0.
- scaleX: written decimal. Scale for the drawn image, relative to the cell size of the container, along x-axis. Default: 1.0.
- scaleY: written decimal. Scale for the drawn image, relative to the cell size of the container, along y-axis. Default: 1.0.
- rotation: whole number. Rotation of the drawn image (clockwise).
- offsetX: written decimal. Offset distance as percentage of board size to push the image to the right. Default: 0.
- offsetY: written decimal. Offset distance as percentage of board size to push the image to the down. Default: 0.

Wrong, as graphics:

    (board Hidden)

## no HandScale

Gives: graphics. Not in this version: a file that uses it is refused.

Refused, here as in Java.

Form: `(no HandScale [<value>])`

- value: true or false. True if the graphic data has to be hidden. Default: True.

Wrong, as graphics:

    (no HandScale)

## no MaskedColour

Gives: graphics. Not in this version: a file that uses it is refused.

Refused, here as in Java.

Form: `(no MaskedColour [<value>])`

- value: true or false. True if the graphic data has to be hidden. Default: True.

Wrong, as graphics:

    (no MaskedColour)

## show Hints

Gives: graphics. Not in this version: a file that uses it is refused.

Refused, here as in Java. Hints are always shown.

Form: `(show Hints [<value>])`

- value: true or false. Whether the graphic data has to be showed. Default: True.

Wrong, as graphics:

    (show Hints)

## BoardGraphicsType

The parts of a board, for (board Colour ...) and (board StyleThickness ...).
Taken by board StyleThickness, board Colour, show Symbol.

- InnerEdges: Lines between places.
- OuterEdges: The outline.
- Phase0: Cells of the first colour, the dark ones on a chess board. All cells of a board of one colour.
- Phase1: Cells of the second colour, the light ones on a chess board.
- Phase2: Cells of the third colour, on hexagons.
- Phase3: Cells of the fourth colour.
- Phase4: Cells of the fifth colour.
- Phase5: Cells of the sixth colour.
- Symbols: Marks that belong to the style, such as the knot of a Tafl board.
- InnerVertices: Points inside the board.
- OuterVertices: Points on the outline.

## ContainerStyleType

The styles of boards.
Taken by board Style.

- Board: Cells of one colour with lines between them. The usual style for cells.
- Hand: Like Board.
- Deck: Like Board.
- Dice: Like Board.
- Boardless: No lines, only pieces.
- ConnectiveGoal: The sides that belong to a player, by (regions P1 ...), have a border in the colour of the player. For Hex and its kin.
- Mancala: Holes and stores in a wooden body. The usual style for (mancalaBoard ...).
- PenAndPaper: Lines like those of a pen; a line or point that a player takes is drawn in the colour of the player.
- Shibumi: Like Board. Boards of balls on balls get their holes by themselves.
- Spiral: A route that winds to the middle, for (spiral ...).
- Isometric: Like Board.
- Puzzle: Cells for numbers. The usual style for puzzles.
- Backgammon: Two rows of points with a bar in the middle, for the ready-made backgammon boards.
- Chess: Dark and light squares.
- Connect4: A standing rack that pieces fall into, seen from the front.
- Go: Thin lines on wood without points, with the usual dots on a square board.
- Graph: Points with lines between them. The usual style for points and lines.
- HoundsAndJackals: The peg board of Hounds and Jackals.
- Janggi: Lines with the palaces, for (rectangle 10 9) on points.
- Lasca: Round places for columns of pieces.
- Shogi: Thin dark lines on wood, with the four dots.
- SnakesAndLadders: Numbered squares with snakes and ladders.
- Surakarta: Lines with loops at the corners.
- Table: Like Backgammon, with round points.
- Tafl: Cells of one colour, with a knot on the middle.
- Xiangqi: Lines with the river, the palaces and the marks for cannons and soldiers, for (rectangle 10 9) on points.
- UltimateTicTacToe: Like Puzzle, with thick lines around the blocks.
- Futoshiki: Like Puzzle, with the signs between cells.
- Hashi: Circles with numbers, joined by lines.
- Kakuro: Like Puzzle, with sums in the dark cells.
- Sudoku: Like Puzzle, with thick lines around the blocks.

## UserColourType

Colours by name, with their red, green and blue in two digits each. Hidden cannot be seen.
Taken by colour.

BabyBlue #7FBFFF, Black #000000, BlackSabbath #000020, Blue #007FFF, Bronze #CD7F32, Brown #8B4513, Burgundy #3F0000, Cream #FFFFE6, Cyan #00FFFF, Dark #1E1E1E, DarkBlue #00007F, DarkBrown #654321, DarkGreen #007F00, DarkGrey #646464, DarkRed #7F0000, DeepPurple #7F007F, Gold #D4AF37, Green #00C800, Grey #969696, GunMetal #2C3539, HumanDark #6C563C, HumanLight #CCB68C, IceBlue #B7E2E4, KingCrimson #DC143C, LightBlue #7FBFFF, LightGreen #7FFF7F, LightGrey #C8C8C8, LightOrange #FFBF00, LightRed #FF7F7F, LightTan #FAC864, Magenta #FF00FF, Orange #FF7F00, Pink #FF00FF, PinkFloyd #FF4B96, Purple #7F007F, Red #FF0000, Silver #C0C0C0, TangerineDream #F28500, Turquoise #007F7F, VeryDarkBrown #322110, VeryDarkGrey #323232, VeryLightBlue #CDEAED, VeryLightGrey #E6E6E6, White #FFFFFF, Yellow #FFF500, Hidden #000000.

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
