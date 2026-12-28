# Words of rulebooks

From what a rulebook says to what the language calls it. Look the names up with `node find.mjs "move Hop"`, or in the file behind each.

## The board

- points, intersections, crossings: SiteType (words.md). (board ... use:Vertex) plays on the points and use:Edge on the lines.
- hexagon board, hex board: hex (board-shapes.md)
- triangle board: tri (board-shapes.md)
- round board, circles, rings: concentric (board-shapes.md)
- Morris board, mill board: "NineMensMorrisBoard" (definitions-boards.md), "ThreeMensMorrisBoard" (definitions-boards.md)
- Alquerque board, tiger and goats board, lines with diagonals, triangles, sheds or horns at the sides: "AlquerqueBoard" (definitions-boards.md), "AlquerqueBoardWithBottomAndTopTriangles" (definitions-boards.md), "AlquerqueBoardWithFourTriangles" (definitions-boards.md), wedge (board-shapes.md)
- cross board, Pachisi, Ludo: "PachisiBoard" (definitions-boards.md), "CrossBoard" (definitions-boards.md)
- backgammon board, tables: "BackgammonBoard" (definitions-boards.md), "BackgammonTracks" (definitions-boards.md)
- Mancala board, pits, holes, stores: mancalaBoard (board.md)
- irregular board, any other board: graph (board-shapes.md). List the points and the lines.
- missing squares, holes in the board, blocked corners: remove (board shape) (board-changes.md). hole does it with an outline.
- special squares, throne, castle, palace, river, home, goal: regions (board.md)
- route, path, lap, circuit: track (track) (board.md)
- reserve, stock, off the board, in hand, supply: hand (pieces.md)
- bar, where pieces that were hit wait: hand (pieces.md), "HittingCapture" (definitions-rules.md), "BackgammonTracksWithBar" (definitions-boards.md)
- chequered board, dark squares, light squares: sites Phase (sites.md), "IsPhaseOne" (definitions-rules.md), board Checkered (looks.md)

## Setting up

- starting position, setup: place (start.md), start (start.md)
- random setup: place Random (start.md)
- players place their pieces first: phase (phase) (turns.md), nextPhase (turns.md). One phase for placing, one for moving.
- unequal sides, hunters and prey, fox and geese: piece (equipment) (pieces.md), place (start.md). Give each player pieces of its own: (piece "Fox" P1 ...).
- teams, partners: set Team (start rule) (start.md), is Friend (conditions-is.md)
- handicap, variants, other board sizes: Options and Rulesets in ../GRAMMAR.md

## Moving

- place, put down, drop, lay: move Add (moves.md). From a hand: move, with (from (handSite Mover)).
- step, one space, adjacent, king's move: move Step (moves.md), "StepToEmpty" (definitions-rules.md)
- slide, any distance, in a straight line, rook, bishop, queen: move Slide (moves.md), "ChessRook" (definitions-boards.md), "ChessBishop" (definitions-boards.md), "ChessQueen" (definitions-boards.md)
- jump, hop, leap over: move Hop (moves.md), "HopAllPiecesToEmpty" (definitions-rules.md)
- knight's move, camel, giraffe: move Leap (moves.md), "KnightWalk" (definitions-rules.md), "GiraffeWalk" (definitions-rules.md)
- fly, move to any empty place, relocate: move (moves.md)
- only forwards, no moving back: RelativeDirection (directions.md), player (player) (game.md). The player or the piece needs a direction.
- double step of a pawn: "DoubleStepForwardToEmpty" (definitions-rules.md)
- pawn, en passant, capture in passing: "ChessPawn" (definitions-boards.md)
- castling: set State (effects-state.md), fromTo (effects-moving.md). No ready-made rule: remember that a piece has moved, and move the rook in (then ...).
- flying king, long jump: "HopCaptureDistance" (definitions-rules.md)
- shoot, arrow, block a place: move Shoot (moves.md), shoot (effects-moving.md)
- swap two pieces, exchange places, change places: move Swap (moves.md), swap Pieces (effects-state.md)
- draw a line, claim an edge, fence, wall: move Claim (moves.md)
- rotate a piece, turn a piece, face another way: move Set (moves.md), rotations (stacks.md), set Rotation (stacks.md)
- walk round a corner, bent move: StepType (words.md)
- pass, skip a turn: move Pass (moves.md), all Passed (conditions.md), passEnd (turns.md). A player without a move passes without being told.

## Capturing

- capture by replacement, take by moving onto: "StepToEnemy" (definitions-rules.md), "StepToNotFriend" (definitions-rules.md), "SlideCapture" (definitions-rules.md), remove (effect) (captures.md)
- capture by jumping, jump over an enemy: "HopCapture" (definitions-rules.md)
- multiple jumps, chain capture, continue jumping: "HopSequenceCapture" (definitions-rules.md), "HopSequenceCaptureAgain" (definitions-rules.md)
- forced capture, must capture, compulsory, mandatory, obligatory: priority (moves-choice.md)
- largest capture, capture the most, majority rule: max Moves (moves-choice.md), max Captures (moves-choice.md)
- taken off at the end of the turn, removed later: WhenType (words.md), sites ToClear (sites.md)
- custodian capture, sandwich, flank, surround on two sides: custodial (captures.md), "CustodialCapture" (definitions-rules.md)
- capture on both sides, intervention, enter between two enemies: intervene (captures.md), "InterveneCapture" (definitions-rules.md)
- surrounded group, no liberties, Go capture: enclose (captures.md), "EncloseCapture" (definitions-rules.md)
- surrounded piece, capture on four sides: surround (captures.md), "SurroundCapture" (definitions-rules.md)
- approach, withdrawal: directional (captures.md)
- capture by a mill, capture after a line: "ReplayIfLine3" (definitions-rules.md), "RemoveAnyEnemyPieceNotInLine3" (definitions-rules.md)
- hit, send back to the start, blot: "HittingCapture" (definitions-rules.md)
- push, shove: push (captures.md)
- pull, magnet: attract (captures.md)
- flip, reverse, turn over, outflank: flip (captures.md), flips (moves-parts.md)
- convert, change the owner, defect: take Control (captures.md)
- captured pieces come back, drop prisoners, keep prisoners: fromTo (effects-moving.md), handSite (values.md). Move the piece to a hand instead of removing it.
- promote, crown, king, upgrade: promote (captures.md), "PromoteIfReach" (definitions-rules.md), move Promote (moves.md)

## Turns

- another turn, extra move, play again, bonus move: moveAgain (effects-state.md), "ReplayIfCanMove" (definitions-rules.md)
- two moves in a turn, move twice, several moves in one turn: moveAgain (effects-state.md), count MovesThisTurn (counting.md), "NewTurn" (definitions-rules.md), "SameTurn" (definitions-rules.md)
- first move, opening rule, first turn: count Moves (counting.md), count Turns (counting.md)
- pie rule, swap sides, swap rule: swap (turns.md)
- stage, part of the game, placement phase, movement phase: phase (phase) (turns.md), nextPhase (turns.md)
- no repetition, ko, superko: no Repeat (turns.md)
- suicide is forbidden, self-capture: do (moves-choice.md), "HasFreedom" (definitions-rules.md). Leave out moves with ifAfterwards:.
- same time, simultaneous: mode (game.md)
- who starts, change the order of play: set NextPlayer (effects-state.md)
- remember, once per game, has not moved yet: set State (effects-state.md), set Var (effects-state.md), remember Value (effects-state.md)
- vote, agree, offer: move Propose (moves.md), move Vote (moves.md), is Decided (conditions-is.md)

## Dice and chance

- dice, die, throw, roll: dice (pieces.md), roll (pieces.md), forEach Die (pieces.md), pips (pieces.md)
- sticks, cowries, shells, binary lots: "StickDice" (definitions-boards.md), dice (pieces.md)
- double, doublet, same number on both dice: all DiceEqual (pieces.md)
- either die or both, use of each die: forEach Die (pieces.md), "DieNotUsed" (definitions-rules.md), "ReplayNotAllDiceUsed" (definitions-rules.md)
- exact throw, bear off, leave the board: "IsEndTrack" (definitions-rules.md), "IsNotOffBoard" (definitions-rules.md), "EscapeWin" (definitions-rules.md)
- enter with a six, enter the board: is AnyDie (pieces.md), handSite (values.md)
- bet, stake, money, pot: move Bet (moves.md), amount (values.md), pot (values.md), set Amount (start.md)

## Sowing

- sow, seeds, relay sowing: sow (sowing.md). Relay sowing and captures are arguments of it.
- opposite hole: "OppositePit" (definitions-rules.md), "OppositePitTwoRows" (definitions-rules.md), "OppositeOuterPit" (definitions-rules.md)
- most seeds win, remaining seeds: "MancalaByScoreWhen" (definitions-rules.md), mapEntry (values.md)

## Winning and losing

- three in a row, line, five in a row: is Line (conditions-is.md), "Line3Win" (definitions-rules.md)
- connect two sides, chain across the board: is Connected (conditions-is.md), is Blocked (conditions-is.md)
- ring, loop: is Loop (conditions-is.md)
- pattern, shape, square of pieces: is Pattern (conditions-is.md)
- largest group, biggest group: sizes Group (counting.md), count SizeBiggestGroup (counting.md)
- one group, unite, all connected: "SingleGroupWin" (definitions-rules.md), "IsSingleGroup" (definitions-rules.md)
- territory, area, empty places enclosed: size Territory (counting.md)
- reach the other side, reach the goal, breakthrough: "ReachWin" (definitions-rules.md), "PieceTypeReachWin" (definitions-rules.md)
- fill the goal, all pieces home: "FillWin" (definitions-rules.md), "AllOwnedPiecesIn" (definitions-rules.md)
- capture all, eliminate, wipe out: "CaptureAll" (definitions-rules.md), no Pieces (conditions.md)
- capture the king, lose the leader: no Pieces (conditions.md). (no Pieces Next "King") asks whether it is gone.
- check, attacked, may not move into check: is Threatened (conditions-is.md), "IsInCheck" (definitions-rules.md), do (moves-choice.md)
- checkmate: "Checkmate" (definitions-rules.md)
- stalemate: "DrawIfNoMoves" (definitions-rules.md), no Moves (conditions.md)
- cannot move, blocked, stuck, immobilised, last player able to move: "BlockWin" (definitions-rules.md), "NoMoves" (definitions-rules.md), no Moves (conditions.md)
- misere, last player to move loses: "MisereBlockWin" (definitions-rules.md)
- points, score, most points: addScore (effects-state.md), score (number) (values.md), byScore (end.md)
- several winners, ranking, second place: result (end.md), forEach (end rule) (end.md)
- draw, tie: result (end.md). (result Each Draw)
- limit of turns, too long: count Turns (counting.md), value TurnLimit (values.md)

## Kinds of games

- secret, face down, hidden information, fog of war: set Hidden (effect) (hidden.md), set Hidden (start rule) (hidden.md)
- stacks, towers, piling up: size Stack (stacks.md), topLevel (stacks.md), move (moves.md)
- dominoes: dominoes (stacks.md), sites LineOfPlay (sites.md)
- tiles with lines: tile (stacks.md), path (stacks.md), boardless (board.md)
- playing cards: deck (pieces.md). Games with playing cards cannot be played in this version.
- puzzle, one player, Sudoku: satisfy (puzzles.md)
- several rounds, match: match (matches.md)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
