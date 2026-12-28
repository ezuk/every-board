# The Ludii language: what exists and where

This is the reference of the language in which games are written for Every Board. It has every rule that this version knows, by topic. Everything was tried with the engine, which plays the 1,296 finished games of Ludii 1.3.14 as Ludii does.

Read this file and `../GRAMMAR.md` once. Then load a topic file, or look up single names with `node find.mjs "is Line" sow` in the folder above. `node find.mjs --about "pie rule"` finds entries by the words of a rulebook, and `node find.mjs option` prints a part of the grammar.

## What to load for which question

- What is a word of the rulebook called here: terms.md, or `node find.mjs --about "forced capture"`
- How is a file written, what does this message mean, how do definitions, options and rulesets work: `../GRAMMAR.md`
- The frame of a game, players, order of the parts: game.md
- The board: board.md for cells, points, tracks, regions and Mancala boards; board-shapes.md for the shape; board-changes.md to join shapes, cut holes or add lines. Ready boards for Morris, Alquerque, backgammon and Pachisi: definitions-boards.md
- Pieces, hands, dice: pieces.md. Whether a name has a drawing: pictures.md
- What stands where at the start: start.md
- How a piece moves: moves.md, moves-parts.md, directions.md. Ready moves such as "HopCapture" or "StepToEmpty": definitions-rules.md
- Choosing, forcing and limiting moves, dice in moves, check: moves-choice.md
- What a move does besides moving: captures.md, effects-state.md, effects-moving.md
- Sowing: sowing.md, and "OppositePit" and others in definitions-rules.md
- A question with yes or no: conditions-is.md, conditions.md
- Which places: sites.md. How many: counting.md. Which place, player, piece or remembered number: values.md. Calculating and lists: numbers.md
- Phases, turns of several moves, repetition, passing: turns.md
- Winning, losing, drawing, scores: end.md
- Stacks, dominoes, tiles, large pieces, balls on balls: stacks.md
- Secrets: hidden.md. Puzzles with numbers: puzzles.md. Several games in one: matches.md
- How it looks: looks.md for the board, looks-pieces.md for pieces. What the file says about the game: about.md
- The values of a word like `TilingType`: words.md

## How to read an entry

- The heading is the name with its first word: `is Line` is written `(is Line ...)`. A name in quotes is a ready-made definition: `("HopCapture" ...)`. Something in round brackets behind a name tells it from others of the same name: `if (number)` is the `if` that gives a number.
- "Gives" says what a rule is, and so where it can stand: wherever a form asks for the same.
- "Games" is how many of the 1,296 finished games use it, with some short ones to look at.
- In a form, `<x>` is an argument, `[ ]` may be left out, `|` means one or the other, `{<x> ..}` is a list in braces, `x:` is a label that has to be written. The order is fixed. Below stand the arguments with the kind that each one takes and what is meant if it is left out.
- "Not in this version" marks what Ludii has and this engine turns down. No finished game uses it.

## Kinds

- moves: what a player can choose from. Stands in `(play ...)`, in a piece, and in rules about lists of moves.
- effect: something that happens. Stands in `(then ...)` and `(apply ...)`. Several need `(and {...})`. A rule for effects can also stand where moves are wanted; it is then a move that the player can choose. A rule that begins with `move`, and `(random ...)`, cannot stand in `(then ...)`.
- condition: true or false. `True` and `False` can stand there too.
- number: also stands for places, players and kinds of pieces. A player word such as `Mover` or `P1` can only stand where a form asks for a RoleType word. Where it asks for a number, write `(mover)`, `(next)`, `(player)` or `(id P1)`.
- sites: a set of places. A single place is `(sites {4})`, unless the form takes a number as well.
- list of numbers, range, directions: what they say.
- start rule, end rule, phase, board, board shape, equipment, graphics, information: parts of the file, each in its place.

## Mistakes that open but play wrongly

- Directions left out mean all neighbours, with the diagonals on a square board of cells: `(is Line 3)`, `(move Step ...)`, `(sites Around ...)`. On points, `(board (square 9) use:Vertex)`, they mean the lines of the board: the four straight ones, and slanting ones only where they are drawn, as with `diagonals:Alternating` or in a triangle. To count diagonal rows on the bare points it takes `(is Line 5 All)`.
- A direction that the board does not have gives nothing, without a message. The neighbours on `(hex 5)` are `E`, `W`, `NNE`, `NNW`, `SSE` and `SSW`, not `NE`, and `Forward` finds nothing there for a piece that faces `N`: directions.md.
- In end rules and in `(then ...)`, `Mover` has just moved. The player who is stuck is `Next`.
- `(from)` and `(to)` belong to the move that is being worked out. Afterwards it is `(last From)` and `(last To)`.
- A player without a move passes by force, and a game in which all pass is a draw. If being stuck loses, an end rule has to say so.
- Effects in `(and {...})` do not see each other. Use `(seq {...})` if one depends on another.
- The first list in `(priority {...})` that has a move hides the others, and the first end rule that gives a player a result counts.
- `(mancalaBoard 2 6)` has stores, and place 0 is one of them. With `store:None` the holes begin at 0.
- On a board that is played on points or lines, and on every mancala board, `(count at:(handSite P1))` is 0. It is `(count Cell at:(handSite P1))`.
- `(count Pieces ...)` counts the pieces in hands as well.
- `(move Add (piece "Disc") ...)` finds no piece and gives no move. It is `(piece "Disc1")` or `(piece (id "Disc" Mover))`. In a game with dice, `(move Add (to ...))` without a piece puts a die on the board.
- A piece that lands on another replaces it, whoever owns it. Every `(to ...)` of a step or hop needs its `if:`. A slide does not: `(move Slide (to if:(is Empty (to))))` stops at the first empty place. Without a `(to ...)` it goes over all empty places, and `(to if:(is Enemy (who at:(to))) (apply (remove (to))))` adds the capture. In a game with stacks it lies on top instead, and in a game with a hand equal pieces become a pile: stacks.md says when.
- `(remove ...)` takes the whole of a pile, also with `count:1`.
- `(place "Disc1" "Hand1")` puts the wrong piece if dice or another piece come first in the equipment. Without the numbers, `(place "Disc" "Hand" count:3)`, every player gets the own piece.
- `(apply ...)` happens before the piece arrives, `(then ...)` after it. A mark on the piece that moves belongs into `(then ...)`.
- `(no Moves Next)` is the only question about being stuck that is worked out anew. `(no Moves Mover)` ends a game a turn late or never.
- `(count Steps (step ...) ...)` is `Infinity` if there is no way.

`../pitfalls/INDEX.md` has these and more as small games with the wrong and the right text. `../GUIDE.md` leads from a rulebook to a file.

## terms.md: Words of rulebooks (1400 words)

- what a player says, and which entry it leads to

## matches.md: Matches of several games (500 words)

- count Trials: finished games of the match
- games: the games of a match
- match: several games with one score
- matchScore: points in the match
- subgame: one game of a match

## game.md: The parts of a game (1100 words)

- equipment: board, pieces, dice, hands, regions
- game: the whole game
- metadata: what the file tells about the game and its looks
- mode: turns, simultaneous moves or a simulation
- play: what the player to move can do
- player (player): one player with a direction
- players (players): how many players, and their directions
- rules (rules): setup, play and end

## puzzles.md: Puzzles (1400 words)

- all Different (rule of a puzzle): no value twice in a region
- forAll: a rule for every place or every hint
- hint (hint): one hint
- hint (number): the number of the current hint
- hints: the printed numbers of a puzzle
- is Count: how many places have a value
- is Solved: whether the puzzle is solved
- is Sum: the values add up to a number
- is Unique: no two rows or columns are the same
- satisfy: the play of a puzzle
- set (start rule of a puzzle): the values that are given
- Not in this version: sites Hint.

## hidden.md: Hidden information (900 words)

- is Hidden: whether a player cannot see something
- set Hidden (effect): hides or shows during the game
- set Hidden (start rule): hides from the start
- sites Hidden: the hidden places

## stacks.md: Stacks and large pieces (3100 words)

- count SitesPlatformBelow: carrying balls of a player
- count Stack: pieces in stacks that pass a condition
- dominoes: a set of dominoes
- forEach Level (effect): for each level of a stack
- forEach Level (sites): levels of a stack that pass a condition
- is Flat: whether a ball would lie on something
- is Path: a path or loop on tiles
- is PipsMatch: dominoes fit at the ends
- is PyramidCorners: four pieces on the corners of a square
- is SidesMatch: the lines of tiles go on
- last LevelTo: the level where the last move ended
- level: the current level
- noStackOn: forbids balls on pieces of a player
- path: one line on a tile
- pathExtent: length of the longest line on tiles
- place Stack: a stack at the start
- rotation: turns a piece may take
- rotations: turns that lead to directions
- set Rotation: turns a piece
- sites LargePiece: places a large piece covers
- sites Support: balls that carry another
- size Stack: height of a stack
- take Domino: draws a domino
- tile: a piece over several places, or with lines
- topLevel: level of the top piece
- where Level: the level of a piece on a place
- Not in this version: domino, last LevelFrom, size LargePiece.

## board-shapes.md: Shapes of boards (2400 words)

- brick: bricks of two squares
- celtic: squares with curved lines around
- concentric: rings around a middle
- graph: any board by points and lines
- hex: hexagons
- poly: an outline, as a list of points
- quadhex: the hexagon board of chess for three
- rectangle: squares in rows, with two sizes
- regular: a polygon or star
- repeat: repeats a shape in rows and columns
- spiral: a winding route
- square: squares in rows
- tiling: tiles of more than one shape
- tri: triangles
- wedge: a triangle for Alquerque boards

## board-changes.md: Changing and joining boards (2400 words)

- add (board shape): adds points, lines and cells
- clip: takes away the points inside an outline
- complete: joins every point to every other
- dual: a point for each cell
- hole: takes away cells inside an outline
- intersect: what all shapes share
- keep: keeps the points inside an outline
- makeFaces: works out the cells again
- merge: joins shapes
- remove (board shape): takes away points, lines, cells
- renumber: numbers the places in order
- rotate: turns a shape
- scale: stretches a shape
- shift: moves a shape
- skew: slants a shape
- splitCrossings: puts a point wherever two lines cross
- subdivide: cuts cells into triangles
- trim: takes away loose ends
- union (board shape): separate shapes side by side
- Not in this version: layers, recoordinate.

## board.md: Boards, tracks, regions and maps (2400 words)

- * (size): product
- + (size): sum
- - (size): the first number less the second
- / (size): division
- ^ (size): power
- board: the board
- boardless: no board
- mancalaBoard: rows of holes with stores
- map: a table from numbers to numbers
- min (size): the smaller of two numbers
- pair: one entry of a (map ...)
- regions: names or owners for places
- surakartaBoard: a board with loops
- track (track): the route of a race game
- values: puzzles
- Not in this version: abs (size), max (size).

## pieces.md: Pieces, hands, dice and cards (2400 words)

- all DiceEqual: all dice show the same
- all DiceUsed: every die has been used
- card (card): what a card of a deck is worth
- count Pips: the sum of the dice
- deal (start rule): deals dominoes to the players
- deck: a deck of cards
- dice: a set of dice
- face: the number that a die shows
- forEach Die: the moves for each die
- hand: places beside the board
- is AnyDie: a die shows a number
- no DicePips: dice with numbers
- piece (equipment): a kind of piece, with its moves
- pips: the current die, or what the dice show
- roll: rolls all dice of the game
- Not in this version: card (equipment), card Rank, card Suit, card TrumpRank, card TrumpSuit, card TrumpValue, deal (effect), die, move PlayCard, playCard, set TrumpSuit.

## start.md: Setting up (2000 words)

- count (piece to place): a piece with a number, for (place Random ...)
- forEach (start rule): a start rule for a list of players
- forEach Player (start rule): a start rule for each player
- forEach Site (start rule): a start rule for each place
- forEach Team (start rule): a start rule for each team
- forEach Value (start rule): a start rule for each number
- place: puts pieces on places
- place Random: puts pieces on random places
- set (start rule): the first piece of a player on places
- set Amount: money to bet with
- set Cost: the cost of places
- set Count (start rule): seeds in holes
- set Phase: another colour for a cell
- set RememberValue: numbers to remember
- set Score (start rule): a score at the start
- set Team (start rule): makes a team
- start: says how the game is set up
- Not in this version: split Deck.

## directions.md: Directions (1600 words)

- difference (directions): some directions without others
- directions: directions by name
- directions Random: directions drawn at random from others
- if (directions): some directions or others
- union (directions): two sets of directions together
- AbsoluteDirection: directions on the board, such as Orthogonal
- CompassDirection: n, E, S, W and those between
- RelativeDirection: directions as a piece sees them

## moves.md: What a player does: (move ...) (3800 words)

- move: from any place to any place
- move Add: a new piece on the board
- move Bet: name a number
- move Claim: take a place without a piece, such as an edge
- move Hop: jump over pieces
- move Leap: a knight's kind of move
- move Pass: lets the player do nothing
- move Promote: choose another kind of piece
- move Propose: make a proposal
- move Remove: take a piece off
- move Select: choose places
- move Set: choose who is next, or turn a piece
- move Shoot: a new piece in a line
- move Slide: any distance in a line
- move Step: to a neighbour
- move Swap: swap players or pieces
- move Vote: answer a proposal

## moves-parts.md: The parts of a move (1400 words)

- apply: what a move does on the way
- between (between): what is passed or jumped
- flips: makes a piece two-sided, for (flip ...)
- from (from): where a move starts
- piece (piece for a move): the piece that is added
- player (player for a move): a player by number
- then: says what happens after a move
- to (to): where a move ends

## moves-choice.md: Which moves are allowed (2800 words)

- allCombinations: joins each move of two lists
- and (effect): several effects, all of which happen
- append: one move out of many
- avoidStoredState: no return to a stored position
- do: something first, or only moves that leave something true
- firstMoveOnTrack: the first place of a track with moves
- forEach Direction: each direction from a place
- forEach Group: each group of pieces
- forEach Piece: the moves of all pieces of a player
- forEach Player (effect): for each player
- forEach Site (effect): for each place of a set
- forEach Team (effect): for each team
- forEach Value (effect): for each number
- forEach, over players (effect): for a list of players
- if (effect): one list of moves or another
- max Captures: only the largest captures
- max Distance: only what uses most of the dice
- max Moves: only the longest turns
- or (effect): all moves of several lists
- priority: the first list with a move
- seq: effects one after the other
- while: again and again
- Not in this version: random.

## sowing.md: Sowing (800 words)

- sow: sowing seeds

## captures.md: Capturing and changing pieces (1900 words)

- attract: pulls pieces towards a place
- custodial: captures between two pieces
- directional: every piece in line behind a place
- enclose: captures groups without free places
- flip: turns a piece over
- intervene: captures the two pieces beside
- promote: replaces a piece
- push: pushes a row of pieces
- remove (effect): takes pieces off the board
- surround: captures what is surrounded
- take Control: changes the owner

## effects-moving.md: Moving and placing as an effect (1400 words)

- add (effect): a new piece
- claim: takes a place
- fromTo: moves a piece
- hop: jumps, mostly for (can Move ...)
- leap: leaps
- pass: does nothing
- select: choices of places
- shoot: shots
- slide: slides
- step: steps

## effects-state.md: What a move changes besides pieces (2200 words)

- addScore: adds points
- bet: sets the amount that a player bets
- forget Value: forgets a number
- moveAgain: another move
- note: shows a message to the players
- propose: makes a proposal
- remember State: stores the position, for (avoidStoredState ...)
- remember Value: remembers a number
- set Count (effect): the number of pieces on a place
- set Counter: the counter of the game
- set NextPlayer: who moves next
- set Pending: a mark for the next move
- set Pot: the number in the pot
- set Score (effect): a new score
- set State: changes the state of a piece
- set Value: the value of a piece or player
- set Var: a number with a name
- swap Pieces: lets two pieces change places
- swap Players: lets two players change sides
- trigger: marks that something happened
- vote: votes for a proposal
- Not in this version: set Team (effect).

## conditions-is.md: Conditions: is (4000 words)

- is Active: a player is still in the game
- is Blocked: a player can no longer connect
- is CaterpillarTree: a kind of tree of lines
- is Connected: a group connects regions
- is Crossing: whether two edges cross each other
- is Cycle: the game goes in a circle
- is Decided: a vote has passed
- is Empty: whether nothing is on a place
- is Enemy: belongs to an enemy
- is Even: whether a number is even
- is Freedom: a place has an empty neighbour
- is Friend: belongs to the own side
- is Full: the board is full
- is In: a place is in a set
- is LastTo: the kind of place of the last move
- is Line: a row of pieces
- is Loop: a closed ring of pieces
- is Mover: a player is to move
- is Next: a player is next
- is Occupied: whether something is on a place
- is Odd: whether a number is odd
- is Pattern: pieces in a shape
- is Pending: the last move left a mark
- is Prev: a player made the last move
- is Proposed: whether something has been proposed and the vote on it is ...
- is RegularGraph: every point has the same number of lines
- is Related: places are neighbours
- is Repeat: whether the position was there before
- is SpanningTree: lines join all points without a loop
- is Target: the board has the wanted pieces
- is Threatened: a place is attacked
- is Tree: lines without a loop
- is TreeCentre: the centre of a tree of lines
- is Triggered: something was triggered
- is Visited: visited in this turn
- is Within: a piece is in a set of places
- Not in this version: is Acute, is LastFrom, is Obtuse, is Reflex, is Right.

## conditions.md: Conditions: all, no, can, was and logic (1800 words)

- !=: different numbers or sets
- <: smaller
- <=: smaller or equal
- =: equal numbers or sets
- >: larger
- >=: larger or equal
- all Different (condition): places with different values
- all Groups: every group passes a condition
- all Passed: everybody passed
- all Sites: every place passes a condition
- and (condition): all are true
- can Move: a rule finds a move
- if (condition): one condition or another
- no Moves: a player is stuck
- no Pieces: no pieces left
- not: whether a condition is not true
- or (condition): one is true
- was Pass: the last move was a pass
- Not in this version: all Values, toBool, xor.

## sites.md: Sets of places (5400 words)

- difference (sites): one set without another
- expand: a set and the places around it
- forEach (sites): places that pass a condition
- if (sites): one set or another
- intersection (sites): places in all sets
- last Between: places the last move passed
- sites: places by number, coordinate or name of a region
- sites Around: the neighbours of places
- sites Between: places between two places
- sites Board: all places of the board
- sites Bottom: the first row, on the near side
- sites Centre: the middle
- sites Column: the places of a column
- sites Corners: the corners of the board
- sites Crossing: the edges that cross an edge
- sites Direction: places in a line
- sites Distance: places some steps away
- sites Empty: the places without a piece
- sites From: where moves start
- sites Group: a connected group
- sites Hand: a hand
- sites Incident: cells, edges or points that touch
- sites Inner: places not at the edge
- sites LastTo: places the last move changed
- sites Layer: one layer of balls
- sites Left: the places furthest to the left
- sites LineOfPlay: where a domino can go
- sites LineOfSight: what is seen from a place
- sites Occupied: places with pieces
- sites Outer: places at the edge
- sites Pattern: places of a found shape
- sites Pending: places left by (set Pending ...)
- sites Perimeter: places along the outline
- sites Phase: cells of one colour
- sites Playable: where a tile can go
- sites Random: places by chance
- sites Right: the places furthest to the right
- sites Row: the places of a row
- sites Side: one side of the board
- sites Start: where a piece began
- sites State: pieces with a state
- sites To: where moves end
- sites ToClear: pieces to be removed after the turn
- sites Top: the last row, on the far side
- sites Track: the places of a track
- sites Winning: places that win at once
- union (sites): the places of several sets together
- Not in this version: forEach Team (sites), sites Angled, sites Axial, sites Cell, sites ConcaveCorners, sites ConvexCorners, sites Edge, sites Horizontal, sites LastFrom, sites Loop, sites Major, sites Minor, sites Slash, sites Slosh, sites Vertical.

## counting.md: Numbers: counting and measuring (3400 words)

- count (number): pieces on a place or in a hand
- count Active: players still in the game
- count Cells: how many cells the board has
- count Columns: how many columns the board has
- count Groups: connected groups
- count Liberties: free places next to a group
- count Moves: moves since the start
- count MovesThisTurn: moves of this turn
- count Orthogonal: orthogonal neighbours
- count Pieces: pieces of a player
- count Players: how many players the game has
- count Rows: how many rows the board has
- count Sites: places in a set
- count SizeBiggestGroup: the largest group
- count SizeBiggestLine: the longest row
- count Steps: distance between places
- count StepsOnTrack: distance on a track
- count Turns: turns since the start
- count Value: how often a number is in a list
- count Vertices: points of the board
- countSizeBiggestGroup: the largest group, as games write it
- players All: the numbers of all players, and two more
- players Ally: the others in a team
- players Enemy: the enemies
- players Friend: the own team
- players NonMover: all but the player to move
- players Team1 to Team16: the players of a team
- size Array: how many numbers a list has
- size Group: size of a group
- size Territory: empty places closed in
- sizes Group: sizes of all groups
- Not in this version: count Adjacent, count Diagonal, count Edges, count LegalMoves, count Neighbours, count Phases.

## numbers.md: Numbers: arithmetic, lists and ranges (2600 words)

- %: remainder
- * (decimal number): the product of decimal numbers
- * (number): the product of numbers
- + (decimal number): the sum of decimal numbers
- + (number): the sum of numbers
- - (decimal number): minus
- - (number): minus
- / (decimal number): division
- / (number): division without a remainder
- ^ (number): power
- abs (number): a number without its minus sign
- array: a list of numbers
- difference (list of numbers): a list without other numbers
- exact: a range of one number
- if (list of numbers): one list or another
- if (number): one number or another
- intersection (list of numbers): what all lists have
- max (number): the largest of some numbers
- max (range): a range up to a number
- min (number): the smallest of some numbers
- min (range): a range from a number on
- range: a range of numbers, the ends included
- results: a number for each pair of places
- team: the players of the current team
- union (list of numbers): several lists in one
- values Remembered: the remembered numbers
- Not in this version: ^ (decimal number), abs (decimal number), cos, exp, log, log10, max (decimal number), min (decimal number), sin, sqrt, tan, toFloat, toInt.

## values.md: Numbers: places, players and what is remembered (3500 words)

- ahead: a place some steps away
- amount: the amount that belongs to a player
- arrayValue: one number of a list
- between (number): the current place between
- centrePoint: the middle place
- column: the column of a place
- coord: a place by its coordinate
- cost: the cost of places
- counter: counts the moves, can be set
- edge: the edge of the current move
- from (number): where the current move starts
- handSite: a place of a hand
- id (number): the number of a piece or player
- last From: where the last move started
- last To: where the last move ended
- layer: the layer of a place
- mapEntry: the partner of a number in a map
- mover: the number of the player to move
- next: the next player
- phase (number): the colour of a cell
- player (number): the current player of a loop
- pot: the number in the pot
- prev: the previous player
- regionSite: one place of a set
- row: the row of a place
- score (number): the score of a player
- site: the current place of a loop
- state: the state of a piece
- to (number): where the current move ends
- track (number): the current track of a loop
- trackSite EndSite: the last place of a track
- trackSite FirstSite: first place of a track with a condition
- trackSite Move: some steps further on a track
- value: the current number of a loop, or a piece's value
- value MoveLimit: the limit of moves
- value Pending: the number left by (set Pending ...)
- value Piece: the value of a piece
- value Player: the number of a player
- value Random: a random number
- value TurnLimit: the limit of turns
- var: a number that (set Var ...) stored
- what: which piece is on a place
- where: where a piece is
- who: whose piece is on a place

## turns.md: Phases, turns and repetition (1100 words)

- automove: makes forced moves by itself
- gravity: balls roll down
- meta: rules about all moves of the game
- nextPhase: when to go to another phase
- no Repeat: forbids repeated positions
- passEnd: what happens when all pass
- phase (phase): a part of the game with its own rules
- pin: balls that carry others stay
- swap: the pie rule
- Not in this version: no Suicide.

## end.md: Endings and scores (1000 words)

- byScore: ends the game
- end: how the game ends
- forEach (end rule): an end rule for every player
- if (end rule): a result when something is true
- payoff: the payoff of a player
- payoffs: ends the game
- result: who wins or loses
- score (score): the final score of a player

## looks-pieces.md: How pieces look (2200 words)

- hiddenImage: the picture of a hidden piece
- piece AddStateToName: a picture for each state
- piece Background: something under a piece
- piece Colour: the colours of a piece
- piece ExtendName: another picture by letters
- piece Families: which set of drawings
- piece Foreground: something over a piece
- piece Rename: the drawing of another piece
- piece Rotate: turns the drawing of a piece
- piece Scale: the size of a piece
- piece Style: draws a piece by special rules
- show Piece: state or value on a piece
- stackType: how stacks are drawn
- Without effect: suitRanking.
- Not in this version: piece Hidden.
- ComponentStyleType: special ways of drawing pieces
- PieceStackType: ways to draw stacks

## looks.md: How a game looks (4000 words)

- board Background: a picture behind the board
- board Checkered: gives neighbouring cells different colours
- board Colour: colours of the board
- board Curvature: how far curved lines bend
- board Foreground: a picture on the board
- board Placement: size of the board
- board Style: what kind of board it is
- board StyleThickness: thickness of lines
- colour: a colour
- graphics: how the game looks
- no Board: no board, only pieces
- no Curves: draws curved lines straight
- player Colour: the colour of a player
- player Name: names of the players
- region Colour: the colour of some places
- show AsHoles: shapes of holes
- show Check: marks a piece in danger
- show Cost: writes the costs
- show CurvedEdges: whether curved lines are drawn
- show Edges: the looks of the board's lines
- show Line: extra lines
- show LocalStateHoles: rings holes by state
- show PlayerHoles: rings the hole of a player
- show RegionOwner: colours the regions
- show Score: when the score is shown
- show StraightEdges: whether straight lines are drawn
- show Symbol: pictures or letters on places
- Without effect: adversarialPuzzle, drawHint Default, drawHint NextTo, drawHint None, drawHint TopLeft, hand Placement, hintLocation BetweenVertices, hintLocation Default, no Animation, no Sunken, show EdgeDirections, show Pits, show PossibleMoves, show SiteIndex.
- Not in this version: board Hidden, no HandScale, no MaskedColour, show Hints.
- BoardGraphicsType: parts of a board, to colour
- ContainerStyleType: the styles of boards
- UserColourType: colours by name

## about.md: What a file says about its game (600 words)

- aliases: other names of the game
- author: who made the game
- classification: where the game stands in Ludii's order
- credit: who wrote the file, and who helped
- date: when the game was made
- description: what the game is
- id (information): ludii's number of the game
- info: facts about the game
- origin: where the game comes from
- publisher: who sells the game
- rules (information): the rules in words, for players
- source: where the rules were found
- version: the version of Ludii

## words.md: Fixed words (1200 words)

- CardType: the cards of a deck
- HexShapeType: the outline of a board of hexagons
- HiddenData: what is hidden from a player
- PlayersTeamType: the teams
- RegionTypeStatic: groups of places a board has
- RelationType: which places are neighbours of each other
- RoleType: stands for a player, or for several
- SiteType: the kind of place
- StackDirection: from the top or the bottom
- StepType: the steps of a walk
- TilingType: tilings for boards
- TriShapeType: the outline of a board of triangles, counted in points
- WhenType: when a captured piece goes

## pictures.md: Names of pieces that have a picture (600 words)

- the names for (piece ...) that come with a drawing

## definitions-rules.md: Ready-made definitions: rules (7300 words)

- "IsEnemyAt" "IsFriendAt" "IsPieceAt": whose piece, or which, is on a place
- "IsInCheck": a piece could be taken
- "AllOwnedPiecesIn": all own pieces are in some places
- "DieNotUsed": the current die is still free
- "HandEmpty" "HandOccupied": the hand of a player
- "HasFreedom": the group touches an empty place
- "IsEmptyAndNotVisited": empty and new in this turn
- "IsPhaseOne" "IsPhaseZero": the colour of a cell
- "IsSingleGroup": all pieces of a player are connected
- "NoPieceOnBoard" "NoSites": nothing on the board, nothing in a set
- "IsEmptyOrSingletonStack" "IsSingletonStack" "NoEnemyOrOnlyOne": one piece at most, one exactly, or no two enemies
- "IsTopLevel": the top of a stack
- "IsEndTrack" "IsNotEndTrack" "IsOffBoard" "IsNotOffBoard": reaching or passing the end of a track
- "NewTurn" "SameTurn": the first or a later move of a turn
- "LastDirection" "LastDistance": of the last move
- "NextSiteOnTrack": a place further on the track
- "OccupiedNbors": pieces of a player around a place
- "LastHoleSowed" "OppositePit" "OppositePitTwoRows" "OppositeOuterPit": holes in sowing games
- "CaptureAll" "CaptureAllTeam" "HavingLessPiecesLoss" "ForEachPlayerNoPiecesLoss": losing without pieces, or with few
- "Checkmate": winning by checkmate
- "MancalaByScoreWhen": winning with more seeds
- "NoMoves" "BlockWin" "DrawIfNoMoves" "MisereBlockWin" "ForEachPlayerNoMovesLoss" "ForEachNonMoverNoMovesLoss": what happens without a move
- "NoMovesLossAndLessNumPiecesPlayerLoss" "NoMovesLossAndNoPiecesPlayerLoss" "NoMovesP1NoPiecesP2" "NoMovesP2NoPiecesP1": no moves or no pieces
- "EscapeWin" "EscapeTeamWin": winning when all pieces have left
- "FillWin" "ReachWin" "PieceTypeReachWin": winning on some places
- "Line3Win" "SingleGroupWin": winning with a line of three, or with one group
- "PhaseMovePiece": a phase in which the pieces move
- "CustodialCapture" "CustodialCapturePieceType": capture between two pieces
- "EncloseCapture" "SurroundCapture" "InterveneCapture": capture by surrounding, or on both sides
- "HittingCapture" "HittingStackCapture": sending an enemy to the start
- "ReplayIfCanMove" "ReplayIfLine3" "ReplayInMovingOn" "ReplayNotAllDiceUsed": when to move again
- "RollMove" "RollEachNewTurnMove": rolling before each move, or once in a turn
- "MoveToEmptyOrOccupiedByLargerPiece": onto a larger piece
- "HopAllPiecesToEmpty": a jump over any piece, without capture
- "HopCapture" "HopDiagonalCapture" "HopOrthogonalCapture" "HopRotationalCapture" "HopFriendCapture" "HopOnlyCounters" "HopStackEnemyCaptureTop": one jump with capture
- "HopCaptureDistance" "HopCaptureDistanceNotAlreadyHopped" "HopInternationalDraughtsStyle" "HopStackEnemyCaptureTopDistance": a jump with capture from any distance, or with removal at the end of the turn
- "HopSequenceCapture" "HopDiagonalSequenceCapture" "HopOrthogonalSequenceCapture" "HopRotationalSequenceCapture": the first jump of a chain
- "HopSequenceCaptureAgain" "HopDiagonalSequenceCaptureAgain" "HopOrthogonalSequenceCaptureAgain" "HopRotationalSequenceCaptureAgain": the later jumps of a chain
- "LeapCapture" "LeapToEmpty": leaps, with a walk
- "PromoteIfReach": promotion on the last row
- "RemoveAnyEnemyPiece" "RemoveAnyEnemyPieceNotInLine3": taking any enemy piece
- "SlideCapture": a slide that can take an enemy
- "DoubleStepForwardToEmpty": two places forward
- "StepToEmpty" "StepForwardToEmpty" "StepForwardsToEmpty" "StepBackwardToEmpty" "StepDiagonalToEmpty" "StepOrthogonalToEmpty" "StepRotationalToEmpty" "StepStackToEmpty": a step to an empty place
- "StepToEnemy" "StepToNotFriend": a step that captures, or may capture
- "BlackCellsSetup" "WhiteCellsSetup" "BottomTopSetup" "BeforeAfterCentreSetup": first rows, or all of the board but the middle
- "KnightWalk" "GiraffeWalk" "DominoWalk" "LWalk" "TWalk": paths of leaps and shapes of tiles

## definitions-boards.md: Ready-made definitions: boards and pieces (2900 words)

- "DraughtsEquipment": board and pieces of draughts
- "AlquerqueBoard" "AlquerqueBoardWithBottomTriangle" "AlquerqueBoardWithBottomAndTopTriangles" "AlquerqueBoardWithFourTriangles" "AlquerqueBoardWithEightTriangles": Alquerque, with triangles for tiger games
- "ThreeMensMorrisBoard" "ThreeMensMorrisBoardWithLeftAndRightTriangles" "NineMensMorrisBoard": Morris
- "CrossBoard" "PachisiBoard" "StarBoard" "LascaBoard" "KintsBoard" "FortyStonesWithFourGapsBoard": other boards
- "BackgammonBoard" "TableBoard": tables, with or without a bar
- "AlquerqueGraph" "AlquerqueGraphWithBottomTriangle" "AlquerqueGraphWithBottomAndTopTriangles" "AlquerqueGraphWithFourTriangles" "ThreeMensMorrisGraphWithLeftAndRightTriangles" "CrossGraph" "LascaGraph": the shapes alone
- "BackgammonTracks" "BackgammonTracksWithBar" "BackgammonTracksWithHands" "BackgammonTracksSameDirectionWithBar" "BackgammonTracksSameDirectionWithHands" "BackgammonTracksSameDirectionOppositeCorners" "BackgammonTracksSameDirectionOppositeCornersWithBars" "BackgammonTracksSameDirectionOppositeCornersWithBars2": routes on "BackgammonBoard"
- "TableTracksOpposite" "TableTracksOpposite2" "TableTracksOppositeWithHands" "TableTracksOppositeWithHands2" "TableTracksSameDirectionOppositeCorners" "TableTracksSameDirectionWithHands": routes on "TableBoard"
- "StickDice": sticks worth 0 or 1
- "ChessKing" "ChessQueen" "ChessRook" "ChessBishop" "ChessKnight" "ChessPawn" "ShogiGold": pieces with their moves
- "TwoPlayersNorthSouth": two players that face each other

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
