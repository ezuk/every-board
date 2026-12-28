# Ready-made definitions: boards and pieces

Boards, tracks and pieces that Ludii has ready under a name. They stand for the text shown below them, with your arguments in the places of #1, #2 and so on. An argument that is left out vanishes, `~` leaves one out in the middle.

## "DraughtsEquipment"

Gives: all equipment. Games: 28, such as board/war/leaping/diagonal/Doov, board/war/leaping/orthogonal/Dama (Comoros), board/war/replacement/eliminate/all/KiKiBunBun.

The equipment of a draughts game: a board, "Counter" for both players facing each other, "DoubleCounter" for the promoted ones, and as a region of each player the row where that player starts.

- #1: The shape of the board.
- #2: Which places are played on, as use:. Optional.
- #3: One more part of the equipment. Optional.

Stands for:

    (equipment
      {
        (board #1 #2)
        (piece "Counter" P1 N)
        (piece "Counter" P2 S)
        (piece "DoubleCounter" Each)
        (regions P1 (sites Bottom))
        (regions P2 (sites Top))
        #3})

Example, as all equipment:

    ("DraughtsEquipment" (square 8))

## "CrossBoard"

Gives: board. Games: 11, such as board/hunt/Refskak, board/war/leaping/orthogonal/Laram Wali, board/hunt/Gasetavl (Gedved).

A board in the shape of a cross, made of squares.

- #1: The width of an arm.
- #2: The width of the board.
- #3: Which places are played on, as use:. Optional.
- #4: The diagonals, as diagonals:. Optional.

Stands for:

    (board ("CrossGraph" #1 #2 #4) #3)

Example, as board:

    ("CrossBoard" 3 7 use:Vertex diagonals:Alternating)

## "LascaBoard"

Gives: board. Games: 1, such as board/war/leaping/diagonal/Lasca.

The board of Lasca: the 25 dark squares of a board of 7 x 7, as points.

Stands for:

    (board ("LascaGraph") use:Vertex)

Example, as board:

    ("LascaBoard")

## "StarBoard"

Gives: board. Games: 5, such as puzzle/planning/Jiu Zi Xian Qi, board/hunt/Kaooa, puzzle/planning/Pentalpha.

A star with a point at every crossing of its lines.

- #1: The number of tips.

Stands for:

    (board (splitCrossings (regular Star #1)) use:Vertex)

Example, as board:

    ("StarBoard" 5)

## "AlquerqueBoard"

Gives: board. Games: 45, such as board/space/line/Selbia, board/war/leaping/lines/Bara Guti, board/war/custodial/El-Mthaltha.

Rows and columns of points with a diagonal in every cell, so that lines meet in every second point.

- #1: Points in a column.
- #2: Points in a row.

Stands for:

    (board ("AlquerqueGraph" #1 #2) use:Vertex)

Example, as board:

    ("AlquerqueBoard" 5 5)

## "AlquerqueBoardWithBottomAndTopTriangles"

Gives: board. Games: 13, such as board/hunt/Mao Naga Tiger Game, board/war/leaping/lines/Dam (Singapore), board/war/leaping/lines/Dam Hariman.

The Alquerque board of 5 x 5 points with a triangle above and one below.

Stands for:

    (board ("AlquerqueGraphWithBottomAndTopTriangles") use:Vertex)

Example, as board:

    ("AlquerqueBoardWithBottomAndTopTriangles")

## "AlquerqueBoardWithBottomTriangle"

Gives: board. Games: 1, such as board/hunt/Adugo.

The Alquerque board of 5 x 5 points with a triangle below.

Stands for:

    (board ("AlquerqueGraphWithBottomTriangle") use:Vertex)

Example, as board:

    ("AlquerqueBoardWithBottomTriangle")

## "AlquerqueBoardWithEightTriangles"

Gives: board. Games: 1, such as board/war/leaping/lines/Terhuchu.

The Alquerque board of 5 x 5 points with a triangle at each side and a small one at each corner.

Stands for:

    (board
      (merge
        {
          (shift 2 2 (square 5 diagonals:Alternating))
          (shift 2 0 (wedge 3))
          (shift 5 3 (rotate 90 (wedge 3)))
          (shift 2 6 (rotate 180 (wedge 3)))
          (shift -1 3 (rotate 270 (wedge 3)))
          (shift 0.65 1.15 (scale 0.5 (rotate -45 (wedge 3))))
          (shift 5.35 1.15 (scale 0.5 (rotate 45 (wedge 3))))
          (shift 5.35 5.85 (scale 0.5 (rotate 135 (wedge 3))))
          (shift 0.65 5.85 (scale 0.5 (rotate -135 (wedge 3))))})
      use:Vertex)

Example, as board:

    ("AlquerqueBoardWithEightTriangles")

## "AlquerqueBoardWithFourTriangles"

Gives: board. Games: 4, such as board/war/leaping/lines/Kotu Ellima, board/hunt/Mysore Tiger Game (Two Tigers), board/war/leaping/lines/Peralikatuma.

The Alquerque board of 5 x 5 points with a triangle at each side.

Stands for:

    (board ("AlquerqueGraphWithFourTriangles") use:Vertex)

Example, as board:

    ("AlquerqueBoardWithFourTriangles")

## "NineMensMorrisBoard"

Gives: board. Games: 9, such as board/space/line/Sujjua, board/space/line/Nao Guti, board/space/line/Triodi.

The board of Nine Men's Morris: three squares, one inside the other, with 24 points.

Stands for:

    (board (concentric Square rings:3) use:Vertex)

Example, as board:

    ("NineMensMorrisBoard")

## "ThreeMensMorrisBoard"

Gives: board. Games: 2, such as board/space/line/Wure Dune, board/space/line/Three Men's Morris.

The board of Three Men's Morris: 3 x 3 points with the diagonals.

Stands for:

    (board ("AlquerqueGraph" 3 3) use:Vertex)

Example, as board:

    ("ThreeMensMorrisBoard")

## "ThreeMensMorrisBoardWithLeftAndRightTriangles"

Gives: board. Games: 1, such as board/hunt/Haretavl.

The board of Three Men's Morris with a triangle at the left and at the right.

Stands for:

    (board ("ThreeMensMorrisGraphWithLeftAndRightTriangles") use:Vertex)

Example, as board:

    ("ThreeMensMorrisBoardWithLeftAndRightTriangles")

## "BackgammonBoard"

Gives: board. Games: 32, such as board/race/escape/Baralie, board/race/reach/Tourne-Case, board/race/escape/Provincial.

A backgammon board of 2 x 13 points. Places 6 and 19 are the bar, 0 to 12 the lower row, 13 to 25 the upper one.

- #1: The tracks of the players.

Stands for:

    (board (rectangle 2 13) #1 use:Vertex)

Example, as board:

    ("BackgammonBoard")

## "FortyStonesWithFourGapsBoard"

Gives: board. Games: 7, such as board/race/reach/Setichch, board/race/reach/Tasholiwe, board/race/reach/Tsaydithl.

A ring of 40 stones with four gaps, played on the lines.

- #1: The tracks of the board, as one (track ...) or a list of them in braces. Optional.

Stands for:

    (board
      (add (remove (concentric {44}) vertices:{43 21 0 22}) edges:{{20 18} {0 1} {19 21} {38 39}})
      #1
      use:Edge)

Example, as board:

    ("FortyStonesWithFourGapsBoard")

## "KintsBoard"

Gives: board. Games: 3, such as board/race/escape/Kints, board/race/escape/Romavoa, board/race/escape/Ghingskoot.

A square of 40 lines with curved corners, for the North American races with sticks as dice, played on the points.

- #1: The tracks of the players.

Stands for:

    (board
      (add
        (merge
          {
            (shift -1.25 -0.34 (rotate 30 (rectangle 6 1)))
            (rectangle 1 5)
            (rectangle 5 1)
            (shift 0 6 (rectangle 5 1))
            (shift 0 10 (rectangle 1 5))
            (shift 7 0 (rectangle 1 5))
            (shift 7 10 (rectangle 1 5))
            (shift 11 0 (rectangle 5 1))
            (shift 11 6 (rectangle 5 1))
            (shift 12.25 5.33 (rotate 30 (rectangle 6 1)))})
        edges:{{13 14} {22 28} {37 36} {9 23}})
      #1
      use:Vertex)

Example, as board:

    ("KintsBoard")

## "PachisiBoard"

Gives: board. Games: 11, such as board/race/escape/Barjis, board/race/reach/Pasit, board/race/escape/Pachesi.

The cross of Pachisi with cells: arms of 3 x 8 and a middle.

- #1: The tracks of the board, as one (track ...) or a list of them in braces. Optional.

Stands for:

    (board
      (add
        (hole ("CrossGraph" 3 19) (poly {{8 8} {8 11} {11 11} {11 8}}))
        cells:{{8 28 48 68 69 70 71 51 31 11 10 9}})
      #1)

Example, as board:

    ("PachisiBoard")

## "TableBoard"

Gives: board. Games: 12, such as board/race/escape/Seys Dos y As, board/race/escape/Laquet, board/race/escape/Medio Emperador.

A board like that of backgammon without a bar: 24 points, 0 to 11 in the lower row and 12 to 23 in the upper one.

- #1: The tracks of the players.

Stands for:

    (board
      (merge
        {
          (rectangle 1 6)
          (shift 7 0 (rectangle 1 6))
          (shift 0 6 (rectangle 1 6))
          (shift 7 6 (rectangle 1 6))})
      #1
      use:Vertex)

Example, as board:

    ("TableBoard")

## "BackgammonTracks"

Gives: tracks. Games: 1, such as board/race/escape/Plakoto.

The two routes of backgammon, for "BackgammonBoard": the players run against each other.

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {12..7 5..0 13..18 20..25 #1} P1 directed:True)
      (track "Track2" {25..20 18..13 0..5 7..12 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracks")

## "BackgammonTracksSameDirectionOppositeCorners"

Gives: tracks. Games: 1, such as board/race/escape/Fevga.

Both players run the same way round, from opposite corners, for "BackgammonBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {0..5 7..12 25..20 18..13 #1} P1 directed:True)
      (track "Track2" {25..20 18..13 0..5 7..12 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksSameDirectionOppositeCorners")

## "BackgammonTracksSameDirectionOppositeCornersWithBars"

Gives: tracks. Games: 2, such as board/race/escape/Jacquet, board/race/escape/Jacquet de Versailles.

Both players run the same way round from opposite corners and begin on the bar, 6 and 19, for "BackgammonBoard".

Stands for:

    {
      (track "Track1" {6 13..18 20..25 12..7 5..0} P1 directed:True)
      (track "Track2" {19 12..7 5..0 13..18 20..25} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksSameDirectionOppositeCornersWithBars")

## "BackgammonTracksSameDirectionOppositeCornersWithBars2"

Gives: tracks. Games: 3, such as board/race/escape/Verquere, board/race/escape/Tawula, board/race/escape/Svensk Bradspel.

Like "BackgammonTracksSameDirectionOppositeCornersWithBars", the other way round and with an end.

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {6 25..20 18..13 0..5 7..12 #1} P1 directed:True)
      (track "Track2" {19 0..5 7..12 25..20 18..13 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksSameDirectionOppositeCornersWithBars2")

## "BackgammonTracksSameDirectionWithBar"

Gives: tracks. Games: 2, such as board/race/escape/Baralie, board/race/escape/Myles.

Both players run the same way from the same corner and begin on the bar, for "BackgammonBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {6 0..5 7..12 25..20 18..13 #1} P1 directed:True)
      (track "Track2" {19 0..5 7..12 25..20 18..13 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksSameDirectionWithBar")

## "BackgammonTracksSameDirectionWithHands"

Gives: tracks. Games: 1, such as board/race/escape/Lange Puff.

Both players run the same way from the same corner and begin in their hands, 26 and 27, for "BackgammonBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {26 25..20 18..13 0..5 7..12 #1} P1 directed:True)
      (track "Track2" {27 25..20 18..13 0..5 7..12 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksSameDirectionWithHands")

## "BackgammonTracksWithBar"

Gives: tracks. Games: 8, such as board/race/escape/Provincial, board/race/escape/Imperial, board/race/escape/Nard.

The routes of backgammon with the bar as the start of each, for "BackgammonBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {6 12..7 5..0 13..18 20..25 #1} P1 directed:True)
      (track "Track2" {19 25..20 18..13 0..5 7..12 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksWithBar")

## "BackgammonTracksWithHands"

Gives: tracks. Games: 1, such as board/race/escape/Contrare Puff.

The routes of backgammon with the hands, 26 and 27, as the start, for "BackgammonBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {26 12..7 5..0 13..18 20..25 #1} P1 directed:True)
      (track "Track2" {27 25..20 18..13 0..5 7..12 #1} P2 directed:True)}

Example, as tracks:

    ("BackgammonTracksWithHands")

## "TableTracksOpposite"

Gives: tracks. Games: 3, such as board/race/escape/Doblet, board/race/escape/Buffa de Baldrac, board/race/escape/Fallas.

The players run against each other, P1 from 0 and P2 from 12, for "TableBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {0..11 23..12 #1} P1 directed:True)
      (track "Track2" {12..23 11..0 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksOpposite")

## "TableTracksOpposite2"

Gives: tracks. Games: 1, such as board/race/escape/Todas Tablas.

The players run against each other, P1 from 11 and P2 from 23, for "TableBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {11..0 12..23 #1} P1 directed:True)
      (track "Track2" {23..12 0..11 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksOpposite2")

## "TableTracksOppositeWithHands"

Gives: tracks. Games: 4, such as board/race/escape/Medio Emperador, board/race/escape/Emperador, board/race/escape/Quinze Tablas.

Like "TableTracksOpposite" with the hands, 24 and 25, as the start.

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {24 0..11 23..12 #1} P1 directed:True)
      (track "Track2" {25 12..23 11..0 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksOppositeWithHands")

## "TableTracksOppositeWithHands2"

Gives: tracks. No game uses it directly.

Like "TableTracksOpposite2" with the hands, 24 and 25, as the start.

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {24 11..0 12..23 #1} P1 directed:True)
      (track "Track2" {25 23..12 0..11 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksOppositeWithHands2")

## "TableTracksSameDirectionOppositeCorners"

Gives: tracks. No game uses it directly.

Both players run the same way round, P1 from 11 and P2 from 12, for "TableBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {11..0 12..23 #1} P1 directed:True)
      (track "Track2" {12..23 11..0 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksSameDirectionOppositeCorners")

## "TableTracksSameDirectionWithHands"

Gives: tracks. Games: 2, such as board/race/escape/Pareia de Entrada, board/race/escape/Cab e Quinal.

Both players run the same way from the same corner and begin in their hands, 24 and 25, for "TableBoard".

- #1: An optional End site.

Stands for:

    {
      (track "Track1" {24 0..5 6..11 23..18 17..12 #1} P1 directed:True)
      (track "Track2" {25 0..5 6..11 23..18 17..12 #1} P2 directed:True)}

Example, as tracks:

    ("TableTracksSameDirectionWithHands")

## "StickDice"

Gives: equipment. Games: 70, such as board/war/replacement/eliminate/all/Issiren, board/race/escape/Barjis, board/race/reach/Setichch.

Sticks that fall on one of two sides, worth 0 or 1.

- #1: How many sticks.

Stands for:

    (dice d:2 from:0 num:#1)

Example, as equipment:

    ("StickDice" 4)

## "CrossGraph"

Gives: board shape. Games: 1, such as board/hunt/Nuktagaq. Part of CrossBoard, PachisiBoard.

The shape of "CrossBoard".

- #1: The width of an arm.
- #2: The width of the board.
- #3: The diagonals, as diagonals:. Optional.

Stands for:

    (merge
      (shift 0 (/ (- #2 #1) 2) (rectangle #1 #2 #3))
      (shift (/ (- #2 #1) 2) 0 (rectangle #2 #1 #3)))

Example, as board shape:

    ("CrossGraph" 3 7 diagonals:Alternating)

## "LascaGraph"

Gives: board shape. No game uses it directly. Part of LascaBoard.

The shape of "LascaBoard".

Stands for:

    (graph
      vertices:{
        {0 0}
        {2 0}
        {4 0}
        {6 0}
        {1 1}
        {3 1}
        {5 1}
        {0 2}
        {2 2}
        {4 2}
        {6 2}
        {1 3}
        {3 3}
        {5 3}
        {0 4}
        {2 4}
        {4 4}
        {6 4}
        {1 5}
        {3 5}
        {5 5}
        {0 6}
        {2 6}
        {4 6}
        {6 6}}
      edges:{
        {0 4}
        {1 4}
        {1 5}
        {2 5}
        {2 6}
        {3 6}
        {4 7}
        {4 8}
        {5 8}
        {5 9}
        {6 9}
        {6 10}
        {7 11}
        {8 11}
        {8 12}
        {9 12}
        {9 13}
        {10 13}
        {11 14}
        {11 15}
        {12 15}
        {12 16}
        {13 16}
        {13 17}
        {14 18}
        {15 18}
        {15 19}
        {16 19}
        {16 20}
        {17 20}
        {18 21}
        {18 22}
        {19 22}
        {19 23}
        {20 23}
        {20 24}})

Example, as board shape:

    ("LascaGraph")

## "AlquerqueGraph"

Gives: board shape. Games: 3, such as board/space/blocking/Madelinette, board/space/blocking/Do Guti, board/space/blocking/Pong Hau K'i. Part of AlquerqueBoard, ThreeMensMorrisBoard.

The shape of "AlquerqueBoard".

- #1: Points in a column.
- #2: Points in a row.

Stands for:

    (rectangle #1 #2 diagonals:Alternating)

Example, as board shape:

    ("AlquerqueGraph" 5 5)

## "AlquerqueGraphWithBottomAndTopTriangles"

Gives: board shape. Games: 2, such as board/war/leaping/lines/Pam Pait, board/race/fill/Shanzak Kammar. Part of AlquerqueBoardWithBottomAndTopTriangles.

The shape of "AlquerqueBoardWithBottomAndTopTriangles".

Stands for:

    (merge
      {(square 5 diagonals:Alternating) (shift 0 4 (rotate 180 (wedge 3))) (shift 0 -2 (wedge 3))})

Example, as board shape:

    ("AlquerqueGraphWithBottomAndTopTriangles")

## "AlquerqueGraphWithBottomTriangle"

Gives: board shape. Games: 4, such as board/hunt/Orissa Tiger Game (One Tiger), board/hunt/La Yagua, board/hunt/Yaguarete Kora. Part of AlquerqueBoardWithBottomTriangle.

The shape of "AlquerqueBoardWithBottomTriangle".

Stands for:

    (merge (shift 0 2 (square 5 diagonals:Alternating)) (wedge 3))

Example, as board shape:

    ("AlquerqueGraphWithBottomTriangle")

## "AlquerqueGraphWithFourTriangles"

Gives: board shape. Games: 1, such as board/war/leaping/lines/Padaivettu. Part of AlquerqueBoardWithFourTriangles.

The shape of "AlquerqueBoardWithFourTriangles".

Stands for:

    (merge
      {
        (shift 2 2 (square 5 diagonals:Alternating))
        (shift 2 0 (wedge 3))
        (shift 5 3 (rotate 90 (wedge 3)))
        (shift 2 6 (rotate 180 (wedge 3)))
        (shift -1 3 (rotate 270 (wedge 3)))})

Example, as board shape:

    ("AlquerqueGraphWithFourTriangles")

## "ThreeMensMorrisGraphWithLeftAndRightTriangles"

Gives: board shape. Games: 4, such as board/space/blocking/Janes Soppi (Symmetrical), board/hunt/La Liebre Perseguida, board/space/blocking/Game of Dwarfs. Part of ThreeMensMorrisBoardWithLeftAndRightTriangles.

The shape of "ThreeMensMorrisBoardWithLeftAndRightTriangles".

Stands for:

    (merge
      {
        (rectangle 3 3 diagonals:Alternating)
        (shift 1.5 0.5 (rotate -90 (wedge 2)))
        (shift -1.5 0.5 (rotate 90 (wedge 2)))})

Example, as board shape:

    ("ThreeMensMorrisGraphWithLeftAndRightTriangles")

## "ChessBishop"

Gives: equipment. Games: 47, such as board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/chaturanga/Saxun, experimental/Breakthrough Chess.

A piece that moves like the bishop of chess.

- #1: The name of the piece.
- #2: Consequences of the capture effect.
- #3: The consequences of the moves.

Stands for:

    (piece #1 Each (move Slide Diagonal (to if:("IsEnemyAt" (to)) (apply (remove (to) #2))) #3))

Example, as equipment:

    ("ChessBishop" "Bishop")

## "ChessKing"

Gives: equipment. Games: 56, such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/replacement/checkmate/chess/Half Chess, experimental/Breakthrough Chess.

A piece that moves like the king of chess, without castling. It may move into check: the rule against that belongs in the play.

- #1: The name of the piece.
- #2: Consequences of the capture effect.
- #3: The consequences of the moves.

Stands for:

    (piece #1 Each
      (move Step
        (to if:(not ("IsFriendAt" (to))) (apply (if ("IsEnemyAt" (to)) (remove (to) #2))))
        #3))

Example, as equipment:

    ("ChessKing" "King")

## "ChessKnight"

Gives: equipment. Games: 76, such as board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/chaturanga/Saxun, experimental/Breakthrough Chess.

A piece that moves like the knight of chess.

- #1: The name of the piece.
- #2: Consequences of the capture effect.
- #3: The consequences.

Stands for:

    (piece #1 Each ("LeapCapture" "KnightWalk" #2 #3))

Example, as equipment:

    ("ChessKnight" "Knight")

## "ChessPawn"

Gives: equipment. Games: 58, such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, experimental/Breakthrough Chess, board/war/replacement/checkmate/chess/Los Alamos Chess.

A piece that moves one step forward and captures slantwise forward, without the double step, capturing in passing and promotion.

- #1: The name of the piece.
- #2: Other moves which can be added to the pawn pieces.
- #3: The consequences.

Stands for:

    (piece #1 Each (or {"StepForwardToEmpty" ("StepToEnemy" (directions {FR FL})) #2} #3))

Example, as equipment:

    ("ChessPawn" "Pawn")

## "ChessQueen"

Gives: equipment. Games: 45, such as board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/chaturanga/Saxun, experimental/Breakthrough Chess.

A piece that moves like the queen of chess.

- #1: The name of the piece.
- #2: Consequences of the capture effect.
- #3: The consequences of the moves.

Stands for:

    (piece #1 Each (move Slide (to if:("IsEnemyAt" (to)) (apply (remove (to) #2))) #3))

Example, as equipment:

    ("ChessQueen" "Queen")

## "ChessRook"

Gives: equipment. Games: 72, such as board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/chaturanga/Saxun, experimental/Breakthrough Chess.

A piece that moves like the rook of chess, without castling.

- #1: The name of the piece.
- #2: Consequences of the capture effect.
- #3: The consequences of the moves.

Stands for:

    (piece #1 Each (move Slide Orthogonal (to if:("IsEnemyAt" (to)) (apply (remove (to) #2))) #3))

Example, as equipment:

    ("ChessRook" "Rook")

## "ShogiGold"

Gives: equipment. Games: 5, such as board/war/replacement/checkmate/shogi/Kyoto Shogi, puzzle/planning/Shogi Puzzle, board/war/replacement/checkmate/shogi/Minishogi.

A piece that steps like the gold general of shogi.

- #1: The name of the piece.
- #2: The capture effect.
- #3: The consequences of the moves.

Stands for:

    (piece #1 Each
      (move Step
        (directions {Forward Backward Rightward Leftward FL FR})
        (to if:(not ("IsFriendAt" (to))) #2)
        #3))

Example, as equipment:

    ("ShogiGold" "Tokin")

## "TwoPlayersNorthSouth"

Gives: players. Games: 151, such as board/space/blocking/Dodo, board/space/line/Roll-Ing to Four, board/war/replacement/eliminate/all/Addi Kul.

Two players: the pieces of P1 face north, those of P2 south.

Stands for:

    (players {(player N) (player S)})

Example, as players:

    ("TwoPlayersNorthSouth")

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
