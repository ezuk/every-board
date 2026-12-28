# 10. Drawing a position (Ludii 8ba67089)

Path shorthands: `VC`=ViewController/src/view, `PL`=Player/src/app, `MG`=Core/src/metadata/graphics, `CM`=Common/src.
Units are pixels in Java2D (y down) unless "unit coords" (topology space, y up). `int(x)` = truncate toward zero. `a/b` between ints = integer division. `crp` = the container's `cellRadiusPixels`; `cr` = `cellRadius` (fraction of placement width). `W` = placement width.
Line numbers were checked by grep where given; bare file names mean the whole class.

## 1. Style and controller selection
PL/utils/MVCSetup.java:32-50:
- metadata `boardStyle()` non-null overrides `board.style`.
- per container: createStyle(container.style()), controller(container.controller()).
- per component: metadata `componentStyle(owner, name)` non-null overrides `component.style`; then createStyle. metadata noAnimation read here.
VC/../bridge/ViewControllerFactory.java:69 (null type -> Board / Piece; unknown name: ContainerStyleType -> Board, ComponentStyleType -> Piece).

Core defaults: puzzle board -> Puzzle (Core/src/game/equipment/container/board/Board.java:144); board defaultSite Vertex or Edge -> Graph (:155), else Board (:157). SurakartaBoard -> Graph. Boardless -> Boardless. Hand, Dice, Deck containers -> Hand. Components: Card->Card, Die->Die, Domino->Domino, Tile->LargePiece (if it has a walk) or Tile, Piece->null(=Piece). Controllers: Basic (default), Pyramidal.

| Container style | placement | design | components |
|---|---|---|---|
| Board (+Spiral, Lasca, Shogi, Go, Tafl, Janggi, Xiangqi, SnakesAndLadders, ConnectiveGoal, UltimateTicTacToe, Isometric) | BoardPlacement | own or BoardDesign | ContainerComponents |
| Hand, Deck, Dice | HandPlacement | none (null svg) | ContainerComponents |
| Backgammon, Table | own | own | ContainerComponents with pieceScale 1.1 |
| Boardless | zoom | empty | ContainerComponents |
| Connect4 | own | own | own |
| HoundsAndJackals | own | own | default |
| Mancala | BoardPlacement | own | own |
| Shibumi | Pyramidal | own | default |
| Surakarta | own | own | default |
| Chess | (extends Puzzle) | ChessDesign | as Puzzle row |
| Puzzle, Sudoku, Kakuro, Hashi | BoardPlacement | Puzzle family | PuzzleComponents only if deduction puzzle, else default |
| Graph | (extends Puzzle) BoardPlacement | GraphDesign(orth=true, diag=true) | as Puzzle row |
| PenAndPaper | extends Graph | GraphDesign(false,false), forces noAnimation | own |
| Futoshiki | extends Graph | own | as Puzzle row |
PuzzleStyle.java:20 picks PuzzleComponents iff `game.isDeductionPuzzle()`; Chess, Graph (GraphStyle.java:11) and everything below them inherit that choice.

GraphStyle constants: baseGraphColour (200,200,200), baseVertexRadius 6, baseLineWidth 3.

Component styles: Piece, Text (=Piece with string visuals), Card, Die, Domino, Tile, LargePiece, ExtendedShogi, ExtendedXiangqi, NativeAmericanDice.

## 2. Coordinates and placement

### 2.1 Normalisation (run in every container style constructor; mutates topology) VC/container/BaseContainerStyle.java:83-84
- normalise (VC/../util/ContainerUtil.java:66-112): bbox over VERTICES only. min/max = x range, unless y range is larger, then y range. Every vertex, edge, cell: x'=(x-min)/(max-min), y'=(y-min)/(max-min) (same min,max for both axes).
- center (:132): vertex bbox, shift all elements so bbox middle = 0.5 on each axis.
- screenPosn (VC/container/aspects/placement/ContainerPlacement.java:129):
  `X=int(pl.x + p.x*pl.w)`, `Y=int((pl.y*2 + pl.h) - (pl.y + p.y*pl.h))`. Truncation, y flipped.

### 2.2 cellRadius (ContainerPlacement.java:64)
```
min=1.0
if container.defaultSite==Cell: min over cells of GraphUtil.calculateCellRadius(cell)   // mean distance cell centroid -> its edge centroids, 0 if no edges
else: min = half of the smallest positive distance between vertex neighbours
if 0<min<1: cr=min
else: m = smallest pairwise vertex distance (start 1.0); cr=m/2
```
Pyramidal multiplies by 1.4.

### 2.3 BoardPlacement (BoardPlacement.java:20-105)
Input rect = square (0,0,S,S), S=min(view w,h) (PL/views/BoardView.java:37-48 also has exhibition variants).
```
center=(0.5,0.5); scale = 0.8 - cr  if board.defaultSite==Vertex else 0.8
if metadata boardPlacement(offsetX,offsetY,s): center += offsets; scale *= s
unscaled = (pl.x, pl.y, pl.w + pl.x, pl.h)
placement = (int(pl.x + pl.w*(1-scale)*center.x), int(pl.y + pl.h*(1-scale)*center.y), int(pl.w*scale), int(pl.h*scale))
crp = int(cr * placement.w)
```
center.y is applied in screen direction (positive = down).
Order on setup: normalise, center, calculate cr, place.

Subclasses:
- Backgammon: n=|vertices|, home=n/4, px=pl.w, ux=2*home+2, uy=2*(home-1)+2, unit=px/(ux+1)/2*2, border=unit/2, ax=px/2-int(ux*unit/2.0+0.5), ay likewise with uy, cx=ax+border, cy=ay+border, half=n/2, off=int(0.08*|v0.x*px - v1.x*px|). Vertex i: sign=-1 if i<half else 1; x=cx+(i%half)*unit+unit/2; y=cy+(i/half*10)*unit+unit/2+sign*off (all int); centroid=(x/px,y/px). Then normalise/center/radius/place. This runs again at EVERY board render and `off` uses the current v0,v1 distance (already normalised), so a re-render (resize, cache clear) can move points slightly. Compute it once in a new implementation.
- Table: same, but unit=px/ux/2*2, and x += 0 if (i/(half/2))%2==0 else unit.
- Connect4: place with center (.5,.5), scale 1. rows=6, cols=#cell columns, u=px/(cols+1), x0=px/2-int(0.5*cols*u+0.5), y0 likewise with rows. First `cols` cells get (x0+col*u+u/2, y0+u/2)/px.
- HoundsAndJackals: center (0.5,0.6), scale 0.7.
- Surakarta: rows=#vertex rows-1, cols likewise, maxDim, extra=min(rows,cols)/2, loops=#tracks/2, if loops>=extra: extra+=1; full=maxDim+2*extra; scale=1.1*maxDim/full (Square basis) or 0.9*maxDim/full (Triangular), else unchanged; centred; crp=int(cr*input.w*scale).
- Boardless: recomputed when state hash changes. bbox of centroids of occupied or playable cells, expanded by cr; zoom=min(1/dx,1/dy), centre of bbox (default 1 and 0.5 if none). walk=max(1, max maxStepsForward over large pieces); maxZoom=10.0/walk (cap). Every cell/edge/vertex p' = 0.5+(p-centre)*zoom. drawnCells: all cells, but non-playable unoccupied ones replaced by dummy Cell with centroid (-1,-1). drawnEdges: for each edge, for each adjacent playable/occupied cell add it (so an edge can appear twice). drawnVertices once. crp=int(cr*pl.w*zoom).

### 2.4 Hands (placement/HandPlacement.java:23-140)
metadata `hand Placement`: item whose player == owner gives custom (offsetX, offsetY, scale) and `vertical`.
```
if custom: bw,bh = board unscaled size; x=custom.x; y=custom.y*(vertical?1:-1); w=scale, h=1.0  (vertical: w=1.0, h=scale)
           pl=(int(bw*x), int(bh*y), int(bw*w), int(bh*h))
longest=pl.w, shortest=pl.h (swapped if vertical)
crp=int(0.6*shortest)/2 ; cr=crp/longest (double)
if crp > longest/numSites/2 (int): crp=longest/numSites/2 ; cr=1.0/numSites/2
xBuffer = (owner>numPlayers && !custom) ? ((pl.w - crp*2.0*n)/2)/pl.w : 0
site i: centroid = (cr*2*(i+0.5)+xBuffer, 0)      vertical: (0, cr*2*(i+0.5)+yBuffer(=0))
```
Then each cell's vertices are normalised to their bbox (vx,vy in 0..1) and set to (x - cr + vx*cr*2, y + wh - vy*wh*2), wh=cr*(pl.w/pl.h). `custom.y` comes straight from the hand item; offsets default 0, scale 1, vertical false.

### 2.5 Player panel (PL/views/players/PlayerView.java:45-70)
maxHandHeight=100, maxPanel=0.7. Landscape: board=app.h (or custom board width), startX=board+8, startY=8, w=app.w-board, h=min(100,int(app.h*0.7/numPlayers)) (the +40 to startY at :58 is `SettingsExhibition.exhibitionVersion` only, not web). Portrait: board=app.w, startX=8, startY=board+48 (web +88), w=board-8, h=min(100,int((app.h-board)*0.7/n)).
Page of player p: (startX, startY+(p-1)*h, w, h). A player's hand = the LAST container with isHand && owner==p (PlayerViewUser.java:581).
Hand rect (PlayerViewUser.java:100-126): push = swatchWidth + maxNameWidth + nameRect[p].height*2 (+fontSize*3 if any AI); m=int(0.05*h); rect=(x+push+m, y - h/2, w-push-2m, h).
Shared hand (owner numPlayers+1; PlayerViewShared.java): page (0,0,board,board/10); painted at (x, y-h/2, w, h) so it overlaps the board top.
Hand draw order: setPlacement, COMPONENTS, INDICES, POSSIBLEMOVES (no board image).
Swatch: r=int(0.275*h), centre (x+r, y+h/2); discs r+2 ring then r fill; outline (63,63,63) or (215,215,215); inactive fill blended 0.75 toward white (hover 0.5) and struck through with white width-7 cross of ±20. Number: Arial bold r, contrast-favour-light colour. Name font Arial 16; mover (50,50,50), others (215,215,215), winner red; name truncated with "..." at 200px (250 if font>20). metadata playerName appended " (name)".

## 3. Frame and draw order
BoardView.paint (PL/views/BoardView.java:56-109) on the board container: BOARD (if showBoard or boardless), GRAPH, CONNECTIONS, AXES, COMPONENTS (if showPieces), HINTS (deduction puzzles), CANDIDATES, TRACK, PREGENERATION, INDICES, COSTS, POSSIBLEMOVES, then ending-move marks. GRAPH/CONNECTIONS/AXES/TRACK/PREGENERATION are settings toggles, all off by default. COSTS is NOT a setting: it draws iff metadata showCost (BaseContainerStyle.java:218-220). HINTS is skipped iff metadata drawHintType==None (:132). Ending-move marks need setting showEndingMove (default true, PL/utils/SettingsPlayer.java:109).
Context used for all drawing = `InformationContext(real, pov)` (PL/utils/ContextSnapshot.java:32-75), so hidden data is already removed: pov = mover; deduction puzzle: mover; network game: own number; else if hideAiMoves (default TRUE, SettingsPlayer.java:117) and exactly one player is human: that human.
Board image is not drawn if metadata boardHidden (NoBoard). Board SVG canvas = unscaled size, drawn at (0,0).

### 3.1 Overlays
- drawIndices (BaseContainerStyle.java:247): colours cells (0,200,0), edges (100,0,100), vertices (255,0,0); generic showIndices/Coordinates applies only if container index>0 or board.defaultSite==that type, plus per-type flags; order cells, edges, vertices; showIndices draws element.index(), showCoordinates draws element.label() (:288; both may be on, drawn on top of each other). Container index: black Arial bold displayFont*3 at placement centre (+crp y if index>0).
- drawElementCost: text = element.cost(), Arial bold crp/5, same three colours.
- drawPossibleMoves (:302): skipped during animation and for deduction puzzles. alpha 63; sz=min(16,int(0.4*crp)). Every marker, of all three kinds, is two discs, both alpha 63: black diameter sz+4 at int(x-2-sz/2+off), then coloured diameter sz at int(x-sz/2+off) (y alike; off = stack offset). Kinds: choosing between consequences: orange (249,166,0); else, only if setting showPossibleMoves (default false) and trial not over: from-sites (nothing selected) blue (0,127,255), to-sites of the selected site red (255,0,0).
- Ending move (PL/move/MoveVisuals.java:257-322): copy context with mover=prev; first end rule (If with result) whose satisfyingSites is non-empty. Black disc radius int(crp/2*1.1)+2 then disc radius crp/2 (crp/2 int) alpha .7: not over: orange(1,.7,0) if last mover active, green if nextDrawRank > its rank, red if < (equal: colour stays black); over: green if winner else red. Colours pure (0,255,0)/(255,0,0). `If` rules without a result are skipped; the search stops at the first rule with sites.
- Axes (VC/container/aspects/axes/BoardAxis.java): only if container topology numEdges()==4. fontBuf=fontSize/pl.h (int font size / double height). minX/minY over default-site centroids. Row r label r+1 at (minX-cr-fontBuf, minY+2cr*r); column c label 'A'+c at (minX+2cr*c, minY-cr-fontBuf). Black, outlined, centred.
- Tracks (aspects/tracks/ContainerTrack.java): arrows per shown track; developer toggle only. N=#tracks, shift=crp/(N+2)/2.0, push=-N+2 then incremented twice per track; each segment offset perpendicular by push*shift, joined with neighbours by line intersection; width=max(int((crp/4+0.3*(crp-crp/4))/2.5),1); head max(width,3), len int(1.75*max(width,5)); owner colour (black if 0). Segments touching hands skipped.

### 3.2 Outlined centred text (VC/../util/StringUtil.java:26)
rect=string bounds; x=int(px-w/2), y=int(py+h/2.7); if a graph element with layer>1 is passed: x=int(px-w/2+(layer/2)*w+5). Outline: stroke int(fontSize/5), contrast-favour-dark of text colour, drawn twice, then fill.

### 3.3 Arrow (VC/../util/ArrowUtil.java)
Line (round cap) from start to the midpoint of the head base; filled triangle tip=end, base at distance headHeight back, half-width headWidth.

## 4. Board design (VC/container/aspects/designs/board)
### 4.1 Colour slots and strokes (BoardDesign.java:159-258)
Args order: (inner, outer, Phase0..Phase5, symbols, swThin, swThick). Slot enum BoardGraphicsType: InnerEdges0, OuterEdges1, Phase0..5=2..7, Symbols8, InnerVertices9, OuterVertices10. Inner and Outer VERTICES default to the `inner` colour. Then every slot with metadata boardColour(type) is overridden. thin=swThin*boardThickness(InnerEdges), thick=swThick*boardThickness(OuterEdges). Caps butt, joins miter. Ends by building the symbol list (4.5).

| design | inner | outer | P0 | P1 | P2 | P3 | symbols | swThin | swThick |
|---|---|---|---|---|---|---|---|---|---|
| BoardDesign | E | E | 210,230,255 | 210,0,0 | 0,230,0 | 0,0,255 | black | max(1,crp/15.0) | =thin |
| Puzzle, ConnectiveGoal | 120,190,240 | same | 210,230,255 | 210,0,0 | 0,230,0 | 0,0,255 | black | max(1,crp/15.0) | =thin |
| Chess | black | 150,75,0 | 200,150,75 | 250,221,144 | 223,178,110 | 255,240,200 | black | max(1,int(.005W+.5)) | =thin |
| Spiral | black | 150,75,0 | 200,150,75 | 250,221,144 | 223,178,110 | - | - | same as Chess | =thin |
| Tafl | 220,170,70 | 175,125,75 | 250,200,100 | - | - | - | black | max(1,int(.003W+.5)) | 2x |
| Go | 160,140,100 | black | 255,230,150 | - | - | - | 130,120,90 | max(0.5,.002W) | =thin |
| Shogi | 100,75,50 | 100,75,50 | 255,230,130 | - | - | - | black | max(1,int((0.4/nVertices)*W+.5)) | =thin |
| Xiangqi | 100,75,50 | 100,75,50 | 255,230,130 | - | - | - | black | .005W rule | =thin |
| Janggi | 100,75,50 | 100,75,50 | 255,165,0 | - | - | - | black | .005W rule | =thin |
| Lasca | - | - | 200,200,200 | - | - | 255,255,255 | - | .005W rule | 2x |
| Shibumi | - | - | - | - | 66,165,245 | 255,255,255 | - | .005W rule | 2x |
| Sudoku | 120,190,240 | same | 210,230,255 | - | - | - | 200,50,200 | .005W rule | 2x |
| Kakuro | 120,190,240 | - | 210,230,255 | - | - | - | 120,190,240 | .005W rule | 2x |
| Hashi | black | - | - | - | - | - | black | max(1,int(.003W+.5)) | 2x |
| HoundsAndJackals | 200,200,200 | - | - | - | - | - | 140,140,140 | .005W rule | 2x |
| Backgammon, Table | 120,190,240 | 125,75,0 | 210,230,255 | - | - | - | black | max(1,int(.0025W+.5)) | int(2x) |
| Connect4 | same as Table | | | | | | | | |
| Surakarta | 50,150,255 | - | 180,230,255 | 0,175,0 | 230,50,20 | 0,100,200 | - | max(1,.005W+.5) float | 2x |
| UltimateTTT | 50,150,255 | - | 180,230,255 | 0,175,0 | 230,50,20 | 0,100,200 | - | max(1,.005W+.5) float | 2x |
| SnakesAndLadders | - | - | 210,240,255 | 190,220,255 | - | - | shade(210,240,255 ; .25) | .005W rule | max(2,int(.002W+.5)) |
| Mancala | - | 125,75,0 | 255,220,100 | - | - | - | 127,100,50 | max(1,int(.001W+.5)) | 2x |
| Graph | 200,200,200 | same | - | - | - | - | 200,200,200 | see 4.7 | =thin |
`-` = null. E = (120,190,240) only if settings flatBoard (default false) or metadata noSunken; else null.

Consequence: in the default sunken Board style no inner/outer edges are drawn (edge drawing needs non-null colour with alpha>0) unless metadata sets a colour; grid lines come from cell shading.

### 4.2 BoardDesign order (BoardDesign.java:94-142)
ground(background), fillCells, inner edges, outer edges, symbols, ground(foreground). checkeredBoard = metadata checkeredBoard (default false), straightLines = straightRingLines.
Other designs:
| design | order |
|---|---|
| Puzzle, (ConnectiveGoal without inner) | bg, fillCells, inner, outer, symbols, hint-region outlines if showRegionOwner, fg |
| Chess | bg, fillCells (checkered forced true), symbols, fg. No edges |
| Tafl | fillCells, inner, symbols incl. added knot on each centre cell ("knotTriangle" scale .8 if vertexCount%3==0 else "knotSquare" .9), outer |
| Go | fillCells, inner, outer, symbols incl. star "dot" scale .3 (4.6) |
| Shogi | fillCells, inner, dots .2 (if numEdges==4), symbols, outer |
| Xiangqi | fillCells, inner(special), symbols, xiangqi marks, outer |
| Janggi | boardOutline, inner(special), outer |
| SnakesAndLadders | fillCells(special), snakes, ladders, outer |

### 4.3 ground and outline (BoardDesign.java:261-707)
boardBackground/Foreground: ALL matching items. At screenPosn(.5,.5):
- no path and no text: drawBoardOutline(scale=max(sx,sy), offsets, mainColour, secondaryColour, rotation).
- path: svg with edge=symbol colour (or secondary), fill=mainColour; offsets*maxDim; rect(px+offX-sx*maxDim/2, py+offY-sy*maxDim/2, int(sx*maxDim), int(sy*maxDim)).
- (text branch exists but is dead: BoardBackground/BoardForeground have no text argument.)
- items out of range are skipped: scale 0..100, rotation 0..360, offsets -1..1.
drawBoardOutline: bbox of vertex screen positions + offset (int+=float truncates); margin=int(crp*scale+0.5); fill rect with main colour or Phase0; g2d.rotate(rotation) takes RADIANS and is never undone, so everything drawn later on this board image is rotated too (quirk); outline offsets are raw pixels, not fractions, so -1..1 truncates to nothing; stroke secondary with strokeThin if given.

### 4.4 Cells (BoardDesign.java:324-412; VC/../util/ShadedCells.java)
For every topology cell, polygon from its vertices in order (edge looked up between consecutive ones; curved if a line symbol gave that edge tangents, which mutates the topology). Base colour = Phase0, or colour of the cell's phase if checkered. A regionsToFill entry with siteType Cell containing the cell (no path/text) replaces the colour: lists are scanned in order, first match inside a list, and a later list overrides (BoardDesign.java:393-405). When shading, only shade [1] is replaced; the bevel shades [0],[2] keep the phase colour. A null region colour means setColor(null), which keeps the previous colour: the phase colour when flat, the [2] or [0] shade last used when shaded. If flatBoard or noSunken: flat fill. Else shaded:
```
base[phase] = phase colours (null later phase = int(0.8*previous) per channel, alpha copied)
   // the null-P0 fallback (250,221,144) at ShadedCells.java:338 is unreachable: it reads the alpha of the null colour and throws, aborting the render. No design with null P0 fills cells.
[0]=int(0.75*base) ; [1]=base ; [2]=min(255, 32+int(sqrt(v/255)*255)) per channel
phase = checkered ? phaseByElementIndex(Cell,i) : 0      (MAX_CELL_COLOURS=6)
fill path with [0]
for each segment flagged: triangle (bbox centre, segment start, segment) filled [2]
inner = same path with every point moved toward centre by 1 px: p' = c + (d-1)/d*(p-c), d=|p-c|
fill inner with [1]
```
Flagging: angle = atan2 of unit vector centre->segment midpoint (screen). Line: flagged if a>0.9pi or a<-0.1pi. Cubic/quad: if a>0.1pi or a<-0.9pi. Segment counter includes MOVETO and CLOSE. Quad inner-path code indexes coords[3],coords[4] instead of [2],[3] (bug).
`checkeredBoard` metadata is read only by BoardDesign (Board, Isometric), ConnectiveGoal and Puzzle (BoardDesign.java:100, ConnectiveGoalDesign.java:47, PuzzleDesign.java:71); Chess forces true (ChessDesign.java:25); every other design ignores it (false). straightRingLines: the same three plus Graph (GraphDesign.java:66). fillCells is called only by Board, ConnectiveGoal, Chess, Xiangqi, Tafl, Go, Shogi, SnakesAndLadders, Sudoku, Kakuro, Puzzle: so Cell region colours have no effect in Graph, PenAndPaper, Futoshiki or the custom boards.

Phase assignment (Core/src/game/util/graph/MeasureGraph.java:979-1085), per element type: while some element has no phase: start = first such (ids order), mark phase 0, deque BFS: pop front; skip if visited; phase = smallest p in 0..3 not used by neighbours (first match of each neighbour's flags), 4 if all four used; set the flag (flags accumulate); for each unvisited neighbour: push_front if its neighbours already show >1 distinct phase, else push_back. Neighbours: face = faces across its edges; vertex = other ends of its edges; edge = edges sharing either endpoint. `elementPhase` returns the LOWEST flag 0..5 set, else -1 (Core/src/other/topology/Topology.java:2043).

### 4.5 Symbols, lines, edges, vertices (BoardDesign.java:415-1000)
setSymbols (:848): for each regionsToFill list with regionSiteType==wanted: same type -> fill entry; Cell->Edge: the region's outer edges (cells' edges appearing exactly once, endpoints matched within 1e-4 either way) become line symbols coloured by the region colour, else by the owner colour of the region's role, else symbol colour (owner = first equipment region owning a cell that has that edge). These lines have LineStyle Thin (width thin*scale), site type Vertex, no curve. A region looked up by name gives one list PER matching equipment region; its role must equal the item's role exactly (null = any). Then append drawLines items, then drawSymbol items.
drawSymbols (:710), in list order:
- line: colour mainColour or outer-edge colour; width thin*scale or thick*scale by LineStyle; endpoints = centroids of the two elements of siteType; straight or cubic curve.
- image (site!=-1): rect(x + int(offX*crp*2) - sx*crp, y + int(offY*crp*2) - sy*crp, int(sx*crp*2), int(sy*crp*2)); edge colour default = symbol colour, fill = mainColour; rotation.
- text: Arial PLAIN int((0.85*cr*W+0.5)*scale), mainColour, outlined, centred.
Then ShowSitesIndex numbers in white with the same font (no scale): index + additionalValue.
drawSymbols is called only by Board, Chess, ConnectiveGoal, Go, Shogi, Tafl, Xiangqi, Graph family and Puzzle; ground images only by Board, Chess, ConnectiveGoal, Graph family and Puzzle. So metadata symbols, lines and backgrounds are silently ignored on Mancala, Backgammon, Table, Connect4, Janggi, Lasca, Shibumi, Hashi, Sudoku, Kakuro, UltimateTTT, SnakesAndLadders, Surakarta, Spiral, HoundsAndJackals (and backgrounds also on Go, Shogi, Tafl, Xiangqi).
StrokeUtil: Hidden -> width 0 (hairline in Java2D, still visible); dashed = {3w,3w} butt; dotted = {0,2.5w} round.
Edge drawing with metadata (:447): exclude edges that have a Vertex line symbol; filter by showStraightEdges/showCurvedEdges; chain into polylines: start at first edge's vA, repeatedly take the first remaining edge whose vA or vB matches the current end within 1e-4; close if end==start. Then redraw any Edge-type colour region (no image) in its colour, with this group's stroke and filters; this happens after EACH edge group call, so both the inner and the outer call repaint it (BoardDesign.java:427-444).
Bug: relation edges built for cell connections have both vertex indices -1, so `forwards` (vA.index()==current.index()) is always true and an edge walked backwards in the chain adds a line to the point it is already at: the segment is missing. Diagonal vertex relations have real indices and are fine.
Curve: used if both edge tangents exist and not straightLines. Spline: control = vertex + 0.333*dist*tangent (boardCurvature default 0.333). Bezier: the tangent values are absolute control points.
inner vs outer: edge property OUTER (GraphUtil.inner/outerEdgeRelations). Diagonal relations from vertex pairs with index b>a; cell connections likewise.
drawVertices (:550-630): if showRegionOwner and not puzzle: each region vertex: grey(127) disc radius 2r+2 then owner colour disc radius 2r (doubles, not truncated). Then every vertex: outer/inner colour (override colour if current alpha != 0; region colour), disc radius r.

### 4.6 Special designs
Go star points (vertex indices; w=#columns, h=#rows of default site, all int), dot scale .3:
- w>13: rows {w*3, w*(h-1)/2, w*(h-4)} + {3, w/2, w-4} (9 points).
- 9<w<=13: w*3+3, w*3+w-4, w*(h-1)/2+w/2, w*(h-4)+3, w*(h-4)+w-4.
- else: w*2+2, w*2+w-3, w*(h-1)/2+w/2, w*(h-3)+2, w*(h-3)+w-3.
Shogi dots: w=#cell columns+1, h=rows+1, iv=ih=w/3; if #cells==1296 (Taikyoku): iv=6, ih=7. Vertices: w*iv+ih, w*iv+w-ih-1, w*(h-iv-1)+ih, w*(h-iv-1)+w-ih-1.
Xiangqi/Janggi inner lines: every vertex/orthogonal-neighbour pair unless it crosses y=0.5 (keep iff (ya<.5||yb>.5)&&(ya>.5||yb<.5)), plus palace diagonals by vertex index 3-23, 5-21, 86-66, 84-68 (Xiangqi only if 90 vertices; Janggi always).
Xiangqi marks (/svg/xiangqi/symbol*.svg), sz=2crp, vw=#vertex columns: symbol.svg at vw*2+{1,7}, vw*3+{2,4,6}, vw*6+{2,4,6}, vw*7+{1,7}: rect(x-int(.375sz)..), size .75sz; symbol_left at vw*3, vw*6: x-.125sz; symbol_right at vw*3+8, vw*6+8: x-.6sz; y-.375sz. (Offsets truncate the whole expression (int)(x - k*sz).) fill=symbol colour, edge black.
Lasca: outline = bbox of vertex positions (min/max start ±9999) expanded int(1.1*crp) filled P0; discs radius 0.95*crp in slot Phase3 colour.
Shibumi: rO=int(1.1crp), rI=int(.75crp); rounded rect around the 4 vertex corners (indices 0,2,3,1) with quadratic corners radius rO, even-odd with a hole disc rI at each layer-0 vertex; drawn twice: translated +rI/4 in (60,120,200), then net -rI/4... (transform applied cumulatively: path is +rI/4 then additionally -rI/4, so second pass is at offset 0) colour (80,170,255).
SnakesAndLadders: map entries are visited in Trove hash order (`map().keys()`), which decides which snake or ladder is on top. Cells: phase1 colour if (col+row)%2==0 else phase0; white number Arial PLAIN int(.85cr*W+.5): row even -> index+1 else row*10+10-col; at (cx-int(.5w), cy+int(.3h)). Maps: all entries from>to snakes first, then from<to ladders. u=cr*W.
 Ladder: ends clipped .5u along the line; half-width .3u; rungs int(.75*len/width), draw r=1..n-2 at t=r/(n-1); stroke .125u colour (255,127,0); rungs then two rails.
 Snake: tail clip .5u, head clip .75u, offI=.2u, offO=.6u, bends=4+int(.5*len/u); control pairs cps[b] for b=1..bends-2 alternate sides (even: [0]=+offI,[1]=+offO perpendicular; odd: [1]=offI,[0]=offO on the -perp side), cps[0]=ptA, cps[bends-1]=ptB; forward pass over cps[.][0] with cubic (mid(b0,b1) + .6 toward b1, mid(b1,b2) + .6 toward b1, mid(b1,b2)), line to ptB, back over cps[.][1]; fill (0,127,0), outline black 0.5.
ConnectiveGoal outer edges: width t=int(4*THICK width) (ConnectiveGoalDesign.java:159); for each player region function: path of OUTER edges of its cells; drawn width t+2 in shade(playerColour,.75) then width t player colour, round caps; cells shared between different players' regions clip the path to a triangle from the board centre through (doubled, c+2(p-c) in int pixels) the FIRST and LAST shared cell in that region's site order (one shared cell: second ray toward the region's cell furthest from the already doubled first point, extended 1.25x from it, then doubled). Only regions given by a region function (`regions.region()!=null`) are drawn. joins miter.
UltimateTTT: dots=int(.9*#cells), dim=int(sqrt), unit=|cell1.x-cell0.x|, origin = mid cell(dots/2) - 5unit + unit/2; thin (200,220,255) lines at n=1..dim-1 in three segments split at 3±.15 and 6±.15; thick (20,100,200) at n=3,6.
Connect4: u=W/(cols+1), r=int(.425u+.5), blue (0,100,200) round rect expanded int(.1u), corner u/4, white holes; then CLEARS topology vertices and edges. ignorePieceSelectionLimit=true.
Connect4 pieces: u=int((cell1.x-cell0.x)*W), r=int(.425u+.5); levels bottom-up, stop at who==0; cx=int(x*W), cy=int(y*W + 5u - level*u + pl.y); disc in player colour (no images).
Backgammon: colours light(225,182,130), dark(116,58,41), frame(140,75,45), base(185,130,85). off=v1.x-v0.x, pr=border=int(.5off). Vertices D=home-1, F=2home, C=2home+1, E=3home+2. Frame rect from C-pr-border to F+pr+border; base rects C-pr..D+pr and E-pr..F+pr. For n in 0..half-1 skipping n==home and 3home+1, counter++: triangles base width off at x=cx+(n%half)*off, height int(4.5off+.5), from top and bottom; even counter: top dark, bottom light; odd reversed.
Table: colours base(153,76,0), frame(223,178,110). unit=v1.x-v0.x, pr=int(.5u), borderX=int(.2u), gap=int(.7u). Frame rect around vertex 2home (top-left) to vertex 2home-1 (bottom-right); two base rects (x from 2home to home-1, and from 3home to 2home-1) inset by gap top and bottom; middle base rect x between home-1 and home at y=bottom-int(.65H), height int(.35*total); two frame circles diameter u*1.025 at bottom-int(.7H), bottom-int(.35H); then base circles diameter .99u at every vertex: first half at (x-pr,y-gap), second half (x-pr,y-gap/2).
HoundsAndJackals (no edges, no metadata symbols): fixed vertex indices; u=y(v1)-y(v0) screen; b=int(.9u); A,B,E,H,I = vertices 10,23,58,52,39. Outline: move(A.x-b,A.y+b), line(A.x-b,B.y), cubic (A.x-b,B.y-3u),(E.x-u,E.y-b),(E.x,E.y-b), cubic (E.x+u,E.y-b),(H.x+b,H.y-3u),(H.x+b,H.y), line(H.x+b,I.y+b), close; fill (255,240,220), edge (127,120,110) .5 butt miter. Rings rO=int(.15u), width .03u colour (190,150,100), circle box (x-rO,y-rO,2rO+1,2rO+1) at every vertex; inner ring same form with rI=rO/2 at {0,5,7,9,14,19,24,29,34,36,38,43,48,53,58}; 4 cubic connectors, same colour, width .06u round, d1=int(.333u), d2=int(1.333u), each P.x±d1, P.x±d2, Q.x±d2, Q.x±d1 at the points' own y: P9(-)..Q7(-); P38(+)..Q36(+); P5(-)..Q19(+); P34(+)..Q48(-).
Surakarta: fill corner-vertex polygon P0; all edges thin in inner colour (+border); then every second track t, colour loop[(t/2)%#tracks%6] = (0,175,0),(230,50,20),(0,100,200),(150,150,0),(150,0,150),(0,150,150), stroke thick; consecutive elems (wrapping): bump>0 draws a 270-degree arc round the nearest board corner with r=int(dist(M,corner)+.5) (start angles SW 90, NW 0, NE 270, SE 180), else straight line. The corner is chosen by the row/col of M or N, tested in order SW (row 0,col 0), NW, NE, SE; #vertex rows/cols; corners v0, v[rows*cols-cols], v[rows*cols-1], v[cols-1]. No metadata symbols, background or checkering.
 Triangular Surakarta (SurakartaDesign.java drawBoardTriangular; no released game, only lud/test): corners SW=v0, Top=last vertex, SE=v[rows-1]; same fill, edges, border. For bump>0, d=N-M: 0<d<=rows/2: ref Top, angles (210,330,300), arc start 330; else d>=rows/2: ref SW, angles (330,90,60), arc start 90; else d<-rows/2: ref SE, angles (90,210,180), arc start 210; else nothing. r=int(dist(M,ref)*sqrt3/2+.5), r2=int(dist+.5). Line M->pt(r,a1); arc box ref±r sweep 240; line pt(r,a2)->pt(r2,a3), pt(q,a)=(ref.x+int(q cos a+.5), ref.y-int(q sin a+.5)); exceptions for a1: Top uses x int(..-.5), SW uses y int(..-.5).
Spiral: vertex dots radius 2 (0,127,255) then filled Archimedean band r=a+b*theta, a=.05, b=0.8/(2*turns^2), turns=graph dim[0]; x=x0-r cos, y=y0+r sin (unit coords about vertex 0); theta -0.05 step 0.2 up to end = mean of the two middle thetas (nudge .005), smoothed cubic (control 0.3*|BC| along neighbours' chord), fill (255,240,220) outline (220,180,120) width 3; after the last step 1 more control point is taken at the unclipped theta, and the band closes with a line to r=a-0.1+b*(end+.005) at end+.005. Then a cubic from sample 0 to sample 22 with controls (P0.x+int(.25q),P0.y+int(.5q)),(P22.x,P22.y-int(.5q)), q=screen dist(v1,v2). Septa for vid=1..#v-1: t=mean(theta[vid],theta[vid+1]), line from r=a-0.1+b(t+.005) at angle t+.005 to r=a+b(t-.005) at t-.005, same colour and width 3. Every point is int-truncated by screenPosn. No metadata symbols. Thetas: ring k has `base` steps doubled after rings 1 and 2, start 2pi*k (minus half step if k<=2 or odd), two in-place smoothing passes theta_i=(t[i-1]+t[i+1])/2 for i>=2, t1-=0.5(t2-t1). base = largest n with 1+n+2n+4n+4n+... (turns-1 rings) <= #vertices (SpiralDesign.java baseNumber()).
Mancala board: indexBL=1 if store else 0; dx=|x(v[BL+1])-x(v[BL])|, R=.666dx. rows/cols from MancalaBoard else from graph bounds (cols=int(w-.5), rows=int(h+.5)+1, store=true). CircleTiling: ellipse around mean vertex position, radii half max spread + R. Non-Mancala board: round rect (arc 60) around vertex bbox padded dx/2. With store: outline of 6 arcs (end arcs ±120/rows degrees at v0 and v[rows*cols+1]; corner arcs of rows*15 degrees at BL,BR,TR,TL; TR=rows*cols, BR=cols, TL=BR+1+(rows-2)*cols). Without store: TR=rows*cols-1, BR=cols-1, TL=BR+1+(rows-2)*cols; round rect arc rows*15 (rows*10 if rows>=30). Outline arcs are appended in the order L, BL, BR, R, TR, TL with start angles 180-a, 270-c, 270, 360-a, 90-c, 90 (a=120/rows int, c=rows*15). Fill P0, stroke outer thick. Pits r=int(.45dx) at every vertex: dark=HSB value*.75, darker=*.5 of P0; pit = darker disc, dark lower half disc, dark ellipse of half-height int(.85r); ShowSitesAsHoles sites: square (darker 2r, dark int(.95r)) or oval 6r wide.

### 4.7 Graph / puzzle designs
GraphDesign: vr=clamp(.3crp,4,8); baseVertexRadius=vr*boardThickness(InnerVertices); line width=.666vr. Order: bg; unless noSunken, a shadow pass at y-1.5 (int points: Point.setLocation(double) rounds with floor(v+.5), so vertex discs and segment ends move exactly -1 px; only each path's moveTo is at -1.5; curve controls do not move) in (100,100,100) (inner orth, outer orth, diagonal dotted, connections, vertices) skipping groups whose colour alpha==0 (inner colour for inner, diagonal and connection groups; outer colour for outer; vertices always). An edge group with a ShowEdges colour uses THAT colour in the shadow pass too, not grey (GraphDesign.java:94-123,163-172); then inner orth, outer orth, diagonal (dotted), orth connections, diagonal connections (dotted), off connections (dashed); arrowheads if showEdgeDirections; vertices; symbols; puzzle region outlines; fg. Each edge group drawn only if (default flag for the style) or a ShowEdges item matches; item gives style (Hidden skips) and colour. ShowEdges defaults: type All, relation All, connection false, ThinDotted, LightGrey; match = first with type superset, relation superset, connection equal.
ShowEdges matching: the item's type and relation must each be a supersetOf the group's (All contains everything, Adjacent contains Orthogonal, else equal), so the diagonal and connection groups, which ask for type All (except inner orthogonal connections), match only items of type All. Puzzle outlines here only for deduction puzzles with showRegionOwner.
Arrowhead: s=int(width)*4, triangle (0,0),(±int(s/1.5),-s) at the head vertex, both directions per static Edge.toA/toB flags.
Sudoku: fillCells, inner, outer, box lines in outer colour thick (boundaries every sqrt(dim) columns by cell index; rows where row%lineInterval==lineInterval-1 and row%(dim-1)!=0), then dashed{6} hint-region outlines in symbol colour. Hints TopLeft. No ground images or metadata symbols; hints are re-detected at every board render; dashed stroke width thin, miter limit 5.
Kakuro: cells not in constraint variables filled black with a diagonal (vertices 1-3), others P0; inner, outer. Invalid cells also stroke their outline plus the diagonal in the inner colour, thin; outer colour is null, so no outer edges unless metadata sets one. Hints white Arial bold crp (int(crp/1.5) from the first value>9 on, for all later hints too), base point centred text (x-w/2, y+h/4) plus: W hints at (-1.5crp,-.3crp), N hints (-.5crp,-1.5crp).
Futoshiki: GraphDesign with no default edges; each vertex a square outline side int(1.2crp) (outer colour, thick, round); hints at the edge whose centroid is nearest the pair midpoint (first strictly smallest): "<" W, ">" E at (x-w/2,y+h/3); "^" N at (x-w/2,y+h/2); S = "^" with negative font size at (x+w/2,y-h/2). Direction for pair A,B (unit coords): |dx|<|dy| ? (A.y<B.y ? N : S) : (A.x<B.x ? W : E). Only the 4-argument drawVertices is overridden, so unless noSunken the shadow pass still draws grey (100) discs of baseVertexRadius under the squares.
Hashi: only vertices, radius 0.5*W*cr.
Puzzle hints (PuzzleDesign): location: single site itself; else top-left site (x<=bestX && y>=bestY, or x<bestX), direction W if first two indices consecutive else N. Types: TopLeft Arial bold int(crp/1.5) at (x-int(crp/1.3), y-h/4); NextTo bold crp at 2crp up (N) or left (W); Default centred baseline y+h/4. Black.
Hint facts (PuzzleDesign.java:118-330): hints exist only for deduction puzzles whose first phase plays constraints; order cells, vertices, edges; region outlines come only from cell hints. For the Puzzle style detectHints runs in the HINTS plane, after the board image is made, so region outlines are missing from the first cached board image.
Java bug: `hintDirections` gets one entry per CELL of a region for BetweenVertices (two per pair), one per improvement of the best cell otherwise, and none for single-site regions, yet it is read by hint index (:365, FutoshikiDesign.java:68-83), so Java can show the wrong direction. Suggested instead: compute the direction per hint and record the difference.
Puzzle values (PuzzleComponents): font Arial bold int(.75*pl.h/#rows+.5); black if set by start rules else (139,0,0); centred (x-w/2, y+h/3), unless metadata pieceNameReplacement(P1,"<value>") gives an image. Image: size int(crp*2*pieceScale*containerScale), centred, owner P1, lookup pieceNameReplacement(ctx,1,"<value>",container 0,state 0,value 0).
Candidates: base=int(sqrt(max(9,range))), grid offsets ((col-.5(base-1))*.6u), u=cr*pl.h, value image size int(crp/base*1.5). Text: Arial PLAIN int(.25*int(.75*pl.h/max(9,range)+.5)+.5), rows go down. A candidate shows only if the variable is unresolved, its move is legal and its container-state bit is set; positions always come from cells().get(site) even for vertex or edge puzzles.
PenAndPaperComponents: filled cells OR pieces on cells then vertices; occupied edges black width thick+4 round then owner colour width thick; "X" on resolved empty edges; vertex discs radius baseVertexRadius in owner colour, else metadata InnerVertices colour, else grey. Edges are found through va.orthogonal() of every vertex (PenAndPaperComponents.java:75,101), so each is drawn twice and curved edges are drawn straight. "X" uses the puzzle big font and whatever colour was set last. Vertex discs cover pieces on vertices.

## 5. Pieces on the board (VC/container/aspects/components/ContainerComponents.java:66-230)
elements = drawnGraphElements (cells, edges, vertices) reordered (VC/../util/GraphUtil.java:355): stacking games: stable sort by y ascending then REVERSE the whole list (equal y end up reversed); else if vertex layers>1 sort by layer.
metadata replaceComponentsWithFilledCells: only fill cells with whoCell!=0 in player colour, no pieces. It always reads container 0's state and the board topology (:270-300), even when called for a hand (then with the hand's screenPosn).
```
for element: for level in 0..sizeStack:
  what, state, value
  what==0 => hidden piece: skip if game has large pieces, else use components[0] with role=who
  die: local STATE (the face index) replaced by context.diceSiteState[site] if present (-99 = absent)   // ContainerComponents.java:130
  count=cs.count; if count hidden to mover: -1; if site hidden: 0
  transparency 0.5 if selected
  size = max(2, int(crp*2*pieceScale * style.scale(container,state,value)))     // line 154
  off = stackOffset (6)
  pos = screenPosn(centroid); pos.x = int(pos.x + off.x - size/2); pos.y likewise   // size/2 integer
  large piece in board container: pos -= origin[state]
  if tile on board and not hidden: fill covered cells (polygon) with metadata Fill colour else player colour; Edge colour stroke size/10+1 clipped round (no metadata edge colour: no edge)
  drawComponent(image(size), rotation), then count text
```
While dragging/animating, the moving level is omitted (count>1 just decrements). Drag levels: StackVisuals.getLevelMinAndMax = legal moves from that site with levelMin==level and levelMax>=level: common levelMax else level (VC/../util/StackVisuals.java:182).
Large piece cells = component.locs(site,state) else {site}.

## 6. Stacks (VC/../util/StackVisuals.java:29-180)
PieceStackType ordinals: Default0, Ground1, GroundDynamic2, Reverse3, Fan4, FanAlternating5, None6, Backgammon7, Count8, DefaultAndCount9, CountColoured10, Ring11, TowardsCenter12.
Lookup (MG/Graphics.java:1307): first StackType item matching role (container owner), name (with or without number), container index, sites, element type, state, value. Scale (0..100, default 1.0), Limit (1..10, default 5), Type (default Default); invalid values are skipped.
`crp2=int(crp*Scale)`, `off=int(0.4*crp2)`, limit=int(Limit). First matching branch:

| type/case | offset (px) |
|---|---|
| GroundDynamic, size==2 | level0 x=+crp2/2, level1 x=-crp2/2 |
| GroundDynamic size>2, and Ground (always) | level 0:(+h,+h) 1:(-h,+h) 2:(+h,-h) 3:(-h,-h), h=crp2/2; level>=4: 0. GroundDynamic with size 1: offset 0; the square needs size>2 (StackVisuals.java:40-54). Ground uses it at every size |
| None, Count, CountColoured | 0 |
| Fan | x=level*off |
| TowardsCenter | p = centroid of element[containerSite]; dx=cx-p.x, dy=cy-p.y of container centre; a=atan(|dx|/|dy|); x=sin a*off*4.8*level, y=cos a*off*4.8*level; dx<0: x=-x; dy>0: y=-y. A site exactly at the centre gives atan(0/0)=NaN, which casts to pixel 0 (drawn at the left/top edge) for every level, 0 included; suggested instead: offset 0. Used by El Mundo and Tablas Astronomias |
| FanAlternating | even: x=level*(off/2)+off/2; odd: x=(level+1)*-(off/2)+off/2 |
| Ring | r = crp2 (Cell: int(cellRadius(cell)*pl.w), which ignores Scale); n=stackSize or 1; (0.7r cos 2pi*level/n, 0.7r sin) |
| Backgammon | line=level%limit, rep=level/limit; if site<numSites/2: y=-line*off*4.8 - rep*off else y=+line*off*4.8 - rep*off |
| container is a hand (any remaining type) | x=y=level*off/30 (integer) |
| Default, Reverse, DefaultAndCount | y=-level*off |
Reverse has no distinct offset here.

## 7. Count and value text
### 7.1 Counts (PL/PlayerApp.java:189-285)
Skip if the component at the site is a domino. Called once per drawn LEVEL, so a stack draws the same text several times at the level positions.
```
if count<0: draw "?"            // not exclusive: the chain below still runs
if count>1: draw count
else if type==Count && sizeStack>1: draw sizeStack
else if type==DefaultAndCount && sizeStack>1: draw sizeStack
else if type==CountColoured && sizeStack>1: per player counts over levels<32 with what!=0 (players 0..15), one line each in player order
```
Font Arial PLAIN min(size/3,20). Hand containers (index>0): black "x"+n at x=drawX+size/2-w/2, y=drawY+size+(h/2)*1.5. Board: player component secondary colour, outlined, centred on the image centre, line i of t at y + (i-1)*h - (t-1)*h/2.
### 7.2 Value / local state on pieces (VC/component/custom/PieceStyle.java:135)
ShowPiece Value/State items (lookup by role+piece only): defaults location CornerLeft, offsetImage false, outline false, scale 1 (0..100), offsets 0 (-1..1). Without an item location=None (nothing). s=int(gs*scale) (gs = canvas size), ox=int(offX*s); skip if value<0 (0 IS drawn).
- CornerLeft: bold s/4, component secondary colour. outlined: centre (int(s*.1+w/2)+ox, int(h/2)+oy); else drawString (int(gs*.1)+ox, int(h)+oy).
- CornerRight: outlined centre (int(s*.9-w/2)+ox, int(h/2)+oy); non-outlined same as CornerLeft (draws left; bug).
- Top: outlined (int(s*.5)+ox, int(h/1.5)+oy); else (int(gs*.5-w/2-1)+ox, int(h)+oy).
- Middle: bold s/2; outlined (s*.5,s*.5); else (int(gs*.5-w/2-1)+ox, int(gs*.5+h/3-1)+oy).
State drawn first, then value.
When offsetImage (showValue or showState present with it), image y += int(gs*.15).

## 8. Component images
### 8.1 Name -> SVG (CM/graphics/ImageUtil.java:23; CM/main/FileHandling.java:327-405)
getImageFullPath(name), lowercased:
1. first svg in the list whose basename.lower == name;
2. files in the working directory named name / name.svg (desktop quirk);
3. if name in {marker, ball, seed, ring, chocolate, null}: return the keyword (procedural);
4. longest basename (part before first ".") that is a SUBSTRING of name (first wins ties);
5. null -> draw the name as text.
Consequence, checked by running the Java: letters/a..z (I.svg) and numbers/0..9 are one-character basenames, so step 4 succeeds for ANY name containing an ASCII letter or digit. An unknown name such as "Zorp" draws a letter glyph: with the sorted jar list, the first of I,a,b,c,..,z that occurs in the name (letters before numbers). Text is drawn only for names with no letter or digit, e.g. "?" or kanji. A basename also wins inside longer words ("GoldGeneral" -> stratego/general.svg). Names given by metadata Rename are not digit-stripped ("Kints" dice).
In an IDE run (class directory, not jar) the list has file-system order, not sorted (FileHandling.java:346), so ties can differ there. Use the sorted order.
List order: jar = Collections.sort of full paths (ASCII, so "Janggi/..." sorts before "animals/..."). Only duplicate basename: flag.svg (fairyChess before stratego). ALL directories match, including toolButtons and faces.
Directories (count): Janggi18{traditional,western}, animals72, army126{P1,P2,Fantasy,Terrain,Units,Resources,Buildings,Misc}, bugs3, cards10(card-jack/king/queen/joker/joker-old/suit-*, cardBack), checkers6{plain,isometric}, chess24{plain,microsoft,pragmata,symbola}, faces7, fairyChess24, hands15, hieroglyphs17, letters26 (I.svg uppercase, so matched case-insensitively), mahjong44, misc56, numbers10 (0..9), ploy8, salta15, shapes23 (triangle hex discDouble square-alt1 rectangle starOutline discFlat thinCross disc discStick square line star pyramid none diamond octagon hexE discDoubleStick rectangleVertical cross pentagon minus), shogi31{traditional,study,shogi_blank}, stratego12, tafl4, toolButtons18, war8, xiangqi42{traditional,western,extended}. Enumerate Common/res/img/svg for exact file names (619 total).
There is no suffix-digit or player-number file: digits are stripped from the component name before lookup.

### 8.2 Component names
Game.java ~2545-2567: after equipment creation, name := name+ownerIndex for every component whose role is Neutral ("0") or a player 1..16, except names containing "Domino" or "Die"; in 1-player games only Neutral ones. Unnamed components take the class name + owner index (Equipment.java:446), except `Each` copies, which take the class name alone (:427-436); the owner index of the first sentence is then added on top. `nameWithoutNumber` = trailing digits stripped from the constructor name (not stripped if all digits) (CM/main/StringRoutines.java:747), set in Piece.java:65 and Tile.java:134 only, so images are found by it. Die: nameWithoutNumber set by DieStyle from face count: 6,10,12 "square"; 4 "rectangle"; 2 "paddle"; else "triangle". Card never sets nameWithoutNumber and CardStyle is an empty PieceStyle subclass; `(deck` appears only in lud/wip (War, Belote), so cards need no drawing for the released games.
Metadata piece name matching: null, or equals full name, or equals name without trailing digits.

### 8.3 genericMetadataChecks + render (VC/component/BaseComponentStyle.java:86-400)
Order: name=nameWithoutNumber; scale=pieceScale; name += pieceNameExtension ("" default); pieceNameReplacement replaces name; addStateToName appends state; colours from pieceColour Fill/Edge/Secondary (edge default black; fill null then filled below; secondary is NOT reset between renders); rotation; showValue/showState (state cleared for dice); if not a die and user family pref "Abstract" (or no pref and pieceFamilies contains "Abstract"): name="marker"; else family = pref or pieceFamilies[0], and if family not in {Defined, Themed, Basic, Abstract, ""}: name+="_"+family.
fill default = player colour of component owner (owner>players -> index 17). secondary default = contrast-favour-dark(fill).
Canvas side = int(size*scale()). degrees = rotation*(360/max(1,maximalRotationStates)) + metadata pieceRotate.
Hidden bits: 0 site,1 what,2 who,3 state,4 value,5 count,6 rotation. site -> 0x0 canvas; state -> state=-1; value -> -1; what -> image = metadata pieceHiddenImage path else none with name "?"; who -> fill=edge=(128,128,128). Player>16 means hidden from anyone; who==0 returns no hidden bits.
`Color` args may be null in Graphics2D.setColor: that keeps the previous colour. Images are cached per (container, component, owner, state, value, hidden, rotation, size); getImageSVG(state) falls back to index 0.

### 8.4 Scale quirk
`scale()` = max(scaleX, scaleY, maxBackgroundScale, maxForegroundScale) (:389-397), the last two starting at 1.0 and only growing. So scale() >= 1 always: size = crp*2*pieceScale*scale(). The metadata piece scale (default (0.9,0.9), MG/Graphics.java:803; `scale` wins over scaleX/scaleY if |scale-1|>eps) is applied INSIDE the style as sx=int(size*scaleX); only scales >1 enlarge the canvas.
getBackground (:285) sets maxForegroundScale=max(bgX,bgY,maxBackgroundScale) (maxBackgroundScale never changes); foreground (:336) takes max with maxForegroundScale.
The SVG canvas gs=int(size*scale()) is then rasterised into size x size (PL/utils/GraphicsCache.java getComponentBufferedImage), i.e. the content shrinks by 1/scale(). For piece scale s>1 this cancels out: the piece is size px wide. For a background or foreground scale b>1 it does not: maxForegroundScale persists on the style after the first render, so from then on size=2crp*pieceScale*b while images are laid out in `size` and rasterised from size*b, so they sit up-left of centre and shrink, whereas text is centred on the canvas. (Batik's scaling of these documents, which have width/height but no viewBox, was confirmed by running SVGUtil: a 200px canvas rasterised to 100px halves its content.) Suggested instead: background and foreground centred on the piece at b times its size.
Piece background/foreground (all matching items): tile=int(dim*s), o=(dim-tile)/2, rect x=int(o+o*offsetX) (y alike), rotation; fill default player colour, edge black; text: Arial bold int(dim*max(scaleX,scaleY)), main colour, centred on canvas. In background: image then text.

### 8.5 PieceStyle (PieceStyle.java:43-130)
sx=int(size*scaleX), sy=int(size*scaleY), gs=int(size*scale()). background; then
- procedural keyword: px=max(0,(size-sx)/2), py=max(0,(size-sx)/2) (uses sx twice); only if sx>1: ball/seed radius sx/2; marker radius sx/2; ring size sx; chocolate(sx, 4 segments); "null" nothing.
- svg: o=(size-sx)/2 if sx<size else 0 (both axes); rect(o, o(+int(gs*.15) if offset image), sx, sy), edge, fill, rotation.
- no image: text name, Arial bold int(gs*.7), fill colour, centred outlined.
Then foreground(size), state text, value text.
Procedural (CM/graphics/ImageProcessing.java:181-300):
- ball: radial gradient centre (x+2r/3, y+2r/3) radius 2r stops 0 white,.25 base,.4 base,1 black; second radial centre (x+r,y+r) radius 2r stops 0 clear,.35 clear,1 black; disc diameter 2r.
- marker: base disc; rim gradient {0 clear,.9 clear,1 (r/2,g/2,b/2,127)} applied at centre and at centre-(r/16); highlight ring stops .85 alpha0, .9 white a150, .95 a0 on ellipse size 1.666r.
- ring: rr=int(.425s), o=(s-2rr)/2, circle diameter 2rr-1 stroke black .15s then base .075s.
- chocolate: o=int(.125s), i=int(.2s); base square; bevel polygon (o,s-1-o),(o,o),(s-1-o,o) and matching inner points in (255,230,200,100); other half (o,s-1-o),(s-1-o,s-1-o),(s-1-o,o)+inner in (50,40,20,100).

### 8.6 Other component styles
ExtendedShogi: image "shogi_blank" via PieceStyle, rotate, then first ShogiType whose english name or kanji equals the name exactly, or whose romaji or enum name equals it ignoring case (ExtendedShogiStyle.java:47-53); no match: blank piece; black Arial PLAIN size/4, kanji stacked: 1 char at (cx-w/2, cy+h/2); 2 at cy, cy+h; 3 at cy-h/4, cy+h/2, cy+1.3h. Table: VC/component/custom/types/ShogiType.java, about 300 entries (enum name, kanji, romaji, english); used by Taikyoku, Tai, Tenjiku Shogi and the Seireigi games.
ExtendedXiangqi: base "disc"; XiangqiType match; 1 char Arial size/2 at cy+h/3; 2 chars size/3 at cy, cy+h/1.5; unmatched: draw named image again at int(size/1.5). Types (kanji): King 周, WhiteGeneral 秦, RedGeneral 楚, Orange 韓, Blue 齊, Green 魏, BlackGeneral 趙, Purple 燕, DeputyGeneral 偏, Officer 裨, Diplomat 行人, Catapult 砲, Archer 弓, Crossbow 弩, Knife 刀, Broadsword 劍, Knight 騎, Fire 火, Flag 旗, Ocean 海, Mountain 山, City 城, Chariot 車, Horse 馬, Elephant 象, Guard 仕, General 帅, Soldier 卒.
Die (DieStyle.java:50-200): PieceStyle image then pips of faces[state] at canvas centre, unless metadata pieceForeground exists. If value<=6 and not noDicePips: black ovals size p=int(size*f), d=int(size*sp/2 - p); (sp,f): square (.8,.15), triangle (.4,.1, centre shifted y+.15size), rectangle (.4,.1). Offsets: 1 centre; 2 (+d,+d),(-d,-d) ; 3 = 2+centre; 4 adds (-d,+d),(+d,-d); 5 = 4+centre; 6 = 4+(0,±d); each at pos-p/2. Otherwise text Arial bold size/3 at (cx-w/2, cy+h/2) (triangle h/1.5). Dice greying: in a dice hand, if mover==prev, previous die value 0 and useDie moves exist, alpha 0.2 (PL/utils/GraphicsCache.java getDiceImage; an ActionUpdateDice shared by all moves may replace the previous value, but its site test adds sitesFrom twice, so it almost never applies).
NativeAmericanDice (extends Die, does not call super; NativeAmericanDiceStyle.java): x0=0, T=s/5, w=s-s/7, h=s-s/3-s/5, B=T+h, M=T+h/2, all int with left-to-right int division ("w/3*2" = (w/3)*2). Black 1px outline rect(0,T,w,h), not filled, then lines for the type and local state. Name (from metadata Rename) must equal the quoted name, or the enum name ignoring case (Patol1, Patol2, Notched, SetDilth, Nebakuthana1-4, Kints1-4, Kolica1-4); no match: rect only. State 1 unless noted, the other state is blank:
 PatolDice: (w/2,T)-(0,B), (w,T)-(w/2,B). Dice2: those two plus (0,T)-(w,B).
 NotchedDice: ticks at x=w/5*k: k=1,2,3 from T to T+h/5; k=3,4 from B to B-h/5.
 SetDilthDice, Kolica3, Kolica4: (w/2,T)-(w/3,B), (w/2+w/6,T)-(w/2,B).
 NebakuthanaDice1 (red), Kolica1 (state 0, black): 4 triangle outlines (w/10,T),(w/5+w/10,T),(w/5,T+h/5) and its mirror x->w-x, and both again from B upward (B,B,B-h/5).
 NebakuthanaDice2 (red), Kolica2 (state 0, black): (0,M)-(w,M), (w/3,T)-(w/3*2,B), (w/3,B)-(w/3*2,T).
 NebakuthanaDice3 (red): dot at (w/2,M), diamond (w/2,T+h/10),(w/3,M),(w/2,B-h/10),(w/3*2,M).
 NebakuthanaDice4: state 0 black: ticks x=w/8,w/8*2 T to T+h/5, line x=w/2 T to B, ticks x=w/8*6,w/8*7 B to B-h/5; state 1 (0,255,0): 8 rays from (w/2,M) to x in {w/4,w/2,w/2+w/4}, y in {T,M,B}.
 KintsDice1: (0,T)-(w/6,B),(w/3,T)-(w/6,B),(w/3,T)-(w/2,B),(w/3*2,T)-(w/2,B),(w/3*2,T)-(w/6*5,B),(w,T)-(w/6*5,B). KintsDice2: vertical lines at w/2±w/6, w/2±w/3.
 KintsDice3: (0,B)-(w/6,T),(w/3,B)-(w/6,T),(w,T)-(w-w/6,B),(w-w/3,T)-(w-w/6,B). KintsDice4: (w/3,T)-(w/3*2,B),(w/3,B)-(w/3*2,T).
Tile (TileStyle.java:40): scale() always 1. site hidden -> blank. Everything is rotated by the piece rotation (degrees) about (size/2,size/2). Regular polygon with numSides, vertices*size, fill (metadata or player colour, black if owner>players), edge stroke size/10+1 clipped (only when `secondary`, which the cache sets for containerId>0 tiles; on the board the cells were already filled, see 5). Then foreground; terminus: stroke int(.33size) butt miter; numTerminus defaults to 1 (Tile.java:131; `slots:` without slotsPerSide leaves it null and throws, no released game does); only drawn if paths exist, 4 sides only (red is set but always replaced): sp=size/(terminus+1); side points 0:(sp(t+1),0) 1:(size,..) 2:(..,size) 3:(0,..); cubic with controls a+int(.666*(size/2-a)), colour = path's player colour. Hidden what: "?" Arial bold size black at (w/2-rw/2, h/2+rh/3). No svg icon.
LargePiece (LargePieceStyle.java): temporary square board of side (maxStepsForward+1)*2+1 (3 sides TriangleOnTri, 4 RectangleOnSquare, 6 HexagonOnHex), locs from site n/2+1 with state; dif=(board.cr/tmp.cr)*zoom; size=int(board pl.w*dif); cell coords relative to first cell * size (the first cell itself keeps its raw unit coords, about .5, a sub-pixel quirk); imageX=int(min(0,..)), extents to max(x+imageSize); canvas (width+|imageX|, height+|imageY|); offsets = bbox centre; origin=(-imageX, canvasH+imageY-imageSize). Each cell at x=int(cx)-imageX, y=canvasH-(int(cy)-imageY)-imageSize: the Tile image for one cell is built as an SVG string, re-read by the path reader (section 9) and drawn into (x,y,size+4,size+4) with fill AND edge = the piece fill colour (LargePieceStyle.java:186-198). square.svg is opened but never used. The reader ignores transforms, strokes and clips, so the piece rotation and the edge colour have no effect here, and any foreground art or path lines come out as solid fill colour. On the board (secondary=false) the tile image has no polygon, so only foreground art and paths appear on top of the cells filled in section 5. In a non-board container the image is scaled to 0.9*imageSize/max(dim); board-style containers>0 render at crp*2.
Domino (extends LargePiece): stroke size/5 black rect inset half stroke, divider across the longer axis; values (state<2 ? [v1,v2] : [v2,v1]); pip centres at min+size and max-size, pips with size*2 (max 9: dice layout, 7 adds centre, 8 = 6+(±d,0), 9 = 8+centre), else text Arial bold size/2; hidden what "?" bold size.
Mancala seeds (MancalaComponents, replaces normal pieces): unit=dist(v[BL],v[BL+1]); per vertex count (stack size if stacking). Rings radius crp, width int(cr*W/10), owner colour: showPlayerHoles (state.value(p)==site), holesUseLocalState (state==p), showPits (map0.to(p)==site). seedR=max(int(scale),int(.19*unit*scale)) (scale 0 -> 1); colour metadata playerColour(who) else (255,255,230). Offsets (x,y up) by group=min(count,5): 1 (0,0); 2 (-1,0),(1,0); 3 (-1,-.8),(1,-.8),(0,1); 4 (±1,±1) order (-1,-1),(1,-1),(-1,1),(1,1); 5 = 4+(0,0). Ball at (cx+int(ox*R+.5)-R+1, cy-int(oy*R+.5)-R+1) radius R. Stacking games draw one ball per level up to 5 (non-"Seed" names: index min(4,level) for every level). count>5: number Arial bold int(.45cr*W) at (cx-int(.5w+.5), cy+int(.4h+.5)), drawn black at y-1, shade×1.5 at y+1, shade×.75.

## 9. SVG reader (CM/graphics/svg/SVGtoImage.java)
Only `d=` of `<path` elements is used; other shapes, transforms, styles, fills ignored (30 of the 619 files contain circle/rect/etc. that never show). Commands a c h l m q s t v z any case (lowercase relative). Numbers containing 'e' become "0"; a second "." splits a number; extra arguments repeat the last command (M repeats as M). parse (:286) bounds checks `s>=len-N` with N: m,l,t 2; h,v 1; q,s 4; c 6; a 7: a final command whose arguments are the last tokens can be rejected, silently ending that path (earlier ops kept). A final z (last token of a path) returns BEFORE its ClosePath op is added (:404-410), so the last subpath of every <path> is never closed and never reaches the fill pass. Checked by running the Java: files whose paths each have a single subpath get NO fill colour at all, only the edge colour. That is 46 files, among them misc/dot, misc/heptagon, misc/crown, shapes/line, shapes/thinCross, most letters, numbers 1 2 3 5 7, card suits, Janggi/traditional Po and Sa. In disc, square, pawn etc. the filled part is the first subpath (the silhouette) and the last one is left to the edge pass. Truncated paths in bundled files: card-joker-old, minotaur, button-dots-c.
findBounds (:663): init ±1e6; only endpoints count (no control points); arcs add x±rx, y±ry and set current x to x+rx; ClosePath keeps the current point (render returns to the subpath start), so a relative m after z is offset differently here than when drawn.
render (:796): x0=bx-1, x1=bx+bw+1, sx=x1-x0 (same y); scale = target/max(sx,sy) per axis (targetW and targetH); x0-=max(sy-sx,0)/2; y0-=max(sx-sy,0)/2; then x0-=tx/scaleX, y0-=ty/scaleY (target origin); rotate about (tx+maxDim/2, ty+maxDim/2); pixel=(v-x0)*scale. Fill pass (if fill) then border pass (if border).
Fill pass: at each MoveTo, if the accumulated raw points are clockwise (MathRoutines.isClockwise; raw values, relative ones unconverted) close+fill; reset. Every ClosePath fills and resets. Border pass: the whole path list is FILLED (not stroked) with the edge colour (nonzero winding), so outlines are drawn as ring shapes in the SVG. One list per <path>.
Smooth cubic draws a quad using the reflected point only (ignores given x2); smooth quad reads pts[1] of a 1-point op (would throw); reflection = 2*cur - prevControl. Arcs append a full ellipse with a wrongly transformed centre (:893-930). No bundled file uses a or t, so both branches matter only for user SVGs.

## 10. Colours
Contrast (MG/util/colour/ColourRoutines.java:80-110): favour light: y=(299r+587g+114b)/1000; y>=128 black else white (null white). favour dark: y=r+g+b/3 (only b divided); >=128 black else white (null black).
Named colours: White 255; Black 0; Grey 150; LightGrey 200; VeryLightGrey 230; DarkGrey 100; VeryDarkGrey 50; Dark 30; Red 255,0,0; Green 0,200,0; Blue 0,127,255; Yellow 255,245,0; Pink 255,0,255; Cyan 0,255,255; Brown 139,69,19; DarkBrown 101,67,33; VeryDarkBrown 50,33,16; Purple 127,0,127; Magenta 255,0,255; Turquoise 0,127,127; Orange 255,127,0; LightOrange 255,191,0; LightRed 255,127,127; DarkRed 127,0,0; Burgundy 63,0,0; LightGreen 127,255,127; DarkGreen 0,127,0; LightBlue 127,191,255; VeryLightBlue 205,234,237; DarkBlue 0,0,127; IceBlue 183,226,228; Gold 212,175,55; Silver 192; Bronze 205,127,50; GunMetal 44,53,57; HumanLight 204,182,140; HumanDark 108,86,60; Cream 255,255,230; DeepPurple 127,0,127; PinkFloyd 255,75,150; BlackSabbath 0,0,32; KingCrimson 220,20,60; TangerineDream 242,133,0; BabyBlue 127,191,255; LightTan 250,200,100; Hidden rgba 0,0,0,0. String forms: "#hex", "RGB(..)", "RGBA(..)", name (exact case, alpha dropped); unknown or unparsable -> white, including any space after a comma, because Integer.valueOf fails; null or empty -> null.
Player defaults (VC/../util/SettingsColour.java:20), index: 0 (250,250,250), 1 (250,250,250), 2 (50,50,50), 3 (190,0,0), 4 (0,190,0), 5 (0,0,190), 6 (190,0,190), 7 (0,190,190), 8 (255,153,0), 9 (255,255,153), 10 (153,204,255), 11 (255,153,204), 12 (204,153,255), 13 (255,204,153), 14 (153,204,0), 15 (255,204,0), 16 (255,102,0), 17 shared (250,250,250). pid>players -> 17. Per game (PL/PlayerApp.java ~500-515): reset, then for pid 0..n+1 metadata playerColour; when pid>n it is replaced by 17 (modifies the loop variable).
Other constants: MAX_PLAYERS 16, MAX_STACK_HEIGHT 32, MIN_IMAGE_SIZE 2.

## 11. Metadata lookup (MG/Graphics.java)
Items scanned in file order; FIRST match unless noted. Role condition: null or realOwner(role)==owner; state/value/container: null or equal; piece name: null, full name, or digits-stripped name.
| setting | target / notes | default |
|---|---|---|
| componentStyle | role+piece | none |
| pieceScale | role,piece,container,state,value | (0.9,0.9) |
| pieceColour | per Fill/Edge/Secondary; first matching item returns its field even if null | null |
| pieceFamilies | list | none |
| pieceRotate | first valid | 0 |
| pieceNameExtension / Replacement | | "" / null |
| addStateToName | role,piece,container,state,value | false |
| displayPieceValue/State | role,piece; invalid items skipped | location None |
| pieceBackground/Foreground | ALL matches | |
| pieceHiddenImage | | none |
| stack Scale/Limit/Type | see 6 | 1.0/5/Default |
| boardStyle, replaceComponentsWithFilledCells | first BoardStyle item | |
| boardBackground/Foreground | ALL | |
| boardColour | per BoardGraphicsType | null |
| checkeredBoard / boardThickness / boardCurvature | thickness 0..100 | false / 1.0 / 0.333 |
| boardPlacement / handPlacement, handVertical | offsets+scale | 0,0,1; not vertical |
| drawSymbol | ALL ShowSymbol; sites else region (regions named so, role matching) else region function; indices bounds-checked; siteType default board.defaultSite; bad rotation skipped | |
| drawLines | ALL ShowLine; vertices must exist; curve null or 4 numbers; defaults siteType Vertex, style Thick, scale 1, Spline | |
| regionsToFill | one list per matched RegionColour; scale 1; types default board.defaultSite | |
| showRegionOwner, boardHidden, noAnimation, noSunken, noDicePips | booleans, true when the item has no argument | false |
| drawEdge | see 4.7 | |
| showPits, showPlayerHoles, holesUseLocalState, sitesAsSpecialHoles+shape(Square/Oval), showSiteIndex(type default Cell, add 0), showCost, showEdgeDirections, straightRingLines, showPossibleMoves | | false/none |
| showCurvedEdges, showStraightEdges | | true |
| hintLocationType (Default, BetweenVertices), drawHintType (Default, TopLeft, NextTo, None) | | null |
| playerColour(i), playerName(i) | first for role | |
| scoreDisplayInfo (Always/Never/AtEnd, suffix, replacement), adversarialPuzzle, suitRanking, cellShape, boardShape | | Always |
needRedraw: true if any region/symbol item, or any equipment region, is non-static; then ALL cached images are cleared after every move. Role compare is `new Id(null, role).eval(context)`, so Mover and Next follow the current state. Not range-checked (unlike the board versions): pieceBackground/Foreground offsets, ShowSymbol offsets and scales.

## 12. Input (controllers/BaseController.java, controllers/container/PyramidalController.java)
- First: pixel-alpha hit test on drawn images (highest level wins); accepted if it is one of the legal locations.
- Else nearest legal location: position = element centroid + (off.x/pl.w, -off.y/pl.h). Edge sites: distance to the drawn segment + crp/4. Accept the smallest dist < 1000 and < limit, where limit = 0.9*crp, or max(pl.w,pl.h) if the style ignores the selection limit (Connect4). Strict `<`, so ties go to the earlier one.
- Containers tried in index order; first hit wins (util/LocationUtil.java). Legal from = set of from-locations; to = to-locations of moves from the selected one.
- Pyramidal: after picking cell c, gather cells with same centroid (±.001); for the first legal Add move whose decision from==to is one of them, use that cell.

## 13. Not determined / not transcribed
ShogiType table (see 8.6); exact arc handling in the SVG reader (unused by bundled art); exhibition-only layout variants; font metrics (Java Arial string bounds affect every text position and cannot be reproduced from source).
