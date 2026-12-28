# Recipes

Small complete games, each for one pattern of rulebooks. The head of a file lists its rules by number and what to take care of. The file `.scenario` beside it proves each rule by its number, and shows how such proofs are written. Read a recipe before you write its pattern.

## Moving and capturing

- `step-capture.lud`: Step forward, capture by moving onto, reach the far row. In rulebooks: moves one space, straight or diagonally ahead, captures by replacement, reaches the far row.
- `slide-checkmate.lud`: Sliding pieces, a king in check, checkmate and stalemate. In rulebooks: moves any distance, may not jump, captures by moving onto, check, checkmate, stalemate.
- `hop-forced-capture.lud`: Draughts: forced capture, several jumps in a turn, promotion. In rulebooks: jumps over, must capture, compulsory, continue jumping, multiple jump, crowned, promoted.
- `capture-the-most.lud`: The largest capture is forced, captured men stay until the end of the turn. In rulebooks: must take the most, majority rule, flying king, long jump, removed after the turn, jumped twice.
- `hop-without-capture.lud`: Jumps over any piece without capture, as many as the player likes. In rulebooks: hops over own or enemy pieces, no capture, chain of jumps, may stop, fill the opposite corner.
- `custodial-escape.lud`: Capture between two pieces, a king that escapes to the edge, unequal sides. In rulebooks: custodian capture, sandwiched, flanked on two opposite sides, king escapes, attackers and defenders.
- `push.lud`: Pushing a row of pieces, over the edge as well. In rulebooks: push, shove, sumo, off the board, more than the opponent has in line.
- `remember-moves.lud`: Moves that depend on the past: the first step of a pawn, passing by, castling. In rulebooks: on its first move, double step, en passant, castling, has not moved yet, once per game.
- `captured-pieces-return.lud`: Captured pieces change sides, wait in the hand and are dropped; promotion by choice. In rulebooks: prisoners, captured pieces join your side, drop, parachute, reserve, may promote, turns back when captured.
- `stacks.lud`: Stacks that move as far as they are high, controlled by the piece on top. In rulebooks: stack, tower, pile, moves as many spaces as its height, controlled by the top piece, captures by covering.
- `hunt.lud`: Unequal sides: one hunter that captures, many hunted that block. In rulebooks: fox and geese, tiger and goats, unequal, one player has one piece, trapped, cannot move, lines with diagonals.
- `points-and-lines.lud`: A board drawn as points and lines, with a route across it. In rulebooks: irregular board, points joined by lines, map, network, connected spaces, diagram.
- `gates.lud`: Pieces on points and pieces in fields: stones that bar the way of a runner. In rulebooks: posts and fields, corners and spaces, barrier between two posts, border, fence of pieces, dock, home outside the board, gate.

## Placing

- `line.lud`: Four in a row wins, three in a row loses. In rulebooks: in a row, in line, exactly, more than five does not count, loses by making three.
- `connect.lud`: Connect two sides, with the swap rule. In rulebooks: connects the two sides of their colour, chain, pie rule, may take over the first stone.
- `surround-territory.lud`: Surrounded groups are taken, no suicide, no repetition, passing, territory. In rulebooks: liberties, surrounded, suicide, ko, repeat a position, pass, territory, handicap for the second player.
- `flip.lud`: Turn over what stands between, a move that captures nothing is not allowed, most pieces win. In rulebooks: outflank, turn over, flip, changes to your colour, must turn over at least one, most pieces wins.
- `place-then-move.lud`: Pieces come from the hand first and move later, a row of three takes an enemy. In rulebooks: place in turn, stage one and two, mill, remove an enemy piece, not from a mill, may fly with three.
- `edges-and-boxes.lud`: Lines between points are claimed, closing a box scores and gives another turn. In rulebooks: draw a line, connect two dots, close a box, fence, score a point, another turn, most boxes.
- `large-tiles.lud`: Pieces that cover several squares, turned as the player likes. In rulebooks: domino, tile covering two squares, polyomino, rotate the tile, may not overlap, last to place wins.
- `shoot-and-block.lud`: Move, then block a square for ever; whoever cannot move loses. In rulebooks: shoot an arrow, burn a square, block, removes a square, last player to move wins, trapped.
- `walls.lud`: Step or place a wall, walls between squares, no player may be shut in. In rulebooks: fence, wall, barrier between two squares, may not cross, must leave a path, limited supply.

## Sowing

- `sow-and-capture.lud`: Sowing around two rows, captures of two and three, feeding the other side. In rulebooks: sow counter-clockwise, seeds, pits, leaves out the starting hole, captures two or three, must feed, granary.
- `sow-with-stores.lud`: Sowing into the own store, another turn, taking the opposite hole. In rulebooks: kalah, store, sow into your own store, last seed in the store gives another turn, opposite pit.
- `sow-relay.lud`: Relay sowing: go on with the seeds of the last hole. In rulebooks: relay sowing, several laps, pick up the contents and continue, ends in an empty hole.

## Dice, hands and secrets

- `race-hit-and-safe.lud`: A race along a track with one die: entering, hitting, safe places, exact throw home. In rulebooks: roll a die, enter with a six, race around the board, sent back to the start, safe square, exact number, bear off, throw again.
- `race-two-dice.lud`: Two dice, one move for each, doubles, a bar, blocked places, bearing off. In rulebooks: backgammon, two dice, one checker or two, doubles are played twice, blot, bar, point is blocked, bear off when all are home.
- `draft-and-score.lud`: Taking pieces of different worth from a common supply, points. In rulebooks: draft, choose from the middle, common pool, worth points, victory points, most points win.
- `bidding.lud`: Name a stake, the higher stake wins the prize and is paid. In rulebooks: bid, bet, stake, coins, auction, pay, go broke.
- `hidden-pieces.lud`: Pieces whose rank only their owner sees, a fight shows them, the flag must be taken. In rulebooks: hidden identity, secret, facing away from the opponent, reveal, higher rank wins, flag, bluff.
- `hide-and-guess.lud`: One player hides something in a hand, another one guesses where. In rulebooks: hides a stick in a fist, guess which hand, bluff, the holder, takes over, three or more players.
- `choose-together.lud`: Both players choose at the same time, then the choices are compared. In rulebooks: simultaneously, secretly choose, reveal at the same time, both players play a card, trick.
- `piles.lud`: Take any number from a pile, whoever takes the last one wins. In rulebooks: heap, pile, take one or more, as many as you like, last to take wins, nim.

## Turns, players and variants

- `two-moves-a-turn.lud`: Several moves in a turn, one in the first. In rulebooks: two moves per turn, places two stones, except the first turn, may stop after one.
- `last-one-standing.lud`: Three players, who drop out one by one. In rulebooks: three or more players, eliminated, drops out, last player left wins, play goes on without.
- `teams.lud`: Four players in two teams that sit opposite each other. In rulebooks: partners, partnership, teams, allies, sit opposite, two against two, win together.
- `options.lud`: One file with several board sizes, variants and named rulesets. In rulebooks: variant, on a larger board, optional rule, tournament rules, beginners play with.

## Puzzles

- `puzzle-moves.lud`: A puzzle for one player with moves: jump pegs away until one is left. In rulebooks: solitaire, puzzle for one, jump over a peg and remove it, leave one peg, cannot be solved any more.
- `puzzle-numbers.lud`: Fill in numbers so that every row, column and block has each of them once. In rulebooks: puzzle, sudoku, fill in the numbers, each number once, given numbers, add up to, one solution.
