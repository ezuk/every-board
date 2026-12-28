# Fixed words

Words that several rules take, by the set they belong to. Directions are in directions.md, the parts of a board and the colours in looks.md.

## CardType

The cards of a deck.
Taken by card (equipment), card (card).

- Joker: Joker rank.
- Ace: Ace rank.
- Two: Two rank.
- Three: Three rank.
- Four: Four rank.
- Five: Five rank.
- Six: Six rank.
- Seven: Seven rank.
- Eight: Eight rank.
- Nine: Nine rank.
- Ten: Ten rank.
- Jack: Jack rank.
- Queen: Queen rank.
- King: King rank.

## HexShapeType

The outline of a board of hexagons.
Taken by hex.

- Square: As many rows as cells in the first row; every second row is one shorter.
- Rectangle: Rows and columns; every second row is one shorter.
- Diamond: A slanted square, as for Hex. Takes one size.
- Triangle: A triangle.
- Hexagon: A hexagon, the usual one.
- Star: A star with six points.
- Limping: A hexagon with three sides of the size and three that are one longer, in turn. Takes one size.
- Prism: A hexagon with one pair of long sides: rows of 3 4 5 5 5 4 3 for the sizes 3 and 5.

## HiddenData

What is hidden from a player. Without a word everything is.
Taken by is Hidden, sites Hidden, set Hidden (effect), set Hidden (start rule).

- What: Which piece it is. That there is one, and whose, can be seen.
- Who: Whose piece it is.
- State: The state of the piece.
- Count: How many pieces there are.
- Rotation: Which way the piece is turned.
- Value: The value of the piece.

## PlayersTeamType

The teams, for (players Team1) and the like.
Taken by players Team1 to Team16.

- Team1 to Team16: The players of a team.

## RegionTypeStatic

Groups of places that the board has by itself.
Taken by regions, is Connected, is Blocked.

- Rows: Each row.
- Columns: Each column.
- AllDirections: The lines from each place.
- HintRegions: The regions of the hints of a puzzle.
- Layers: Each layer.
- Diagonals: Each diagonal.
- SubGrids: The large squares of a Sudoku.
- Regions: The regions of the equipment.
- Vertices: The points.
- Corners: Each corner.
- Sides: Each side.
- SidesNoCorners: Each side, without the corners.
- AllSites: All places.
- Touching: The pairs of places that touch.

## RelationType

Which places are neighbours of each other.
Taken by is Related, directions, count Steps, sites Distance, surround, show Edges.

- Orthogonal: Cells that share an edge. Points that are joined by a line.
- Diagonal: Cells that share a corner, across it. Points across a cell.
- OffDiagonal: Cells or points that touch at a corner but not straight across it, as on boards of triangles.
- Adjacent: All of the three for cells: whatever touches. For points only those that are joined by a line.
- All: Every neighbour of any kind.

## RoleType

Stands for a player, or for several.

- Which words work depends on the rule. A rule that needs one player takes Mover, Next, Prev, P1 to P16, Player and Team1 to Team16; for the others the number of the player is -1.
- In (sites Occupied by:...), (count Pieces ...), (no Pieces ...) and the like all of them work.

- Neutral: Nobody.
- P1 to P16: A player by number.
- Team1 to Team16: The players of a team.
- TeamMover: The team of the player to move.
- Each: In the equipment: one for every player.
- Shared: In the equipment: one that all players use.
- All: Everybody, with neutral pieces.
- Mover: The player to move. In (then ...) and in the end rules it is still the one who just moved.
- Next: The player who moves next.
- Prev: The player who moved before. When it is the same as Mover, the player is in the middle of a turn of several moves.
- NonMover: Everybody but the player to move. In (sites Occupied ...) and (count Pieces ...) neutral pieces are in it as well.
- Enemy: The players who are not in the team of the player to move.
- Friend: The player to move and the team.
- Ally: The others in the team of the player to move. Without teams nobody.
- Player: The player that (forEach Player ...) or the like is at.

## SiteType

The kind of place.

- (board ... use:Vertex) makes one kind the usual one. Everything that is written without a kind is about that kind.

- Vertex: The points where lines meet, such as those where stones go in Go.
- Edge: The lines between points, such as those that are drawn in Dots and Boxes.
- Cell: The areas of the board, such as the squares of a chess board.

## StackDirection

From which end a stack is gone through.
Taken by count Stack, forEach Level (sites), forEach Level (effect).

- FromBottom: From the bottom up.
- FromTop: From the top down.

## StepType

The steps of a walk.
Taken by tile, is Pattern, is PyramidCorners, sites, sites Pattern, move Leap, leap.

- F: One step ahead, in an orthogonal direction.
- L: A turn to the left.
- R: A turn to the right.

## TilingType

Tilings with more than one shape of tile. The digits are the shapes that meet in a corner.
Taken by tiling.

- T31212: Triangles between shapes with twelve sides.
- T3464: Hexagons, squares and triangles, as in Kensington.
- T488: Octagons with squares between them.
- T33434: Squares and pairs of triangles.
- T33336: Hexagons with triangles around them.
- T33344: Rows of squares and rows of triangles in turn.
- T3636: Hexagons and triangles.
- T4612: Squares, hexagons and shapes with twelve sides.
- T333333_33434: Triangles, with squares between some of them.

## TriShapeType

The outline of a board of triangles, counted in points.
Taken by tri.

- Square: As many rows as points in the first row; every second row is one shorter.
- Rectangle: Rows and columns; every second row is one shorter.
- Diamond: A slanted square, as many rows as columns. Takes one size.
- Triangle: A triangle.
- Hexagon: A hexagon, the usual one.
- Star: A star with six points.
- Limping: A hexagon with three sides of the size and three that are one longer, in turn. Takes one size.
- Prism: A hexagon with one pair of long sides: rows of 3 4 5 5 5 4 3 for the sizes 3 and 5.

## WhenType

When a captured piece goes.
Taken by from (number), move Remove, remove (effect).

- StartOfTurn: At the start of the next turn.
- EndOfTurn: At the end of the turn, when all its moves are made.

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
