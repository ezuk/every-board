# Ready-made definitions: rules

Rules that Ludii has ready under a name. `("HopCapture")` stands for the text shown below it, with your arguments in the places of #1, #2 and so on. An argument that is left out vanishes, `~` leaves one out in the middle. Copy the text and change it when a game needs something close to it.

## "IsInCheck"

Gives: condition. Games: 118, such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/xiangqi/MiniXiangqi. Part of Checkmate.

Whether an enemy could take a piece now.

- #1: The name of the piece, without the number.
- #2: Whose piece it is.
- #3: Another place for the piece, as at:, or the moves that count as a danger. Optional.

Stands for:

    (is Threatened (id #1 #2) #3)

Examples, as condition:

    ("IsInCheck" "King" Next)
    ("IsInCheck" "King" Mover at:(to))

## "IsEnemyAt"

Gives: condition. Games: 287, such as board/war/leaping/orthogonal/Leap Frog, board/hunt/Three Musketeers, board/war/replacement/eliminate/all/Toono. Part of ChessBishop, ChessKing, ChessQueen, ChessRook, CustodialCapture, EncloseCapture, HittingCapture, HittingStackCapture, HopCapture, HopCaptureDistance, HopCaptureDistanceNotAlreadyHopped, HopDiagonalCapture, HopDiagonalSequenceCapture, HopDiagonalSequenceCaptureAgain, HopInternationalDraughtsStyle, HopOrthogonalCapture, HopOrthogonalSequenceCapture, HopOrthogonalSequenceCaptureAgain, HopRotationalCapture, HopRotationalSequenceCapture, HopRotationalSequenceCaptureAgain, HopSequenceCapture, HopSequenceCaptureAgain, HopStackEnemyCaptureTop, HopStackEnemyCaptureTopDistance, InterveneCapture, LeapCapture, NoEnemyOrOnlyOne, SlideCapture, StepToEnemy, SurroundCapture.

Whether the piece at a place belongs to an enemy. False for an empty place.

- #1: The site.
- #2: The level, as level:. Optional, else the top piece.

Stands for:

    (is Enemy (who at:#1 #2))

Example, as condition:

    ("IsEnemyAt" (to))

## "IsFriendAt"

Gives: condition. Games: 165, such as board/race/reach/Knightthrough, puzzle/planning/Insanity, board/war/replacement/eliminate/all/Toono. Part of ChessKing, CustodialCapture, CustodialCapturePieceType, HopFriendCapture, LeapCapture, ShogiGold, StepToNotFriend, SurroundCapture.

Whether the piece at a place belongs to the player to move or the team. False for an empty place.

- #1: The site.
- #2: The level, as level:. Optional, else the top piece.

Stands for:

    (is Friend (who at:#1 #2))

Example, as condition:

    ("IsFriendAt" (to))

## "AllOwnedPiecesIn"

Gives: condition. Games: 17, such as board/race/escape/Verquere, board/race/fill/Conspirateurs, board/race/reach/Tamman.

Whether all pieces of the player to move are inside some places. Also true without pieces.

- #1: The region.

Stands for:

    (all Sites (sites Occupied by:Mover) if:(is In (site) #1))

Example, as condition:

    ("AllOwnedPiecesIn" (sites Top))

## "DieNotUsed"

Gives: condition. Games: 50, such as board/race/escape/Seys Dos y As, board/race/reach/Chong (Sakhalin), board/race/escape/Laquet.

Whether the die of this turn is still to be used, inside (forEach Die ...).

Stands for:

    (!= (pips) 0)

Example, as condition:

    ("DieNotUsed")

## "HandEmpty"

Gives: condition. Games: 129, such as board/space/line/Tuk Tak, board/war/leaping/orthogonal/Tre Guti, board/space/blocking/Dorvon Cag.

Whether the hand of a player is empty.

- #1: The player, as a word or a number.

Stands for:

    (all Sites (sites Hand #1) if:(= 0 (count Cell at:(site))))

Example, as condition:

    ("HandEmpty" Mover)

## "HandOccupied"

Gives: condition. Games: 29, such as board/space/line/Sujjua, board/war/leaping/orthogonal/Choko, board/hunt/Mysore Tiger Game (Three Tigers).

Whether there is anything in the hand of a player.

- #1: The player, as a word or a number.

Stands for:

    (not (all Sites (sites Hand #1) if:(= 0 (count Cell at:(site)))))

Example, as condition:

    ("HandOccupied" Mover)

## "HasFreedom"

Gives: condition. Games: 10, such as board/space/blocking/NoGo, board/space/line/Pentalath, board/space/connection/Gonnect.

Whether the group of the piece that just moved touches an empty place.

- #1: Which directions connect a group. Optional.

Stands for:

    (> (count Liberties #1) 0)

Example, as condition:

    ("HasFreedom" Orthogonal)

## "IsEmptyAndNotVisited"

Gives: condition. Games: 5, such as board/race/fill/Conspirateurs, board/race/fill/Grasshopper, board/race/fill/Salta.

Whether a place is empty and was not visited in this turn.

- #1: The site.

Stands for:

    (and (is Empty #1) (not (is Visited #1)))

Example, as condition:

    ("IsEmptyAndNotVisited" (to))

## "IsPhaseOne"

Gives: condition. Games: 1, such as board/war/custodial/Bizingo.

Whether a cell has the colour 1, the light one on a chess board.

- #1: The site.

Stands for:

    (= 1 (phase of:#1))

Example, as condition:

    ("IsPhaseOne" (between))

## "IsPhaseZero"

Gives: condition. Games: 2, such as board/war/custodial/Bizingo, board/war/replacement/checkmate/chess/Phase Chess.

Whether a cell has the colour 0, the dark one on a chess board.

- #1: The site.

Stands for:

    (= 0 (phase of:#1))

Example, as condition:

    ("IsPhaseZero" (between))

## "IsPieceAt"

Gives: condition. Games: 94, such as board/war/leaping/diagonal/Doov, experimental/Breakthrough Chess, board/hunt/Uxrijn Ever. Part of CustodialCapturePieceType, HopOnlyCounters.

Whether a piece of a name and an owner stands on a place.

- #1: The name of the piece, without the number.
- #2: Its owner.
- #3: The place.
- #4: The level, as level:. Optional.

Stands for:

    (= (what at:#3 #4) (id #1 #2))

Example, as condition:

    ("IsPieceAt" "Ball" Shared 32)

## "IsSingleGroup"

Gives: condition. Games: 1, such as board/space/group/Make Muster. Part of SingleGroupWin.

Whether all pieces of a player are connected.

- #1: The owner of the pieces in the group.
- #2: The direction used to connect the pieces in the group (by default Adjacent).

Stands for:

    (= 1 (count Groups #2 if:(= (who at:(to)) #1)))

Example, as condition:

    ("IsSingleGroup" Mover)

## "NoPieceOnBoard"

Gives: condition. Games: 36, such as board/sow/two_rows/Ntyenge, board/sow/other/Pic, board/sow/three_rows/Selus (Massawa).

Whether the board is empty.

Stands for:

    (all Sites (sites Board) if:(= 0 (count at:(site))))

Example, as condition:

    ("NoPieceOnBoard")

## "NoSites"

Gives: condition. Games: 22, such as board/space/blocking/Spots, board/space/territory/Ataxx, board/hunt/Go with the Floe.

Whether a set has no places.

- #1: The region.

Stands for:

    (= (count Sites in:#1) 0)

Example, as condition:

    ("NoSites" (sites Empty))

## "IsEmptyOrSingletonStack"

Gives: condition. Games: 3, such as board/race/escape/Quinze Tablas, board/space/line/Callanish, board/race/escape/Schuster.

Whether a place is empty or has a stack of one piece.

- #1: The site.

Stands for:

    (= (topLevel at:#1) 0)

Example, as condition:

    ("IsEmptyOrSingletonStack" (to))

## "IsSingletonStack"

Gives: condition. Games: 18, such as board/race/escape/Emperador, board/space/line/Sam K'i, board/race/reach/Tourne-Case. Part of NoEnemyOrOnlyOne.

Whether a place has a stack of exactly one piece. A pile of equal pieces in a game without stacks counts as one.

- #1: The site.

Stands for:

    (= 1 (size Stack at:#1))

Example, as condition:

    ("IsSingletonStack" (to))

## "IsTopLevel"

Gives: condition. Games: 1, such as board/space/line/Callanish.

Whether (level) is the top of a stack.

- #1: The site.

Stands for:

    (= (topLevel at:#1) (level))

Example, as condition:

    ("IsTopLevel" (to))

## "NoEnemyOrOnlyOne"

Gives: condition. Games: 31, such as board/race/escape/Seys Dos y As, board/race/escape/Baralie, board/race/escape/Provincial.

Whether a place has no enemy on it, or a single one. The usual condition for landing in games like backgammon.

- #1: The site.

Stands for:

    (or (not ("IsEnemyAt" #1)) ("IsSingletonStack" #1))

- It counts the pieces of a stack, so the game needs stacks: stacks.md says how. A pile of equal pieces in a game without stacks counts as one.

Example, as condition:

    ("NoEnemyOrOnlyOne" (to))

## "IsEndTrack"

Gives: condition. Games: 40, such as board/race/escape/Paumecary, board/war/replacement/eliminate/all/Mehen, board/race/reach/Nebakuthana.

Whether a place from (trackSite ...) or "NextSiteOnTrack" is the finish.

- #1: The site.

Stands for:

    (= #1 End)

Example, as condition:

    ("IsEndTrack" ("NextSiteOnTrack" 3))

## "IsNotEndTrack"

Gives: condition. Games: 5, such as board/race/escape/Plakoto, board/war/replacement/eliminate/all/Mehen, board/race/escape/Fevga.

Whether a place from (trackSite ...) or "NextSiteOnTrack" is not the finish.

- #1: The site.

Stands for:

    (!= #1 End)

Example, as condition:

    ("IsNotEndTrack" ("NextSiteOnTrack" 3))

## "IsNotOffBoard"

Gives: condition. Games: 53, such as board/war/replacement/checkmate/chaturanga/Mak Ruk, board/race/escape/Quinze Tablas, board/war/replacement/eliminate/all/Sig (Tozeur).

Whether a place from (trackSite ...) or "NextSiteOnTrack" exists: the throw does not go past the end.

- #1: The site.

Stands for:

    (!= #1 Off)

Example, as condition:

    ("IsNotOffBoard" ("NextSiteOnTrack" 3))

## "IsOffBoard"

Gives: condition. Games: 75, such as board/race/escape/Had, board/space/line/Shiva, board/war/custodial/Breakthru.

Whether a place from (trackSite ...) or "NextSiteOnTrack" does not exist: the throw goes past the end.

- #1: The site.

Stands for:

    (= #1 Off)

Example, as condition:

    ("IsOffBoard" ("NextSiteOnTrack" 3))

## "NewTurn"

Gives: condition. Games: 69, such as board/space/line/Fart (5x5), board/war/custodial/Kharebga (7x7), board/race/fill/Cascades. Part of RollEachNewTurnMove.

Whether this is the first move of a turn.

Stands for:

    (not (is Prev Mover))

Example, as condition:

    ("NewTurn")

## "SameTurn"

Gives: condition. Games: 404, such as board/war/leaping/lines/Meurimueng-rimueng Peuet Ploh, board/hunt/Musinaykahwhanmetowaywin, board/war/leaping/orthogonal/Zuz Mel (5x5).

Whether the player to move has just moved as well: a later move of a turn of several moves.

Stands for:

    (is Prev Mover)

Example, as condition:

    ("SameTurn")

## "LastDirection"

Gives: directions. Games: 9, such as board/war/replacement/eliminate/all/Fission, board/race/fill/Tandems, board/space/blocking/TacTix.

The direction of the last move.

- #1: The kind of place, Cell or Vertex.

Stands for:

    (directions #1 from:(last From) to:(last To))

Example, as directions:

    ("LastDirection" Cell)

## "LastDistance"

Gives: number. Games: 1, such as board/war/direction/push/Shobu.

How many steps the last move was long.

- #1: Which steps count, such as Orthogonal. Optional.

Stands for:

    (count Steps #1 (last From) (last To))

Example, as number:

    ("LastDistance")

## "NextSiteOnTrack"

Gives: number. Games: 235, such as board/race/reach/Gyan Chaupar, board/race/escape/Had, board/sow/other/Cirgol.

The place that is some steps further on a track.

- #1: The number of steps, such as (pips).
- #2: The place to start from, as from:. Optional, else (from).
- #3: The name of the track. Optional, else that of the player to move.

Stands for:

    (trackSite Move #2 #3 steps:#1)

Example, as number:

    ("NextSiteOnTrack" 3)

## "OccupiedNbors"

Gives: number. No game uses it directly.

How many pieces of a player stand next to a place.

- #1: The site to test around.
- #2: The owner of the pieces to count.

Stands for:

    (count Sites in:(intersection (sites Around #1) (sites Occupied by:#2)))

Example, as number:

    ("OccupiedNbors" (to) Mover)

## "LastHoleSowed"

Gives: sites. Games: 66, such as board/sow/two_rows/Chungcajon, board/sow/four_rows/Kisolo (Lali), board/sow/three_rows/Selus (Massawa).

The last place that a seed was sown on, as a set of one place.

Stands for:

    (sites {(last To afterConsequence:True)})

Example, as sites:

    ("LastHoleSowed")

## "OppositeOuterPit"

Gives: number. Games: 52, such as board/sow/four_rows/Sute, board/sow/four_rows/Moruba, board/sow/four_rows/Bao Ki Arabu (Zanzibar 2).

The hole in the outer row that is opposite a hole of the inner row, on a board of four rows.

- #1: The site.

Stands for:

    (if (is Mover P1) (+ #1 (* "Columns" 2)) (- #1 (* "Columns" 2)))

- The file has to say how many holes a row has: (define "Columns" 8).

Example, as number on a mancala board:

    ("OppositeOuterPit" (to))

## "OppositePit"

Gives: number. Games: 86, such as board/sow/two_rows/J'odu, board/sow/four_rows/Hawalis, board/sow/other/Katro.

The hole in the next row, up for P1 and down for P2.

- #1: The site.

Stands for:

    (if (is Mover P1) (+ #1 "Columns") (- #1 "Columns"))

- The file has to say how many holes a row has: (define "Columns" 6).

Example, as number on a mancala board:

    ("OppositePit" (to))

## "OppositePitTwoRows"

Gives: number. Games: 19, such as board/sow/two_rows/French Wari, board/sow/two_rows/Altiev, board/sow/two_rows/Yovodi.

The hole in the other row, on a board of two rows.

- #1: The site.

Stands for:

    (if (is In #1 (sites Bottom)) (+ #1 "Columns") (- #1 "Columns"))

- The file has to say how many holes a row has: (define "Columns" 6).

Example, as number on a mancala board:

    ("OppositePitTwoRows" (to))

## "CaptureAll"

Gives: end rule. Games: 101, such as board/war/leaping/lines/Bara Guti, board/war/custodial/El-Mthaltha, board/war/replacement/eliminate/target/Capture the Queen.

A player without pieces loses.

- #1: The player who loses without pieces, such as Next.

Stands for:

    (if (no Pieces #1) (result #1 Loss))

Example, as end rule:

    ("CaptureAll" Next)

## "CaptureAllTeam"

Gives: end rule. Games: 9, such as board/war/replacement/eliminate/all/Los Palos, board/war/replacement/eliminate/all/Aj T'iwil, board/war/replacement/eliminate/all/Deleb.

A team wins when no enemy has a piece.

Stands for:

    (if (no Pieces Enemy) (result TeamMover Win))

Example, as end rule:

    ("CaptureAllTeam")

## "Checkmate"

Gives: end rule. Games: 76, such as board/war/replacement/checkmate/chaturanga/Shatr ikh Padan, board/war/replacement/checkmate/chess/Half Chess, board/war/replacement/checkmate/xiangqi/MiniXiangqi.

The player who just moved wins when the piece of the next player can be taken and no move saves it.

- #1: The name of the piece to check.

Stands for:

    (if
      (and
        ("IsInCheck" #1 Next)
        (not (can Move (do (forEach Piece Next) ifAfterwards:(not ("IsInCheck" #1 Next))))))
      (result Mover Win))

Example, as end rule:

    ("Checkmate" "King")

## "HavingLessPiecesLoss"

Gives: end rule. Games: 24, such as board/war/leaping/lines/Ethiopian Capture Game, board/space/line/Tauru, board/war/leaping/orthogonal/Caturvimsatikosthakatmiki Krida.

A player with too few pieces loses.

- #1: The player who loses, such as Next.
- #2: With so many pieces or fewer the player loses.

Stands for:

    (if (<= (count Pieces #1) #2) (result #1 Loss))

Example, as end rule:

    ("HavingLessPiecesLoss" Next 2)

## "MancalaByScoreWhen"

Gives: end rule. Games: 79, such as board/sow/two_rows/Ntyenge, board/sow/other/Cirgol, board/sow/four_rows/Hawalis.

Ends the game when something is true. The player who holds more seeds wins.

- #1: The condition.

Stands for:

    (if #1 (byScore {(score P1 ("PiecesOwnedBy" P1)) (score P2 ("PiecesOwnedBy" P2))}))

- The file has to say how many seeds a player has: (define "PiecesOwnedBy" (count at:(mapEntry #1))), where a map leads from the player to the store.

Example, as end rule on a mancala board:

    ("MancalaByScoreWhen" (no Moves Next))

## "NoMovesLossAndLessNumPiecesPlayerLoss"

Gives: all end rules in braces. Games: 9, such as board/hunt/Refskak, board/hunt/La Yagua, board/hunt/Adugo.

The next player loses without a move, and a player with too few pieces loses.

- #1: The owner of the pieces.
- #2: The number of pieces.

Stands for:

    {("NoMoves" Loss) (if (<= (count Pieces #1) #2) (result #1 Loss))}

Example, as end rules in braces:

    ("NoMovesLossAndLessNumPiecesPlayerLoss" P1 3)

## "NoMovesLossAndNoPiecesPlayerLoss"

Gives: all end rules in braces. Games: 5, such as board/hunt/Nuktagaq, board/hunt/Manu, board/hunt/Jeu du Renard et de la Poule.

The next player loses without a move, and a player without pieces WINS, against the name.

- #1: The owner of the pieces.

Stands for:

    {("NoMoves" Loss) (if (no Pieces #1) (result #1 Win))}

Example, as end rules in braces:

    ("NoMovesLossAndNoPiecesPlayerLoss" P1)

## "NoMovesP1NoPiecesP2"

Gives: all end rules in braces. Games: 19, such as board/hunt/Kulaochal, board/hunt/Orissa Tiger Game (One Tiger), board/hunt/El Cazador.

P2 wins when P1 cannot move; P1 wins when P2 has no pieces.

Stands for:

    {(if (no Moves P1) (result P2 Win)) (if (no Pieces P2) (result P1 Win))}

Example, as end rules in braces:

    ("NoMovesP1NoPiecesP2")

## "NoMovesP2NoPiecesP1"

Gives: all end rules in braces. Games: 9, such as board/hunt/Mao Naga Tiger Game, board/hunt/Main Tapak Empat, board/hunt/Sumi Naga Game (Hunt).

P1 wins when P2 cannot move; P2 wins when P1 has no pieces.

Stands for:

    {(if (no Moves P2) (result P1 Win)) (if (no Pieces P1) (result P2 Win))}

Example, as end rules in braces:

    ("NoMovesP2NoPiecesP1")

## "EscapeTeamWin"

Gives: end rule. Games: 9, such as board/race/escape/Sokkattan, board/race/reach/Nebakuthana, board/race/escape/Kawade Kelia.

A team wins when it has no pieces left.

Stands for:

    (if (no Pieces TeamMover) (result TeamMover Win))

Example, as end rule:

    ("EscapeTeamWin")

## "EscapeWin"

Gives: end rule. Games: 54, such as board/race/escape/Dodgem, board/race/reach/Gavalata, board/race/escape/Seys Dos y As.

The player who just moved wins with no pieces left: all have left the board.

Stands for:

    (if (no Pieces Mover) (result Mover Win))

Example, as end rule:

    ("EscapeWin")

## "FillWin"

Gives: end rule. Games: 6, such as board/race/fill/Aralzaa, board/race/fill/O-Pat-Kono, board/race/fill/Bajr.

The player who just moved wins when the pieces stand exactly on some places, no more and no fewer.

- #1: The places.

Stands for:

    (if (= (sites Occupied by:Mover) #1) (result Mover Win))

Example, as end rule:

    ("FillWin" (sites Top))

## "PieceTypeReachWin"

Gives: end rule. Games: 10, such as board/war/custodial/Breakthru, board/war/leaping/orthogonal/Louis XVI, board/war/custodial/ArdRi.

A player wins when a piece stands on one of some places.

- #1: The name of the piece, with the number of its player.
- #2: The places.
- #3: The player who wins.

Stands for:

    (if (is Within (id #1) in:#2) (result #3 Win))

Example, as end rule:

    ("PieceTypeReachWin" "King2" (sites Corners) P2)

## "ReachWin"

Gives: end rule. Games: 8, such as board/race/reach/Knightthrough, board/race/reach/Gyan Chaupar, board/race/reach/Fianco.

A player wins when the last move ended on one of some places.

- #1: The region to reach.
- #2: The player to win.

Stands for:

    (if (is In (last To) #1) (result #2 Win))

Example, as end rule:

    ("ReachWin" (sites Top) P1)

## "BlockWin"

Gives: end rule. Games: 99, such as board/space/blocking/Lewthwaite's Game, board/war/leaping/orthogonal/Leap Frog, board/war/leaping/diagonal/Doov.

The player who just moved wins when the next player cannot move.

Stands for:

    (if (no Moves Next) (result Mover Win))

Example, as end rule:

    ("BlockWin")

## "DrawIfNoMoves"

Gives: end rule. Games: 7, such as board/war/replacement/checkmate/chaturanga/Mak Ruk, board/sow/two_rows/Aw-li On-nam Ot-tjin, board/war/replacement/checkmate/chess/Lombard Chess.

The game is a draw when a player cannot move.

- #1: The Player with no moves.

Stands for:

    (if (no Moves #1) (result Mover Draw))

Example, as end rule:

    ("DrawIfNoMoves" Next)

## "ForEachNonMoverNoMovesLoss"

Gives: end rule. Games: 4, such as board/sow/four_rows/Mwambulula, board/sow/four_rows/Katra, board/sow/four_rows/Katra Boaoaka.

Every player except the one who just moved loses without a move. For more than two players.

Stands for:

    (forEach NonMover if:(no Moves Player) (result Player Loss))

Example, as end rule:

    ("ForEachNonMoverNoMovesLoss")

## "ForEachPlayerNoMovesLoss"

Gives: end rule. Games: 9, such as board/sow/two_rows/Deka, board/war/leaping/diagonal/Damas, board/sow/four_rows/Otep.

Every player without a move loses. For more than two players.

Stands for:

    (forEach Player if:(no Moves Player) (result Player Loss))

Example, as end rule:

    ("ForEachPlayerNoMovesLoss")

## "ForEachPlayerNoPiecesLoss"

Gives: end rule. Games: 2, such as board/war/leaping/lines/Ratti-Chitti-Bakri, board/war/leaping/lines/Meurimueng-rimueng Peuet Ploh.

Every player without pieces loses. For more than two players.

Stands for:

    (forEach Player if:(no Pieces Player) (result Player Loss))

Example, as end rule:

    ("ForEachPlayerNoPiecesLoss")

## "Line3Win"

Gives: end rule. Games: 34, such as board/space/line/Tic-Tac-Toe, board/hunt/Ludus Coriovalli, board/space/line/Tic-Tac-Mo.

The player who just moved wins with a line of three through the place of the move.

- #1: More arguments of (is Line ...), such as Orthogonal or a player. Optional.

Stands for:

    (if (is Line 3 #1) (result Mover Win))

Example, as end rule:

    ("Line3Win")

## "MisereBlockWin"

Gives: end rule. Games: 3, such as board/space/blocking/Dodo, board/war/replacement/checkmate/chaturanga/Chaturanga, board/war/replacement/checkmate/chaturanga/Main Chator (Selangor).

The player who just moved wins without a move of the own.

Stands for:

    (if (no Moves Mover) (result Mover Win))

Example, as end rule:

    ("MisereBlockWin")

## "NoMoves"

Gives: end rule. Games: 50, such as board/space/blocking/Tugul Shodra, puzzle/planning/Jiu Zi Xian Qi, board/war/leaping/lines/Gol Ekuish. Part of NoMovesLossAndLessNumPiecesPlayerLoss, NoMovesLossAndNoPiecesPlayerLoss.

What happens to the next player who cannot move: Loss, Win or Draw.

- #1: Loss, Win or Draw.

Stands for:

    (if (no Moves Next) (result Next #1))

Example, as end rule:

    ("NoMoves" Loss)

## "SingleGroupWin"

Gives: end rule. Games: 3, such as board/space/group/Groups, board/space/group/Feed the Ducks, board/space/group/Gygoreg.

A player whose pieces are all connected wins.

- #1: The owner of the pieces in the group.
- #2: The direction used to connect the pieces in the group (by default Adjacent).

Stands for:

    (if ("IsSingleGroup" #1 #2) (result #1 Win))

Example, as end rule:

    ("SingleGroupWin" Mover)

## "PhaseMovePiece"

Gives: phase. Games: 67, such as board/space/line/Tuk Tak, board/war/leaping/orthogonal/Tre Guti, board/space/blocking/Dorvon Cag.

A phase in which the pieces move by their own rules.

- #1: The name of the phase.
- #2: Optional ending condition applied only in this phase.

Stands for:

    (phase #1 (play (forEach Piece)) #2)

Example, as phase:

    ("PhaseMovePiece" "Movement")

## "CustodialCapture"

Gives: consequence. Games: 14, such as board/war/custodial/El-Mthaltha, board/war/replacement/checkmate/shogi/Hasami Shogi, board/hunt/Shi Liu Kan Tsiang Kun.

Captures enemies between the piece that just moved and another one of the same side.

- #1: Directions of the capture.
- #2: Constraints related to the number of pieces to capture.
- #3: The consequences.

Stands for:

    (custodial
      (from (last To))
      #1
      (between #2 if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:("IsFriendAt" (to)))
      #3)

Example, as consequence:

    ("CustodialCapture")

## "CustodialCapturePieceType"

Gives: consequence. Games: 1, such as board/war/custodial/ArdRi.

Captures a kind of enemy piece between the piece that just moved and another one of the same side.

- #1: The name of the piece type.
- #2: Directions of the capture.
- #3: Constraints related to the number of pieces to capture.
- #4: The consequences.

Stands for:

    (custodial
      (from (last To))
      #2
      (between #3 if:("IsPieceAt" #1 Next (between)) (apply (remove (between))))
      (to if:("IsFriendAt" (to)))
      #4)

Example, as consequence:

    ("CustodialCapturePieceType" "King")

## "EncloseCapture"

Gives: consequence. Games: 4, such as board/space/territory/Weiqi, board/space/blocking/NoGo, board/space/line/Pentalath.

Captures groups of enemies that touch no empty place, as in Go.

- #1: Directions of the capture.
- #2: The consequences.

Stands for:

    (enclose (from (last To)) #1 (between if:("IsEnemyAt" (between)) (apply (remove (between)))) #2)

Example, as consequence:

    ("EncloseCapture")

## "HittingCapture"

Gives: apply. Games: 49, such as board/race/escape/Seys Dos y As, board/race/reach/Gavalata, board/race/escape/Baralie.

Sends an enemy at the end of the move to another place, usually the hand of its owner.

- #1: Where the piece goes that is hit.

Stands for:

    (apply if:("IsEnemyAt" (to)) (fromTo (from (to)) (to #1)))

Example, as apply:

    ("HittingCapture" (handSite (who at:(to))))

## "HittingStackCapture"

Gives: apply. Games: 6, such as board/race/escape/Romavoa, board/race/escape/Pachesi, board/race/escape/Kolica Atarakua.

Sends a whole stack with an enemy on top to another place.

- #1: Where the pieces go that are hit.

Stands for:

    (apply
      (if
        ("IsEnemyAt" (to))
        (forEach Level (to) FromTop (fromTo (from (to) level:(level)) (to #1)))))

Example, as apply:

    ("HittingStackCapture" (handSite (who at:(to) level:(level))))

## "InterveneCapture"

Gives: consequence. Games: 5, such as board/war/custodial/Maak Yek, board/hunt/Shui Yen Ho-Shang, board/race/fill/Agon.

Captures the two enemies between which the piece just moved.

- #1: Directions of the capture.
- #2: The consequences.

Stands for:

    (intervene (from (last To)) #1 (to if:("IsEnemyAt" (to)) (apply (remove (to)))) #2)

Example, as consequence:

    ("InterveneCapture")

## "SurroundCapture"

Gives: consequence. No game uses it directly.

Captures enemies that are surrounded by the pieces of the player who just moved.

- #1: Directions of the capture.
- #2: Constraints related to the number of pieces to capture.
- #3: The consequences.

Stands for:

    (surround
      (from (last To))
      #1
      (between #2 if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:("IsFriendAt" (to)))
      #3)

Example, as consequence:

    ("SurroundCapture")

## "ReplayIfCanMove"

Gives: consequence. Games: 45, such as board/war/leaping/orthogonal/Jumping Beans, experimental/Breakthrough Checkers, board/war/leaping/diagonal/The Babylonian.

Another move if some moves are possible, such as another capture.

- #1: The moves, as an effect without the word move: (hop (from (last To)) ...).
- #2: What happens otherwise. Optional.

Stands for:

    (if (can Move #1) (moveAgain) #2)

Example, as consequence:

    ("ReplayIfCanMove" (forEach Piece))

## "ReplayIfLine3"

Gives: consequence. Games: 34, such as board/space/line/Wari (Alignment), board/space/line/Tauru, board/space/line/Tule Paid.

Another move after a line of three, usually to remove a piece.

- #1: The directions of the line. Optional.
- #2: More arguments of (is Line ...). Optional.

Stands for:

    (if (is Line 3 #1 #2) (moveAgain))

Example, as consequence:

    ("ReplayIfLine3")

## "ReplayInMovingOn"

Gives: consequence. Games: 32, such as board/war/replacement/checkmate/chess/Los Alamos Chess, board/war/replacement/checkmate/chaturanga/Shatranj, board/race/escape/20 Squares.

Another move when the last move ended on one of some places.

- #1: The region.

Stands for:

    (if (is In (last To) #1) (moveAgain))

Example, as consequence:

    ("ReplayInMovingOn" (sites Top))

## "ReplayNotAllDiceUsed"

Gives: consequence. Games: 49, such as board/race/escape/Seys Dos y As, board/war/replacement/eliminate/all/Tablas Astronomias, subgame/race/escape/JulbaharSubgame.

Another move until every die is used.

Stands for:

    (if (not (all DiceUsed)) (moveAgain))

Example, as consequence:

    ("ReplayNotAllDiceUsed")

## "RollEachNewTurnMove"

Gives: moves. Games: 53, such as board/race/escape/Seys Dos y As, board/war/replacement/eliminate/all/Tablas Astronomias, board/race/reach/Chong (Sakhalin).

Rolls the dice at the start of a turn only, then gives the moves. For turns of several moves with one roll.

- #1: The legal moves.
- #2: The consequences.

Stands for:

    (do (if ("NewTurn") (roll)) next:#1 #2)

Example, as moves:

    ("RollEachNewTurnMove" (forEach Piece))

## "RollMove"

Gives: moves. Games: 87, such as board/race/reach/Gyan Chaupar, board/space/line/Tic-Tac-Die, board/race/escape/Had.

Rolls the dice before every move, then gives the moves.

- #1: The legal moves.
- #2: The consequences.

Stands for:

    (do (roll) next:#1 #2)

Example, as moves:

    ("RollMove" (forEach Piece))

## "MoveToEmptyOrOccupiedByLargerPiece"

Gives: moves. Games: 2, such as board/space/line/Gobblet Gobblers, puzzle/planning/Tower of Hanoi.

Moves a piece to an empty place or onto a larger piece, where the pieces are defined from small to large.

- #1: Where the piece comes from.

Stands for:

    (move
      (from #1)
      (to
        (sites Board)
        if:(and
          (!= (from) (to))
          (or
            (is Empty (to))
            (<
              (-
                (what at:(from) level:(topLevel at:(from)))
                (who at:(from) level:(topLevel at:(from))))
              (- (what at:(to) level:(topLevel at:(to))) (who at:(to) level:(topLevel at:(to)))))))))

Example, as moves:

    ("MoveToEmptyOrOccupiedByLargerPiece" (sites Hand Mover))

## "HopAllPiecesToEmpty"

Gives: moves. Games: 3, such as board/space/group/Groups, board/space/line/Dai Hasami Shogi, board/space/group/Abrobad.

A hop over any pieces to an empty place, without capture.

- #1: The from site.
- #2: Directions of the hop.
- #3: The range of the hop.
- #4: The consequences.

Stands for:

    (move Hop #1 #2 (between #3 if:(is Occupied (between))) (to if:(is Empty (to))) #4)

Example, as moves:

    ("HopAllPiecesToEmpty")

## "HopCapture"

Gives: moves. Games: 98, such as board/war/leaping/lines/Bara Guti, board/hunt/Kulaochal, board/war/replacement/eliminate/all/Addi Kul.

A hop over an enemy to the empty place behind it. The enemy is taken.

- #1: The from site.
- #2: Directions of the hop.
- #3: The consequences.

Stands for:

    (move Hop #1 #2
      (between if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:(is Empty (to)))
      #3)

Example, as moves:

    ("HopCapture")

## "HopCaptureDistance"

Gives: moves. Games: 13, such as board/war/leaping/lines/Kharbaga, board/war/leaping/diagonal/Makvoer, board/war/leaping/orthogonal/Dama (Comoros).

A hop over an enemy from any distance to any empty place behind it. The enemy is taken.

- #1: The from site.
- #2: Directions of the hop.
- #3: The range of pieces you can hop (by default 1).
- #4: The consequences.

Stands for:

    (move Hop #1 #2
      (between
        before:(count Rows)
        #3
        after:(count Rows)
        if:("IsEnemyAt" (between))
        (apply (remove (between))))
      (to if:(is Empty (to)))
      #4)

Example, as moves:

    ("HopCaptureDistance" (from (last To)) Diagonal)

## "HopCaptureDistanceNotAlreadyHopped"

Gives: moves. Games: 4, such as board/war/leaping/orthogonal/Dama (Comoros), board/war/leaping/orthogonal/Dama (Kenya), board/war/leaping/orthogonal/Dama.

Like "HopCaptureDistance", but no piece that is taken at the end of the turn can be jumped again.

- #1: The from site.
- #2: Directions of the hop.
- #3: The consequences, as (then ...). Optional.

Stands for:

    (move Hop #1 #2
      (between
        before:(count Rows)
        after:(count Rows)
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between))))
      (to if:(is Empty (to)))
      #3)

Example, as moves:

    ("HopCaptureDistanceNotAlreadyHopped")

## "HopDiagonalCapture"

Gives: moves. Games: 5, such as board/hunt/Jeu de Renard, board/war/leaping/diagonal/Doov, board/war/leaping/diagonal/Makvoer.

A diagonal hop over an enemy to the empty place behind it. The enemy is taken.

Stands for:

    (move Hop Diagonal
      (between if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:(is Empty (to))))

Example, as moves:

    ("HopDiagonalCapture")

## "HopDiagonalSequenceCapture"

Gives: moves. Games: 16, such as board/war/leaping/diagonal/English Draughts, board/war/replacement/eliminate/all/KiKiBunBun, experimental/Wild Draughts.

A diagonal hop with capture, and another move if the same piece can capture again. The first move of the turn.

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopDiagonalSequenceCapture" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop Diagonal
      (between #1 #2 if:("IsEnemyAt" (between)) (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Diagonal
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Examples, as moves:

    ("HopDiagonalSequenceCapture")
    ("HopDiagonalSequenceCapture" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopDiagonalSequenceCaptureAgain"

Gives: moves. Games: 16, such as board/war/leaping/diagonal/English Draughts, board/war/replacement/eliminate/all/KiKiBunBun, experimental/Wild Draughts.

The next hop of the piece that has just captured, for the later moves of the turn after "HopDiagonalSequenceCapture".

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopDiagonalSequenceCaptureAgain" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop
      (from (last To))
      Diagonal
      (between #1 #2
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Diagonal
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Examples, as moves:

    ("HopDiagonalSequenceCaptureAgain")
    ("HopDiagonalSequenceCaptureAgain" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopFriendCapture"

Gives: moves. Games: 5, such as puzzle/planning/Jiu Zi Xian Qi, puzzle/planning/Pentalpha, puzzle/planning/Nao Gutiya Baithaneka.

A hop over a piece of the own side, which is taken, to the empty place behind it.

- #1: The from site.
- #2: Directions of the hop.
- #3: The consequences.

Stands for:

    (move Hop #1 #2
      (between if:("IsFriendAt" (between)) (apply (remove (between))))
      (to if:(is Empty (to)))
      #3)

Example, as moves:

    ("HopFriendCapture")

## "HopInternationalDraughtsStyle"

Gives: moves. Games: 9, such as board/war/leaping/diagonal/American Pool Checkers, board/war/leaping/diagonal/Brazilian Draughts, board/war/leaping/diagonal/Dum Blas.

A diagonal hop with capture where the taken pieces leave the board at the end of the turn and cannot be jumped twice.

- #1: The from site.
- #2: The consequences.

Stands for:

    (move Hop #1 Diagonal
      (between
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between) at:EndOfTurn)))
      (to if:(is Empty (to)))
      #2)

Example, as moves:

    ("HopInternationalDraughtsStyle")

## "HopOnlyCounters"

Gives: moves. Games: 2, such as board/war/leaping/diagonal/Dama (Italy), board/war/leaping/diagonal/Coc-Inbert.

A hop over an enemy "Counter", which is taken, to the empty place behind it. Other pieces cannot be taken.

- #1: The from site.
- #2: The direction of the hop.
- #3: The consequences.

Stands for:

    (move Hop #1 #2
      (between if:("IsPieceAt" "Counter" Next (between)) (apply (remove (between))))
      (to if:(is Empty (to)))
      #3)

Example, as moves:

    ("HopOnlyCounters" (from (last To)) (directions {FR FL}))

## "HopOrthogonalCapture"

Gives: moves. Games: 5, such as board/war/leaping/orthogonal/Natt Klab ash-Shawk, board/hunt/Len Cua Kin Ngoa, board/war/leaping/orthogonal/Xarajlt.

An orthogonal hop over an enemy to the empty place behind it. The enemy is taken.

Stands for:

    (move Hop Orthogonal
      (between if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:(is Empty (to))))

Example, as moves:

    ("HopOrthogonalCapture")

## "HopOrthogonalSequenceCapture"

Gives: moves. Games: 3, such as board/war/leaping/orthogonal/Zuz Mel (5x5), board/war/leaping/orthogonal/Koruboddo, board/war/leaping/orthogonal/Zuz Mel (7x7).

An orthogonal hop with capture, and another move if the same piece can capture again. The first move of the turn.

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopOrthogonalSequenceCapture" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop Orthogonal
      (between #1 #2 if:("IsEnemyAt" (between)) (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Orthogonal
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Examples, as moves:

    ("HopOrthogonalSequenceCapture")
    ("HopOrthogonalSequenceCapture" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopOrthogonalSequenceCaptureAgain"

Gives: moves. Games: 1, such as board/war/leaping/orthogonal/Koruboddo.

The next hop of the piece that has just captured, after "HopOrthogonalSequenceCapture".

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopOrthogonalSequenceCaptureAgain" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop
      (from (last To))
      Orthogonal
      (between #1 #2
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Orthogonal
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Examples, as moves:

    ("HopOrthogonalSequenceCaptureAgain")
    ("HopOrthogonalSequenceCaptureAgain" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopRotationalCapture"

Gives: moves. Games: 2, such as board/war/leaping/lines/Bara Guti (Bihar), board/war/leaping/lines/Gol Ekuish.

A hop on a round board, along a ring or from ring to ring, over an enemy to the empty place behind it. The enemy is taken.

Stands for:

    (move Hop Rotational
      (between if:("IsEnemyAt" (between)) (apply (remove (between))))
      (to if:(is Empty (to))))

Example, as moves:

    ("HopRotationalCapture")

## "HopRotationalSequenceCapture"

Gives: moves. Games: 1, such as board/war/leaping/lines/Pretwa.

A hop with capture on a round board, along a ring or from ring to ring, and another move if the same piece can capture again.

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopRotationalSequenceCapture" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop Rotational
      (between #1 #2 if:("IsEnemyAt" (between)) (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Rotational
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Example, as moves:

    ("HopRotationalSequenceCapture")

## "HopRotationalSequenceCaptureAgain"

Gives: moves. Games: 1, such as board/war/leaping/lines/Pretwa.

The next hop of the piece that has just captured, after "HopRotationalSequenceCapture".

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopRotationalSequenceCaptureAgain" ~ ~ at:EndOfTurn).

Stands for:

    (move Hop
      (from (last To))
      Rotational
      (between #1 #2
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              Rotational
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain))))

Example, as moves:

    ("HopRotationalSequenceCaptureAgain")

## "HopSequenceCapture"

Gives: moves. Games: 33, such as board/war/leaping/lines/Sumi Naga Game (War), board/hunt/Musinaykahwhanmetowaywin, board/war/leaping/orthogonal/Challis Ghutia.

A hop with capture in any direction, and another move if the same piece can capture again. The first move of the turn.

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopSequenceCapture" ~ ~ at:EndOfTurn).
- #4: What happens when the piece cannot capture again, such as another effect. Optional.

Stands for:

    (move Hop
      (between #1 #2 if:("IsEnemyAt" (between)) (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain)
          #4)))

Examples, as moves:

    ("HopSequenceCapture")
    ("HopSequenceCapture" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopSequenceCaptureAgain"

Gives: moves. Games: 28, such as board/war/leaping/lines/Meurimueng-rimueng Peuet Ploh, board/hunt/Musinaykahwhanmetowaywin, board/war/leaping/orthogonal/Zuz Mel (5x5).

The next hop of the piece that has just captured, for the later moves of the turn after "HopSequenceCapture".

- #1: How far the piece can be from the enemy, as before:(count Rows). Optional, else it has to be next to it.
- #2: How far behind the enemy it can land, as after:(count Rows). Optional, else right behind it.
- #3: at:EndOfTurn to take the pieces only when the turn is over. Optional, else at once. ~ leaves an argument out: ("HopSequenceCaptureAgain" ~ ~ at:EndOfTurn).
- #4: What happens when the piece cannot capture again, such as another effect. Optional.

Stands for:

    (move Hop
      (from (last To))
      (between #1 #2
        if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between)))
        (apply (remove (between) #3)))
      (to if:(is Empty (to)))
      (then
        (if
          (can Move
            (hop
              (from (last To))
              (between #1 #2
                if:(and (not (is In (between) (sites ToClear))) ("IsEnemyAt" (between))))
              (to if:(is Empty (to)))))
          (moveAgain)
          #4)))

Examples, as moves:

    ("HopSequenceCaptureAgain")
    ("HopSequenceCaptureAgain" before:(count Rows) after:(count Rows) at:EndOfTurn)

## "HopStackEnemyCaptureTop"

Gives: moves. Games: 2, such as board/war/leaping/diagonal/Lasca, board/war/leaping/diagonal/Bashni.

A hop of a whole stack over an enemy. Only the top piece of the enemy is taken, and it goes under the own stack.

- #1: The from site.
- #2: Directions of the hop.
- #3: The consequences.

Stands for:

    (move Hop #1 #2
      (between if:("IsEnemyAt" (between)) (apply (fromTo (from (between)) (to))))
      (to if:(and (is In (from) (sites Occupied by:Mover)) (is Empty (to))))
      stack:True
      #3)

Example, as moves:

    ("HopStackEnemyCaptureTop")

## "HopStackEnemyCaptureTopDistance"

Gives: moves. Games: 1, such as board/war/leaping/diagonal/Bashni.

Like "HopStackEnemyCaptureTop" from any distance.

- #1: The from site.
- #2: Directions of the hop.
- #3: The consequences.

Stands for:

    (move Hop #1 #2
      (between
        before:(count Rows)
        after:(count Rows)
        if:("IsEnemyAt" (between))
        (apply (fromTo (from (between)) (to))))
      (to if:(and (is In (from) (sites Occupied by:Mover)) (is Empty (to))))
      stack:True
      #3)

Example, as moves:

    ("HopStackEnemyCaptureTopDistance")

## "LeapCapture"

Gives: moves. Games: 23, such as board/war/replacement/eliminate/all/NotChess, board/war/replacement/checkmate/chess/1D Chess, board/war/replacement/checkmate/chaturanga/Shatranj (Iraq). Part of ChessKnight.

A leap to an empty place or onto an enemy, which is taken.

- #1: The walk.
- #2: Consequences of the capture effect.
- #3: The consequences.

Stands for:

    (move Leap #1
      (to if:(not ("IsFriendAt" (to))) (apply (if ("IsEnemyAt" (to)) (remove (to) #2))))
      #3)

Example, as moves:

    ("LeapCapture" "KnightWalk")

## "LeapToEmpty"

Gives: moves. Games: 6, such as board/race/fill/Aralzaa, board/war/replacement/checkmate/chaturanga/Shatranj (Algeria), board/war/replacement/checkmate/chess/Lombard Chess.

A leap to an empty place.

- #1: The walk.
- #2: The consequences.

Stands for:

    (move Leap #1 (to if:(is Empty (to))) #2)

Example, as moves:

    ("LeapToEmpty" "KnightWalk")

## "PromoteIfReach"

Gives: moves. Games: 58, such as board/war/leaping/lines/Kharbaga, board/war/leaping/diagonal/Doov, board/war/replacement/checkmate/chaturanga/Shatranj (Algeria).

Changes the piece that just moved into another when it ends on one of some places. For (then ...).

- #1: The places.
- #2: The name of the new piece, without the number.
- #3: What happens otherwise. Optional.

Stands for:

    (if (is In (last To) #1) (promote (last To) (piece #2) Mover) #3)

Example, as moves:

    ("PromoteIfReach" (sites Next) "DoubleCounter")

## "RemoveAnyEnemyPiece"

Gives: moves. Games: 23, such as board/space/line/Wari (Alignment), board/space/line/Tauru, board/space/line/Tule Paid.

Takes any enemy piece from the board.

- #1: The consequences.

Stands for:

    (move Remove (sites Occupied by:Enemy container:"Board") #1)

Example, as moves:

    ("RemoveAnyEnemyPiece")

## "RemoveAnyEnemyPieceNotInLine3"

Gives: moves. Games: 17, such as board/space/line/Xonin Shatar (Simple), board/space/line/Mylna, board/space/line/Altan Xaraacaj.

Takes any enemy piece that is not part of a line of three.

- #1: The directions of the line (by default adjacent).

Stands for:

    (move Remove
      (forEach (sites Occupied by:Enemy container:"Board") if:(not (is Line 3 #1 through:(site)))))

Example, as moves:

    ("RemoveAnyEnemyPieceNotInLine3")

## "DoubleStepForwardToEmpty"

Gives: moves. Games: 40, such as board/war/replacement/checkmate/chaturanga/Chandaraki, board/race/reach/The Pawn Game, board/war/replacement/checkmate/chess/Acedrex (Alfonso).

A move of two places forward over an empty one, as for the first move of a pawn.

- #1: The consequences of the moves.

Stands for:

    (move Slide Forward (between (exact 2) if:(is Empty (between))) (to if:(is Empty (to))) #1)

Example, as moves:

    ("DoubleStepForwardToEmpty")

## "SlideCapture"

Gives: moves. Games: 23, such as board/war/replacement/eliminate/target/Capture the Queen, board/war/replacement/checkmate/chaturanga/Shatranj (Iraq), board/war/replacement/checkmate/chess/Mini Hexchess.

A slide over empty places, which can also end on the first enemy, which is taken.

- #1: Directions of the slide.
- #2: Between conditions to specify (by default sliding on empty sites).
- #3: Consequences of the capture effect.
- #4: The consequences of the moves.

Stands for:

    (move Slide #1 #2 (to if:("IsEnemyAt" (to)) (apply (remove (to) #3))) #4)

Example, as moves:

    ("SlideCapture" Orthogonal)

## "StepBackwardToEmpty"

Gives: moves. Games: 1, such as experimental/Breakback.

A step straight back to an empty place.

Stands for:

    (move Step Backward (to if:(is Empty (to))))

Example, as moves:

    ("StepBackwardToEmpty")

## "StepDiagonalToEmpty"

Gives: moves. Games: 13, such as board/race/fill/O-Pat-Kono, board/hunt/Wolf and Sheep, board/war/leaping/diagonal/Doov.

A diagonal step to an empty place.

Stands for:

    (move Step Diagonal (to if:(is Empty (to))))

Example, as moves:

    ("StepDiagonalToEmpty")

## "StepForwardToEmpty"

Gives: moves. Games: 43, such as puzzle/planning/Insanity, board/space/blocking/Toads and Frogs, board/race/reach/Bison. Part of ChessPawn.

A step straight ahead to an empty place.

Stands for:

    (move Step Forward (to if:(is Empty (to))))

Example, as moves:

    ("StepForwardToEmpty")

## "StepForwardsToEmpty"

Gives: moves. Games: 5, such as board/war/leaping/lines/Kharbaga, board/hunt/Jeu du Renard et de la Poule, board/race/reach/Bombardment.

A step to an empty place in any direction that goes ahead.

Stands for:

    (move Step Forwards (to if:(is Empty (to))))

Example, as moves:

    ("StepForwardsToEmpty")

## "StepOrthogonalToEmpty"

Gives: moves. Games: 16, such as board/war/leaping/orthogonal/Natt Klab ash-Shawk, board/hunt/Three Musketeers, board/space/blocking/Susan.

An orthogonal step to an empty place.

Stands for:

    (move Step Orthogonal (to if:(is Empty (to))))

Example, as moves:

    ("StepOrthogonalToEmpty")

## "StepRotationalToEmpty"

Gives: moves. Games: 3, such as board/war/leaping/lines/Bara Guti (Bihar), board/war/leaping/lines/Gol Ekuish, board/war/leaping/lines/Pretwa.

A step on a round board, along a ring or from ring to ring, to an empty place.

Stands for:

    (move Step Rotational (to if:(is Empty (to))))

Example, as moves:

    ("StepRotationalToEmpty")

## "StepStackToEmpty"

Gives: moves. Games: 2, such as board/war/leaping/diagonal/Lasca, board/war/leaping/diagonal/Bashni.

A step of a whole stack to an empty place.

- #1: The direction(s) to step.
- #2: The consequences.

Stands for:

    (move Step #1
      (to if:(and (is In (from) (sites Occupied by:Mover)) (is Empty (to))))
      stack:True
      #2)

Example, as moves:

    ("StepStackToEmpty")

## "StepToEmpty"

Gives: moves. Games: 274, such as board/space/blocking/Tugul Shodra, board/war/leaping/lines/Bara Guti, board/war/custodial/El-Mthaltha.

A step to an empty place.

- #1: The direction(s) to step.
- #2: The consequences.

Stands for:

    (move Step #1 (to if:(is Empty (to))) #2)

Example, as moves:

    ("StepToEmpty")

## "StepToEnemy"

Gives: moves. Games: 26, such as board/war/replacement/eliminate/all/Crusade, board/war/custodial/Breakthru, board/war/replacement/checkmate/chaturanga/Cittabhramanrpasya Khelanam. Part of ChessPawn.

A step onto an enemy, which is taken.

- #1: The direction(s) to step.
- #2: The consequences.

Stands for:

    (move Step #1 (to if:("IsEnemyAt" (to)) (apply (remove (to)))) #2)

Example, as moves:

    ("StepToEnemy")

## "StepToNotFriend"

Gives: moves. Games: 49, such as board/war/replacement/eliminate/all/NotChess, board/war/replacement/checkmate/chaturanga/Tsatsarandi, board/race/reach/Zonesh.

A step to an empty place or onto an enemy, which is taken.

- #1: The direction(s) to step.
- #2: The consequences.

Stands for:

    (move Step #1 (to if:(not ("IsFriendAt" (to))) (apply (remove (to)))) #2)

Example, as moves:

    ("StepToNotFriend")

## "BeforeAfterCentreSetup"

Gives: start. Games: 7, such as board/war/leaping/lines/Bara Guti, board/war/leaping/orthogonal/Jumping Beans, board/war/leaping/lines/Bis Gutiya.

Fills the board except the middle: P1 on the places before it, P2 on those after it.

- #1: The name of the piece of P1.
- #2: The name of the piece of P2.

Stands for:

    (start
      {
        (place #1 (forEach (sites Board) if:(< (site) (centrePoint))))
        (place #2 (forEach (sites Board) if:(> (site) (centrePoint))))})

Example, as start:

    ("BeforeAfterCentreSetup" "Marker1" "Marker2")

## "BlackCellsSetup"

Gives: start. Games: 19, such as board/war/leaping/diagonal/Doov, board/war/replacement/eliminate/all/KiKiBunBun, board/war/leaping/diagonal/Makvoer.

Counters on the dark cells of the first rows of each player, as in draughts.

- #1: The number of rows to place pieces for each player.

Stands for:

    (start
      {
        (place "Counter1" (difference (expand (sites Bottom) steps:(- #1 1)) (sites Phase 1)))
        (place "Counter2" (difference (expand (sites Top) steps:(- #1 1)) (sites Phase 1)))})

- The pieces are "Counter1" and "Counter2".

Example, as start:

    ("BlackCellsSetup" 3)

## "BottomTopSetup"

Gives: start. Games: 1, such as board/war/leaping/diagonal/Dama (Philippines).

Pieces on all cells of the first rows of each player.

- #1: How many rows.
- #2: The piece of P1, with the number.
- #3: The piece of P2, with the number.

Stands for:

    (start
      {
        (place #2 (expand (sites Bottom) steps:(- #1 1)))
        (place #3 (expand (sites Top) steps:(- #1 1)))})

Example, as start:

    ("BottomTopSetup" 3 "Counter1" "Counter2")

## "WhiteCellsSetup"

Gives: start. Games: 4, such as board/war/leaping/diagonal/The Babylonian, board/war/leaping/diagonal/Damenspiel, board/war/leaping/diagonal/Dam.

Counters on the light cells of the first rows of each player.

- #1: The number of rows to place pieces for each player.

Stands for:

    (start
      {
        (place "Counter1" (difference (expand (sites Bottom) steps:(- #1 1)) (sites Phase 0)))
        (place "Counter2" (difference (expand (sites Top) steps:(- #1 1)) (sites Phase 0)))})

- The pieces are "Counter1" and "Counter2".

Example, as start:

    ("WhiteCellsSetup" 3)

## "DominoWalk"

Gives: walk. No game uses it directly.

The shape of a domino of 2 x 4 places.

Stands for:

    {{F R F R F L F L F R F R F}}

Example, as walk:

    ("DominoWalk")

## "GiraffeWalk"

Gives: walk. Games: 1, such as board/war/replacement/checkmate/chess/Grande Acedrex.

The leap of a giraffe: four ahead and one to the side.

Stands for:

    {{F F F R F F} {F F F L F F}}

Example, as walk:

    ("GiraffeWalk")

## "KnightWalk"

Gives: walk. Games: 55, such as board/race/fill/Aralzaa, board/race/reach/Knightthrough, board/space/blocking/Shut Off His Lights. Part of ChessKnight.

The leap of a knight: two ahead and one to the side.

Stands for:

    {{F F R F} {F F L F}}

Example, as walk:

    ("KnightWalk")

## "LWalk"

Gives: walk. Games: 1, such as board/space/blocking/L Game.

The shape of a large L.

Stands for:

    {{L F R F F} {R F L F F}}

Example, as walk:

    ("LWalk")

## "TWalk"

Gives: walk. No game uses it directly.

The shape of a large T.

Stands for:

    {{F F F L F R R F F}}

Example, as walk:

    ("TWalk")

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
