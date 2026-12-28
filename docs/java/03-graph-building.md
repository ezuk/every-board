# 03 Board graph building (Ludii 8ba67089)

Path prefixes: `G/` = Core/src/game/util/graph/, `F/` = Core/src/game/functions/graph/, `M/` = Common/src/main/math/.
Not covered here: Trajectories/Steps/Radials construction, and Topology post-processing (rows, columns, distances).

**How this was checked.** A compact re-implementation of these formulas (`../v03/n/N.java`, about 200 lines) was compared with the Java jar on about 1,040 cases (board expression x site type; `../v03/D.java`, `D2.java`): every coordinate, tangent, id, list order, left/right, pivot, property bit, label, basis and shape was bit-identical, apart from cases where Java itself throws (noted below). It covers every generator and operator here except mesh, plus all of §8. `../v03/s0..s7.txt` hold the final board graph of all 1,296 games (coordinates x1e4 rounded, StrictMath sin/cos), usable as golden data.

## 0. Pipeline
`Board.init` (Core/src/game/equipment/container/board/Board.java:181-196), with siteType = board `use:` (default Cell):
```
graph = graphFunction.eval(null, siteType)
graph.measure(boardless)      // Graph.java:1998 IGNORES the flag: always MeasureGraph.measure(g,false)
graph.trajectories().create(graph); graph.setDim(fn.dim()); topology.setGraph(graph)
```
`createTopology` (Board.java:200-300) copies in graph id order: vertices (x,y,z, properties, row/col/layer/label), pivot links, edges (vA,vB orientation kept; tangents), cells (centroid, then face vertex order and edge order). `vertex.edges` are appended in **edge-id order** (Board.java:259-261), NOT the graph's angle order; `vertex.cells`/`edge.cells` in face-id order (:275-290). No normalisation or reordering happens here: coordinates are raw graph units. `Graph.normalise` is only used by a view style.

Operators have `preprocess` + `precomputedGraph` caching, but no board code calls `preprocess` on the board graph function (I grepped game/equipment), so every board is built by plain `eval`.

`eval` returns a MUTABLE graph; operators modify their child's result in place. The `(graph ...)` ludeme's eval returns itself (Graph.java eval: `return this`). Polygons stored in operators/generators are **inflated in place on every eval** (matters only if the same node is evaluated twice, e.g. under `layers`).

`graph.dim()` (Board.java:190) is `dim()` of the OUTERMOST graph function only: null for every operator, poly/sides shapes, Repeat, Concentric and Mancala. Only read by toEnglish and a spiral view style, never by play.

**Boardless** (Boardless.java:52-55), siteType Cell: Square -> RectangleOnSquare(dim or 41, columns null) so graph shape **Square**; Hexagonal -> HexagonOnHex(dim or 21); Triangular -> TriangleOnTri(dim or 41) (Constants.java:130-133).

## 1. Data model and primitives

Element: `id`, `pt` (f64 x,y,z), `basis?`, `shape?` (null until set), properties (u64), situation(RCL row/col/layer default -1, label "").
- Vertex: `edges` (sorted by angle), `faces` (creation order unless sorted), `pivot?`.
- Edge: vertexA, vertexB, left?, right?, tangentA?, tangentB?; `curved` = both tangents; pt = (a+b)*0.5 (all 3 coords), recomputed on setVertexA/B.
- Face: vertices[], edges[] (edge i joins v[i], v[i+1]); pt = arithmetic mean of vertex pts (sum in vertex order, then divide); recomputed after each vertex appended (G/Face.java).
- `Edge.pivot()` = vertexA.pivot, else vertexB.pivot (Edge.java:187); `Face.pivot()` = first non-null vertex pivot in face vertex order (Face.java:97).
- Graph: lists V,E,F; graph-level `basis`/`shape` fields, separate from the elements' (null on `new Graph()` until set).

Constants: tolerance = 0.001, unit = 1.0 (F/BaseGraphFunction.java).

### 1.1 Lookup
- `coincident(p, tol)`: **L1** distance |dx|+|dy|+|dz| < tol (G/Vertex.java).
- `findVertex`: first vertex in list order within 0.001. The (x,y) and Point2D forms search with z=0.
- `findEdge(a,b)`: first edge with endpoints {a,b} either way.
- `findFace(ids)`: `Face.matches`: same length; start at first position of ids[0]; match forwards, else backwards (cyclic).

### 1.2 addEdge (Graph.java:1035-1135)
Appends edge(A,B) with id=len. Appends to A's list and stable-sorts it, then same for B. basis = A.basis only if A.basis==B.basis (incl. both null), same for shape. `findOrAddEdge` returns the existing edge (ignores tangents); plain `addEdge` never dedupes. Out-of-range ids return null. Self loops (a==a) are not rejected.

Vertex edge sort: ascending `atan2(other.y - y, other.x - x)` in (-pi, pi] (counter-clockwise with y up, starting just after due west; due west = +pi is LAST). Exact f64 compare, stable on ties. A vertical edge in a layered graph has angle atan2(0,0)=0.
Vertex face sort (`sortFaces`): same, by face centroid. Only done in `assemble` (constructors).

### 1.3 Constructors and assemble
`assemble` = linkEdgesToVertices (clear; append every edge in edge order to both ends; sort) -> makeFaces(false) -> linkFacesToVertices (clear; append in face order; sortFaces) -> setBasisAndShape(NoBasis, NoShape).

`setBasisAndShape(b,s)`: set on each element ONLY where null; ALWAYS overwrite graph-level basis/shape.

- `Graph(Float[][] vertices, Integer[][] edges)` = `(graph ...)`: coordinates **f32 widened to f64**; 2 values -> z=0; no vertex merging; edges via findOrAddEdge in listed order; assemble.
- `Graph(List<Vertex>, List<Edge>)` (used by clip/keep/intersect/merge): addVertex(pt) for each (no merging, basis/shape NOT copied, so they end NoBasis/NoShape); pivot = findVertex(oldPivot.xy, z=0), **but only merge carries pivots in: clip, keep and intersect build bare `new Vertex(id, pt)` (Clip.java:82, Keep.java:82, Intersect.java:103), so all pivots are lost there**; edges findOrAddEdge by old vertex ids, tangents copied; assemble. **Faces are recomputed from edges, so earlier holes come back.**

### 1.4 createGraphFromVertexList(list, u, basis, shape) (BaseGraphFunction)
```
edges = for a in 0..n, b in a+1..n: if |dist2D(list[a],list[b]) - u| < 0.01   // computed on the f64 list
g = Graph(list cast to f32 (z=0), edges)        // assemble sets every element NoBasis/NoShape
g.setBasisAndShape(basis, shape)                // only graph-level fields change
```
`createGraphFromVertexList3D` is the same with 3D distance. All generators built on this have vertex coords that are exactly f32 values; midpoints/centroids are f64 arithmetic on them.

"dedupe list" below = append point only if no earlier point has 2D distance < 0.1 (first wins).

### 1.5 findOrAddFace(ids) (Graph.java:1160-1300)
Return null if ids.len > |V| or an id out of range; return existing face if `matches`. For i: e = findEdge(ids[i], ids[i+1]); missing -> null (note: left/right of earlier edges already point to the half-built face, which is discarded). If e.vertexA==ids[i] then e.right=face else e.left=face (later faces overwrite). Append (vertex, edge). Then append face to each vertex's face list (no sort). Face basis = V[0].basis (the graph's vertex 0) if every face vertex k>0 has vert.basis==V[0].basis AND vert.shape==V[0].shape, else NoBasis. Face shape = V[0].shape ALWAYS (bug: mismatch clears basis instead).

### 1.6 makeFaces(checkCrossings) (Graph.java:1321)
```
if any faces: clearFaces()   // edges left/right=null, vertex face lists cleared
for start in vertices (id order):
  for e0 in start.edges (angle order):
    ids=[start]; v=start; e=e0; closed=false
    while len(ids) <= 32:
      prev=v; n=index in v.edges of first edge with same endpoint pair as e
      for m in 1..deg(v):
          e = v.edges[(n+m)%deg]; next = other(e,v)     // e is updated even if rejected
          if |next.z - start.z| < 0.0001: v=next; break
      if loop exhausted (m>=deg): break
      if v==start: closed=true; break
      if v in ids: break
      ids.push(v)
      if checkCrossings and isEdgeCrossing(prev,v): break
    if closed and len(ids)>=3 and signedArea(ids xy) < 0 and not containsFace(ids): findOrAddFace(ids)
```
- The first step leaves `start` by the edge AFTER e0, not along e0. Face vertex list begins at `start`.
- signedArea = sum(x_n*y_{n+1} - x_{n+1}*y_n)/2; kept only if strictly < 0 (clockwise, y up). Max 32 sides.
- Face id = discovery order. The closing step back to `start` is never crossing-checked. With duplicate parallel edges the position lookup finds the first of them.
- Faces given by the author (`cells:`, brick, celtic) keep the author's vertex direction, which decides left/right.
- `isEdgeCrossing(a,b)`: iterate edges in id order; **return false as soon as edge {a,b} itself is met** (so only lower-id edges are tested); skip edges with any endpoint within 0.001 (Euclid) of a or b; true if `lineSegmentsIntersect` (det = xnm*ylk - ynm*xlk, |det|<1e-7 -> false; s,t in [-1e-7, 1+1e-7]).

### 1.7 reorder (Graph.java:1761, 1773)
`reorder()` = Vertex, then Edge, then Face. For each list: **score = pt.y*100 + pt.x** (f64), stable sort ascending by exact `<`/`==` (so -0.0==0.0; no tolerance; z ignored), renumber. Vertex edge/face list orders are NOT re-sorted; edge orientation and face vertex order unchanged. Because there is no tolerance, ulp noise in y decides order in generators that keep f64 coordinates (hexagon-on-hex, hexagon-on-tri, celtic, quadhex, concentric, repeat, regular, dual, transforms).

### 1.8 Removal (all renumber immediately)
- removeVertex(v): remove all faces containing v (unlink from edges, vertex lists), then v's incident edges, then v; renumber F,E,V. Orphan vertices stay; other vertices' `pivot` refs are not cleared.
- removeEdge(eid): for fid from last: if face contains edge -> removeFace(fid,false); unlink from both ends (list order otherwise kept); remove; decrement later ids.
- removeFace(fid, removeOrphans): null out the edge.left/right that equal fid (if removeOrphans and the other side is null, mark edge); remove from face vertices' lists; remove; decrement later; then removeEdge(marked) from high id to low. Vertices are never removed.
- clear(Vertex) falls through to clear(Edge) which falls through to clear(Cell): clear(Edge) drops edges, vertex edge lists and faces.
- clearFaces/clear(Cell): also reset left/right and vertex face lists.

### 1.9 trim (Graph.java trim)
1. eid from last to first: if either end currently has degree 1, removeEdge (single pass; chains peel only as far as index order allows).
2. pivotIds = ids of all pivot vertices (before step 2 removals). vid from last: remove if no edges and vid not in pivotIds.
removeDuplicateEdges(list): for each ea, scan eb from end down to ea+1, remove those with the same endpoints, decrementing ids of later ones.

### 1.10 Transforms (each ends by recomputing edge and face pts)
- bounds(vertices): min/max with sentinels +-1e6; if min x or y still 1e6 -> (0,0,0,0). It is a Rectangle2D storing x, y, w=maxX-minX, h=maxY-minY, so centre = x + w/2.0 (Graph.java:445) and getMaxX() = x+(maxX-minX), which may differ from maxX in the last bit. The custom-shape ranges cast that value.
- translate: add (dx,dy,dz). scale: multiply about ORIGIN.
- rotate(deg): t=toRadians(deg); pivot = bounds centre; x' = px + dx*cos t - dy*sin t; y' = py + dy*cos t + dx*sin t; z kept. Tangents rotated by same formula about origin. Runs even for 0/360 (rounding can perturb).
- skew(k): b = bounds; x += (y - b.minY)*k. Tangents: tx += (ty - b.minY)*k (quirk: treats the tangent as a position).
- `face.setPt` overrides (concentric target) are lost by any transform.
- centroid() = vertex average. averageEdgeLength = mean Euclid 3D length.

## 2. Maths helpers
- distance: Euclid. Point3D.distance(Point3D) is 3D (M/Point3D.java:93-108).
- distanceToLine(p,a,b): if |dx|+|dy|<1e-7 -> dist(p,a); else sqrt(c*c/(dx*dx+dy*dy)), c=(p.y-a.y)*dx-(p.x-a.x)*dy.
- distanceToLineSegment: clamp t=-((a-p).(b-a))/|b-a|^2 to ends.
- clockwise(a,b,c): (b.x-a.x)*(c.y-a.y) - (c.x-a.x)*(b.y-a.y) < 1e-7 (collinear = clockwise).
- clockwise(poly): signed area < 0.
- pointInTriangle(p,a,b,c): whichSide(p,a,b), (b,c), (c,a) all >= 0; whichSide = sign of (b-a)x(p-a) with +-1e-7 -> 0. So only CCW triangles contain anything.
- pointInPolygon (also Polygon.contains):
```
j=n-1; odd=false
for i in 0..n: if (iy<y && jy>=y || jy<y && iy>=y) && (ix<=x || jx<=x): odd ^= ix + (y-iy)/(jy-iy)*(jx-ix) < x
               j=i
```
- crossingPoint: same s,t as above; |det|<1e-7 -> none; point a0+s*(a1-a0) only if 0.01<s<0.99 and 0.01<t<0.99.
- touchingPoint(p,a,b): none if dist(p,a)<0.001 or dist(p,b)<0.001 or segDist>0.001 (3D).
- angleDifference(a,b,c): v=b-a, u=c-b; atan2(ux*-vy + uy*vx, ux*vx + uy*vy).
- Vector.normalise: no-op if magnitude<1e-7. perpendicular: (x,y)->(-y,x). reverse negates. Vector(a,b)=b-a.
- lerp(t,a,b)=a+t*(b-a). rotate(th,p) = (x cos - y sin, y cos + x sin).

### 2.1 Polygon (M/Polygon.java)
`(poly pts rotns:n)`: points f32->f64 (a point with <2 values clears the list and stops). Dim-function points are int->f32. If n!=0: if n<0 reverse points; a=2pi/n (signed); for r in 1..|n|: append the ORIGINAL P points rotated by angle r*a (angle accumulated by repeated addition).
`Polygon(k)`: r=k/(2pi), theta=pi/2+n/k*2pi.

**inflate(amount)** (always 0.1 where used):
```
for n: A=p[n],B=p[n+1],C=p[n+2] (mod)
  if clockwise(A,B,C): vi=B-A, vo=B-C  else: vi=A-B, vo=C-B
  normalise both; scale by amount; adj[n]=(vi+vo)*0.5
for n: p[n] += adj[(n-1+len)%len]      // uses precomputed adj
```
Winding dependent: clockwise polygons grow; counter-clockwise ones shrink at convex corners. Collinear vertices get zero offset.
bounds(): (0,0,0,0) if empty else min/max box.

**fromSides(sides, steps)**: step=len(steps)-1; p=(0,0); push p; for s in sides: step=(step + (s<0?-1:+1) + len)%len; move by s*steps[step]; push.
- int steps are (row,col), point = (col,row). double steps are (x,y).

## 3. dim and float functions
Dim (i32): constant; add/mul (binary or list sum/product); sub; div (truncating; zero throws); pow = (int)Math.pow(f64); min; max; abs.
Float (**f32**): constant; add/mul (binary or list, left to right in f32), sub; div (throws if divisor==0); pow/exp/sin/cos/tan = (float)Math.f((double)a) (radians); log (throws at 0), log10, sqrt (throws if <0); abs/min/max; toFloat(bool->1/0 or int). Results are widened to f64 by the graph operators.

## 4. Generators
Dims (`dim()`): square family [rows,cols], square Diamond [d]; hex/tri [a] or [a,b], their rectangles [rows,cols]; brick spiral [a]; celtic [r,c]; quadhex [layers]; 488, 3636, 3464 [a] or [a,b]; 33344 [a,b|a]; other tilings [d]; Regular [n]; Wedge [rows] or [rows,cols].
Notation: `+1c` = dimension+1 when siteType==Cell. `L(basis,shape)` = createGraphFromVertexList then reorder() (elements stay NoBasis/NoShape). `DL` = dedupe list.

### 4.1 Square family (F/generators/basis/square)
`Square.steps` = (row,col): (1,0),(0,1),(-1,0),(0,-1).
`(square [shape] dim diagonals:|pyramidal:)`: Square -> RectangleOnSquare(dim,dim) (**graph shape = Rectangle**, because columns non-null; shape Square only when columns is null, e.g. boardless); Limping -> (dim, dim+1); Diamond -> DiamondOnSquare. `(rectangle a [b] diagonals:)` -> RectangleOnSquare(a, b or a). Both diagonals and pyramidal -> error.

**RectangleOnSquare**: rows,cols = dims +1c. New Graph; vertices (x=col,y=row) row-major, z=0. Edges: for each (row,col) row-major: to (row+1,col) then (row,col+1) if in range (findOrAddEdge). Pyramidal: dz=1/sqrt(2); for layer in 1..rows: for row<rows-layer, col<cols-layer: findOrAddVertex(layer*0.5+col, layer*0.5+row, layer*dz); then makeEdges(): for all ordered pairs a!=b with |3D dist-1|<0.05 findOrAddEdge(a,b). Then handleDiagonals(0,rows,0,cols); makeFaces(false); setBasisAndShape(Square, shape) (all null elements get these); reorder().

**DiamondOnSquare(d)**: ignores siteType. r,c in 0..2d: skip if r+c<d-1 or c-r>d or r-c>d or r+c>=3d; point (c,r). createGraphFromVertexList; handleDiagonals(0,2d,0,2d); makeFaces(false) (re-made: vertex face lists now in creation order); reorder.

**CustomOnSquare** (`(square poly|sides diagonals:)`): if only sides: fromSides(Square.steps). inflate(0.1); fromCol=(int)minX-2, toCol=(int)maxX+2, same rows (cast truncates toward 0). Row-major over inclusive range, keep (col,row) if polygon.contains. createGraphFromVertexList; handleDiagonals; makeFaces(false); setBasisAndShape(Square,Custom); reorder.

**handleDiagonals(fromRow,toRow,fromCol,toCol,type)**: null or Implied: nothing. Loops are INCLUSIVE, r outer, c inner. Unless noted: A=(c,r), B=(c,r+1), C=(c+1,r+1), D=(c+1,r) (x,y); skip if any missing (lookup z=0).
- Alternating: (r+c)%2==0 ? edge A-C : edge B-D. (Negative odd sum gives Java % = -1 -> B-D.)
- Solid: X=findOrAddVertex(c+.5,r+.5); edges A-X, B-X, C-X, D-X.
- SolidNoSplit: A-C, B-D (crossing, no vertex).
- Concentric: mid=(to+from)/2 (int); if (r<midR&&c<midC)||(r>=midR&&c>=midC): B-D else A-C.
- Radiating: numSteps=max((toRow-fromRow)/2,(toCol-fromCol)/2)+1; dsteps (1,1),(1,-1),(-1,-1),(-1,1); for n, d: a=findVertex(x=midRow+n*d0, y=midCol+n*d1), b likewise n+1 (**x/y swapped**); edge if both.
Edges to Solid centre vertices have null basis until/unless a later setBasisAndShape.

### 4.2 Hex family (F/generators/basis/hex)
ux=sqrt(3)/2. ref[0..6] = (0,1),(ux,.5),(ux,-.5),(0,-1),(-ux,-.5),(-ux,.5).
Hex.xy(row,col) = (sqrt3*(col-0.5*row), 1.5*row). Ignores siteType.
`(hex [shape] a [b])` default Hexagon: Hexagon with b -> CustomOnHex([a,b]) else HexagonOnHex(a); Triangle; Diamond -> DiamondOnHex(a,null); Prism -> DiamondOnHex(a,b|a); Star; Limping -> CustomOnHex([a,a+1]); Square -> RectangleOnHex(a,a); Rectangle -> (a,b|a). `(hex poly|sides)` -> CustomOnHex.

**HexagonOnHex(d)** (not list-based; f64; **never calls setBasisAndShape: every basis/shape, graph-level too, stays null**). R=C=2d-1, m=R/2 (int). valid(row,col): not (col > C/2+row || row-col > C/2). p[n]=xy+ref[n].
```
for row in 0..=m, col in 0..C if valid: addVertex(p4); addVertex(p3); if col+1 > C/2+row: addVertex(p2)
for row in m..R,  col in 0..C if valid: addVertex(p5); addVertex(p0); if col==C-1: addVertex(p1)
E(i,j)=addEdge (no dedupe)
vid=0
for row in 0..=m: repeat (C/2+1+row) times {E(vid,vid+1);vid++;E(vid,vid+1);vid++}; vid++
for row in m..R:  repeat (C+m-row) times {same}; vid++
vid=0
for row in 0..m: off=R+2row+3; for col in 0..=C/2+1+row {E(vid,vid+off); vid+=2}; vid--
offM=2R+1; for col in 0..C+1 {E(vid,vid+offM); vid+=2}
for row in m..R: off=3R-1-2row; for col in 0..C+m-row {if vid+off<|V|: E(vid,vid+off); vid+=2}; vid++
makeFaces(false); reorder()
```
**TriangleOnHex(d)**: r,c in 0..d with r<=c; DL of xy(r,c)+ref[n], n=0..5. L(Hexagonal,Triangle).
**RectangleOnHex(R,C)**: r<R, c<C+R, keep (r+1)/2 <= c < C+r/2; DL. L(Hexagonal, R==C?Square:Rectangle).
**DiamondOnHex(a[,b])**: cols = prism?b:a; maxR=maxC = prism? a+cols-1 : (rows, cols); prism skips |row-col|>=a. centre = (1.5*(col-row), sqrt3*(row+col)*0.5); point = centre + (ref[n][1], ref[n][0]) (swapped). DL. L(Hexagonal, Diamond|Prism).
**StarOnHex(d)**: N=4d+1; r,c row-major, keep:
```
r<d:    c>=d && c-r<=d
r<=2d:  r-c<=d && c<N-d
r<=3d:  c>=d && c-r<=d
else:   c<=3d && r-c<=d
```
DL of xy+ref. L(Hexagonal,Star).
**CustomOnHex**: shape = Limping if sides.len==2 && s0==s1-1 else Custom. If from sides, polygonFromSides (below, using Hex.xy). inflate(.1); range (int)min-3 .. (int)max+3 inclusive for r and c; keep hex if polygon.contains(xy(r,c)); DL of 6 corners. L.

**polygonFromSides** (shared by hex, tri, 3464, 3636, 33344 custom; `xy` is the family's):
```
steps(row,col) = (1,0),(1,1),(0,1),(-1,0),(-1,-1),(0,-1); d=1; (row,col)=(0,0); push xy
for n in 0..max(5,len):
  s=sides[n%len]; s = s<0 ? s+1 : s-1        // 0 becomes -1
  d = (d + (s<0?-1:+1) + 6)%6
  if s>0: (row,col)+=s*steps[d]; push xy      // negative sides only turn
```

### 4.3 Triangle family (F/generators/basis/tri)
Tri.xy(row,col)=(col-0.5*row, sqrt(3)/2*row). Dispatch as hex (default Triangle; Hexagon has no 2-arg form). `(tri poly|sides)` -> CustomOnTri.
- **TriangleOnTri(d)**: n=d+1c; r<=c<n; point xy(r,c). L(Triangular,Triangle).
- **HexagonOnTri(d)** (f64; **no setBasisAndShape: basis null everywhere**): D=d+1c; R=C=2D-1; row-major valid (as hexagon-on-hex) addVertex(Tri.xy). Then with addEdge:
```
vid=0; for n in 0..=R/2: repeat (C/2+n){E(vid,vid+1);vid++}; vid++
for n in 0..R/2: repeat (C-2-n){E(vid,vid+1);vid++}; vid++
vid=0; for n in 0..R/2: off=R/2+1+n; repeat (C/2+1+n){E(vid,vid+off);E(vid,vid+off+1);vid++}
vid+=C
for n in 0..R/2: off=R-n; repeat (C-1-n){E(vid,vid-off);E(vid,vid-off+1);vid++}
makeFaces(false); reorder()
```
- **RectangleOnTri(R,C)**: rows=R+1c, cols=C+1c; r<rows, c<cols+rows, keep (r+1)/2<=c<cols+r/2. L(Triangular, R==C?Square:Rectangle).
- **DiamondOnTri(a[,b])**: rows=a+1c, cols=(b|a)+1c. xy' = (sqrt3/2*(col-row), (row+col)*0.5). Prism: r<rows+cols-1, c<cols+rows-1, skip |r-c|>=rows. Diamond: r<rows, c<cols. L(Triangular).
- **StarOnTri(d)**: same mask as StarOnHex, points Tri.xy. L.
- **CustomOnTri**: shape Limping/Custom as hex; polygonFromSides(Tri.xy); inflate(.1); margin = Limping ? sides[0] : 2; inclusive range; keep points xy(r,c) in polygon. L. (siteType ignored.)

### 4.4 Brick (basis Brick; f64 but integer coords)
addBrick(row,col): 6 vertices via findOrAddVertex, order A(col,row) B(col,row+1) C(col+1,row+1) D(col+2,row+1) E(col+2,row) F(col+1,row); edges AB,BC,CD,DE,EF,FA (findOrAdd); findOrAddFace(A..F).
addHalfBrick: A(col,row) B(col,row+1) C(col+1,row+1) D(col+1,row); edges AB,BC,CD,DA; face.
addVerticalBrick: A(col,row) B(col,row+1) C(col,row+2) D(col+1,row+2) E(col+1,row+1) F(col+1,row).
(findOrAddFace returns null if fewer than 6 vertices exist; never the case after adding them.)
`(brick [shape] a [b] trim:)` default Square if b absent (or the same object as a) else Rectangle. Limping -> (a,a+1). All end with setBasisAndShape(Brick,shape); reorder(); no makeFaces. Vertex face lists = creation order.
- **Square/Rect**: R=a, C=2*b+1; for r<R, c from r%2 step 2 <C: if trim&&c==0 half(r,c+1); else if trim&&c>=C-1 half(r,c); else brick(r,c).
- **Diamond/Prism**: side=a, mid = Diamond?0:b; rows=2side+2mid, cols=2side; for r<rows, c from (r+1)%2 step 2 <cols: skip if r+c<side-1 || c-r>=side || r+c>=3side-1 || r-c>side; same trim rule. (Condition uses `mid` only in the row count.) dim = [a, a] or [a,b].
- **Spiral(N)**: ring0: half(N-1,N-1). ring>=1: for n=0,2,..<2ring: vertical(N-ring+n, N-ring-1); brick(N+ring-1, N-ring+n); vertical(N-ring-1+n, N+ring-1); brick(N-ring-1, N-ring-1+n). Args are (row,col).

### 4.5 Celtic (F/generators/basis/celtic/Celtic.java)
`(celtic rows [cols])` (shape Square if cols absent/same object else Rectangle) or poly|sides (shape NoShape). uu=1/sqrt2, u2=2uu. ref=(uu,0),(0,uu),(-uu,0),(0,-uu); steps=(u2,0),(0,u2),(-u2,0),(0,-u2) (x,y; for fromSides).
1. Range: no polygon: rows 0..dim0-1, cols 0..dim1-1. Else inflate(.1), (int)min-1 .. (int)max+1.
2. For row, col: centre (col*u2,row*u2); skip if polygon non-empty and not contains; findOrAddVertex(centre+ref[n]) n=0..3.
3. makeEdges() (pairs a!=b with |d-1|<0.05); makeFaces(true); measurePerimeter; L = vertices of perimeter 0 (length N, indices mod N, fixed during what follows).
4. keypoints: flatRun=0; for n: diff=angleDifference(L[n-1],L[n],L[n+1]); if diff>0.25pi {mark n; flatRun=0} else if |diff|<0.1pi {flatRun++; if flatRun even mark n}. (other turns do not reset flatRun.)
5. For marked n ascending: b=L[n-1],c=L[n],d=L[n+1],e=L[n+2]; dC=angDiff(b,c,d), dD=angDiff(c,d,e).
 - if dD < -0.25pi: tA=norm(e-d)*1.25, tB=norm(c-d)*1.25; addEdge(c,e,tA,tB); findOrAddFace(d,c,e).
 - else: tAX=tBX=c-b. If |dC|<0.1pi: tAX=tBX=reverse(perp(d-c)). mid=(c+d)/2; ptV=mid+0.5*tAX; ptX=mid+0.9*tAX (both before normalising); vx=addVertex(ptX) (no dedupe); tAX,tBX = norm*1.333; tXA=norm(c-ptV), tXB=norm(d-ptV); addEdge(c,vx,tAX,tXA); addEdge(vx,d,tXB,tBX); findOrAddFace(c,vx,d).
6. setBasisAndShape(Celtic,shape); reorder().

### 4.6 QuadHex `(quadhex layers thirds:)` (basis QuadHex, shape Hexagon)
Build, makeFaces(true), setBasisAndShape, reorder. n=layers, s=sqrt3/2. All vertices findOrAddVertex (0.001), edges findOrAddEdge.
**six sections** (default): A=(0,0), B=(0,n*s), C=(n/2,n*s), E=(n,0), D=(C+E)/2.
```
for rot 0..6 (th=rot*pi/3): for row<n: r0=row/n, r1=(row+1)/n
  AD0=R(th,lerp(r0,A,D)) AD1=..r1; BC0=R(th,lerp(r0,B,C)) BC1=..r1     // rotate, then lerp
  for col<n: c0=col/n, c1=(col+1)/n
    a=lerp(c0,AD0,BC0); b=lerp(c1,AD0,BC0); c=lerp(c1,AD1,BC1)   (vertices added a,b,c)
    edge a-b; edge b-c
    if row==n-1: d=lerp(c0,AD1,BC1); edge c-d
```
**thirds**: h=n*s; O=(0,0), A=(-n/2,-h), C=(-n,0), E=(0,-h); ratio=n/(n+0.5); F=lerp(ratio,E,O); G=lerp(ratio/2,A,C). Temporary graph `sec`: for row<n: AE_k=lerp(r_k,A,E), GF_k=lerp(r_k,G,F); for col<n: a=lerp(c0,AE0,GF0), b=lerp(c1,AE0,GF0), c=lerp(c0,AE1,GF1), d=lerp(c1,AE1,GF1); add a,b,c,d; edges ab,cd,ac,bd; then mirrored (x->-x) aa,bb,cc,dd; same four edges.
**layers=1 with thirds throws** (save1 index 4n+2=6 is past the 6 section vertices, Quadhex.java:265).
Then for rot 0..3 (th=2pi/3): append sec vertices (addVertex x,y) and sec edges offset by rot*|sec.V|; then rotate sec's vertices in place by th about origin (cumulative); save0=V[off+4n], save1=V[off+4n+2], save2=V[off+n(2n+3)]. Edges: save2[0]-[1], [1]-[2], [2]-[0]; save1[0]-save0[1], save1[1]-save0[2], save1[2]-save0[0].

### 4.7 Tilings (`(tiling T a [b])` / `(tiling T poly|sides)`)
Common pattern: for tile centres, append centre+offsets into DL, then L(basis,shape) (createGraphFromVertexList u=1, reorder). siteType ignored. s3=sqrt3.

`ref3464` (18 pts): (-.5,v),(.5,v),(1,0),(.5,-v),(-.5,-v),(-1,0) with v=s3/2, then h*(cos th, sin th), th=toRadians(15+30k), k=0..11, h=(1+s3/2)/cos(toRadians(15)). `swap` = add (ref[n][1], ref[n][0]).
K=1+s3, M=(3+s3)/2.

| T / class | centres (row r, col c) | offsets |
|---|---|---|
| 3464 hexagon (dimB absent) | N=2d-1; r,c<N, keep !(c>N/2+r ∨ r-c>N/2); (M(c-r), K(r+c)*0.5) | ref3464 |
| 3464 with dimB (Quadrilateral) | r<a, c<b; (M(c-r), K(r+c)*0.5) | ref3464 |
| 3464 custom | inflate, (int)bounds∓2 inclusive, keep if centre in poly; centre (K(c-0.5r), M r) | swap |
| 488 | r<a,c<b(or a); (c*v, r*v), v=1+2/sqrt2 | 8: (.5,v/2),(v/2,.5),(v/2,-.5),(.5,-v/2),(-.5,-v/2),(-v/2,-.5),(-v/2,.5),(-.5,v/2) |
| 488 custom | sides: fromSides int steps (0,1),(1,0),(0,-1),(-1,0); bounds∓2; centre in poly | same 8 |
| 33434 (Diamond) | r,c<d; h=(1+s3)/2; (h(c-r), h(r+c)) | 14 below |
| 33344 (Rhombus) | r<a,c<b; (c+0.5r, r*(1+s3/2)) | unit square (0,0),(0,1),(1,1),(1,0), added swapped: x+=ref[1], y+=ref[0] |
| 33344 custom | bounds∓2, centre in poly | same |
| 3636 | R=2a-1, C=2(b or a)-1; Hexagon (b absent) keeps !(c>C/2+r ∨ r-c>C/2); Rhombus: all; (2(c-0.5r), s3 r) | hex ref (§4.2) swapped |
| 3636 custom | bounds∓2, centre in poly | same |
| 31212 | N=2d-1; skip |r-c|>N/2; D=3.7320508; ((c-0.5r)D, r*D*s3/2) | 12 pts radius 1/sqrt(2-s3), angle pi/12+(k/12)*2pi |
| 4612 | same, D=4.7320508 | same 12 |
| 33336 | N=2d-1; skip |r-c|>N/2; ux=.5, uy=s3/2; (5ux*c-4ux*r, 2uy*r+uy*c) | 18 below |
| 333333_33434 | N=2d-1; skip |r-c|>N/2; ((1.5+s3)(c-r), (2+s3)(r+c)*0.5) | ref3464 |

33434 offsets, u=.5, w=s3/2, in order: (-u,-u-w),(u,-u-w),(-u-w,-w),(u+w,-w),(0,-u),(-2u-w,0),(-w,0),(w,0),(2u+w,0),(0,u),(-u-w,w),(u+w,w),(-u,u+w),(u,u+w).
33336 offsets in (ux,uy) multiples: (-1,1),(1,1),(2,0),(1,-1),(-1,-1),(-2,0), then (-2,2),(0,2),(2,2),(3,1),(4,0),(3,-1),(2,-2),(0,-2),(-2,-2),(-3,-1),(-4,0),(-3,1).

Exceptions/dispatch:
- **488 rectangle (SquareOrRectangleOn488) does NOT call reorder()**: ids are DL append order.
- Custom basis/shape: 3636 custom reports basis Hexagonal; 488 custom always Custom; 33344/3464/3636 custom report Limping if sides.len==2 && s0==s1-1.
- poly/sides forms: T333333_33434 -> dim 2; T4612,T31212,T33336 -> dim 3 (poly/sides ignored); T33434 with sides -> dim 3 ignoring them; with poly -> keep(Tiling33434(5), poly) (note the poly is then inflated by Keep).
(Tiling3464's own shape dispatch and Triangle/Star/Diamond/Rectangle-on-3464 classes are @Hide and not reachable from `(tiling ...)`, which only builds Hexagon, Parallelogram and Custom.)

### 4.8 Mesh
Mesh is `@Hide` (Mesh.java:29): the grammar rejects any `(mesh ...)` with "Unexpected syntax" (run and confirmed), so nothing below is reachable from a game file.
`(mesh n [poly])`: default poly = Polygon(4) (a diamond). Uses unseeded java.util.Random: not reproducible. inflate(.1); each point uniform in bounds, reject until contains (>1000 tries throws).
`(mesh {{x y}...})` **throws NullPointerException** in this version: CustomOnMesh's ctor calls `numVertices.eval()` with null (F/generators/basis/mesh/CustomOnMesh.java ctor, Mesh.java). The intended incremental triangulation (insertVertex) is therefore unreachable.
insertVertex (used for n): 1st add; 2nd edge 0-1; 3rd edges 0-2,1-2; later: first triple i<j<k whose pointInTriangle holds -> edges new-i,new-j,new-k; else edges to the two nearest (strict <). Then makeFaces(true); setBasisAndShape(Mesh,Custom); no reorder.

## 5. Shape generators (F/generators/shape)

### Regular `(regular [Star] n)`
r=n/(2pi); offset = n==4 ? pi/4 : pi/2; theta=offset+(k/n)*2pi; vertex r(cos,sin). Star: addEdge(k,(k+(n-1)/2)%n) (no dedupe: even n yields what the formula gives); else addEdge(k,k+1 mod n). makeFaces(true) only if Cell. reorder. **Basis/shape never set (null).**

### Repeat `(repeat rows cols step:{{cx cy}{rx ry}} poly|polys)`
Bad step -> (1,0),(0,1). For row, col: ref = col*stepCol + row*stepRow; for each polygon, for each side n: A=findOrAddVertex(ref+p[n]), B=(ref+p[n+1]), findOrAddEdge. makeFaces(false); reorder. No basis/shape.

### Wedge `(wedge rows [cols=3])`
mid=rows-1. r=0: vertex (mid,mid). r>=1: for c<cols: x=lerp(c/(cols-1), mid-r, mid+r), y=mid-r. Edges (addEdge): apex to 1..cols; for r>=1: from=r*cols-cols+1; across from+c - from+c+1; then if r<rows-1 down from+c - from+cols+c. **No faces, no reorder.** setBasisAndShape(NoBasis,Wedge).

### Spiral `(spiral turns: sites: clockwise:)` (clockwise default true)
sites>1000 throws. baseNumber: for base in 1..sites: steps=base,total=1; for ring in 1..turns: total+=steps; if total>sites return base-1; if ring<=2 steps*=2. No return -> 0 (e.g. turns 2, sites 7): all thetas stay 0, so every vertex sits at (0,0).
```
V0=(0,0) pivot; thetas=f64[4*sites] (0); idx=1; steps=base
for ring 1..=turns+1: dT=2pi/steps; th=2pi*ring; if ring<=2||ring odd: th-=dT/2
   repeat steps: thetas[idx++]=th; th+=dT
   if ring<=2: steps*=2
twice: for v in 2..sites: thetas[v]=(thetas[v-1]+thetas[v+1])/2   (in place)
thetas[1] -= 0.5*(thetas[2]-thetas[1])
for v in 1..sites: r=th (a=0,b=1); x = clockwise ? 0 - r cos th : 0 + r cos th; y = 0 + r sin th   // the 0 matters: r=0 gives +0.0, not -0.0
for v in 0..|V|-1: M=V[max(0,v-1)], N=V[v], O=V[v+1]; tN=norm(O-M); tO=norm(O-N)   // "P" clamps to v+1 = O
   addEdge(N,O,tN,tO)
```
All vertices (incl. V0) pivot=V0. setBasisAndShape(Spiral,Spiral). No faces, no reorder. dim=[turns,sites,cw?1:0].

### Concentric
`(concentric Square|Triangle|Hexagon|Target rings: ...)`, `sides: rings:`, `{cells...}`, options midpoints:, joinMidpoints:, joinCorners:, stagger:. Triangle/Square/Hexagon -> Regular(3/4/6). Target with steps: -> Circle with cells=[steps]*rings; else Target. Missing combination throws.

**ConcentricRegular(n,rings)** defaults midpoints=T, joinMidpoints=T, joinCorners=F. n<3 throws. arc=2pi/n, ref=pi/2+(n even? arc/2:0). For ring: radius=1+ring*(n==3?2:1); for side: a at ref+arc*side, c at side+1, b=(a+c)/2; findOrAddVertex(a); if midpoints findOrAddVertex(b). Ring edges: v from ring base: addEdge(v, next cyclic). Then if (midpoints&&joinMidpoints)||joinCorners: eps=midpoints?2:1; for ring<rings-1, side: v=ring*n*eps+side*eps; if joinCorners addEdge(v,v+n*eps); if joinMidpoints addEdge(v+1, v+1+n*eps) (even without midpoints: with `midpoints:False joinCorners:True` and joinMidpoints left at True this adds **duplicate corner edges**, and the last one is dropped because its id is out of range). setBasisAndShape(Concentric, Triangle|Square|Hexagon|Regular); reorder(); THEN makeFaces(true) if Cell (**faces not reordered**: discovery order).

**ConcentricCircle, Cell** (no basis/shape set):
1. if 0 rings: empty. pivot=V0=(0,0). ref=pi/2. per ring: k=|cells[ring]|; rI=max(0,ring-.5), rO=ring+.5; off = stagger&&ring odd ? pi/k : 0 (2pi/k/2); skip if k<2. step<k: th=ref+off-2pi*step/k, wrapped into [-pi,pi] by +-2pi loops; push (rI,th) to samples[ring], (rO,th) to samples[ring+1], coords r(cos,sin).
2. stable sort each samples[] by th; for n from len-1 down to 1: if dist(s[n], s[n-1])<0.001 remove n.
3. findOrAddVertex all samples ring by ring.
4. per ring with len>=2, n: A=s[n],B=s[n+1]; va,vb=findVertex; skip if same; tA=norm(B - s[n-1]), tB=norm(A - s[n+2]); findOrAddEdge(va,vb,tA,tB).
5. radial: per ring (k>=2), step<k: th recomputed WITHOUT wrapping; A=findOrAddVertex(rI..), B=findOrAddVertex(rO..); findOrAddEdge if distinct.
6. all vertices pivot=V0; makeFaces(true). No reorder.

**ConcentricCircle, Vertex/Edge**: 0 entries: empty. 1 entry n: polygon like Regular (edges k->k+1), reorder, no faces. Else V = |cells[0]|>1 ? [0]+cells : cells. noPivot = V[0]==0. ring radius=ring; k=|V[ring]|; off as above; th=ref+off-2pi*step/k (not wrapped). Rings>=1: sort by th, remove n (from end, >0) within **0.1** of previous cyclic. findOrAddVertex all (ring 0 too, unsorted). Ring edges as step 4 for rings>=1 with V[ring]>=2 and len>=2 (curved). V[ring] is the raw signed count here (ConcentricCircle.java:396) while sampling uses |V[ring]| (:337), so a **negative count gives a ring of vertices with no ring edges**. In Cell mode the count is always |.| and the sign has no effect. Radial: for ring<len-1, sample in ring: a=findVertex; if ring==0 connect a to every sample of ring 1; else b=findVertex(sample*(ring+1)/ring); if found edge a-b, and if noPivot b.pivot=a. If V[0]!=0: all vertices pivot=findVertex(0,0). **No makeFaces: no faces.** No reorder.

**ConcentricTarget(n)**: siteType must be Cell (else throws). per ring: radius ring+1, 8 vertices at pi/2+k*pi/4 (findOrAddVertex). ring edges va->next: tA=perp(norm(pos a)); tB=reverse(perp(norm(pos b))); addEdge. After all rings: makeFaces(true) (one octagon per ring); then face f pt overridden to (0, f==0?0:-f-0.5, 0). No reorder.

## 6. Operators (F/operators). "reset" = graph-level basis->NoBasis / shape->NoShape.
Graph-level basis and shape are untouched by hole, trim, makeFaces, recoordinate, renumber, rotate, scale, shift, skew, layers. Reset both: add, union, merge, intersect. Shape only: remove, clip (its basis is already NoBasis). Basis only: complete, subdivide, splitCrossings. Dual sets Dual/NoShape; keep see below.
Java parameters with a capital (`Edges`, `Cells`, `Vertices` in add and remove: index lists) are written in lower case in game files (`cells:{0 1 2}`); the argument's nesting picks the form. `(renumber Vertex Edge g)`: types come before the graph.

**add** `(add [g] vertices: edges: Edges: edgesCurved: cells: Cells: connect:)`, g default empty. Order of effects:
1. evaluate vertex coords, edge coords (no changes yet);
2. **edgesCurved applied first**, during loading: findOrAddVertex(a), (b), addEdge(a,b,tA,tB) (no dedupe; tangents not normalised);
3. vertices: skipped if findVertex hits, else added and recorded as "new";
4. edges: find-or-add both ends (not recorded new), findOrAddEdge;
5. cells (coords): find-or-add all vertices, then missing edges, findOrAddFace;
6. Edges (index pairs): findOrAddEdge if both < |V|; 7. Cells (index lists, >=3): findOrAddFace;
8. connect: thr=1.1*avgEdgeLength; for new (step 3) vertices a, all b != a: 2D dist<thr -> findOrAddEdge(a,b);
reset both. No makeFaces, no reorder. New elements have null basis.

**clip(g, poly)**: **removes the vertices INSIDE the polygon** (F/operators/Clip.java). **keep(g,poly)** removes those outside. Both: poly<3 points -> return g; inflate(.1); surviving vertices in order, edges with both ends surviving in order; Graph(lists) (faces recomputed, curves kept? NO: the copied Edge objects are new without tangents, so curves are lost). clip: reset shape (graph basis NoBasis from assemble). keep: graph basis = source.basis (may be null), shape NoShape.

**hole(g, poly)**: <3 -> g; inflate(.1); fid from last: if poly contains face centroid, removeFace(fid,true). Orphan vertices remain. Basis/shape kept.

**remove** poly form: poly NOT inflated; vid from last: if contains, removeVertex. trimEdges default true (only affects face removal). Order: polygon; faces (by coords: findVertex each (f32 coords), findFace, removeFace(trimEdges); or indices sorted descending, duplicates not merged); edges (coords: removeEdge; or vertex-id pairs removeEdge(a,b)); vertices (coords, or indices sorted descending). reset shape. No reorder, no makeFaces.

**trim** §1.9. **makeFaces**: makeFaces(true). **recoordinate**: no-op. **renumber**: empty graph untouched; no types -> reorder(); else reorder listed types in order Vertex, Edge, Cell.
**rotate(deg), scale(sx,[sy=sx],[sz=1]), shift(dx,dy,[dz=0]), skew(k f32)**: §1.10; empty graph untouched. No reorder.

**dual(g)**: if g has no V, E or F return g. New graph: vertex per face at centroid (face order); for each edge with left and right: addEdge(left.id, right.id) (**duplicates possible**); makeFaces(false); setBasisAndShape(Dual,NoShape) (all elements); reorder.

**union(gs, connect:)**: result is gs[0] mutated. For each later graph append its Vertex, Edge, Face OBJECTS (no merging, no copying: keeps their adjacency, pivots, tangents, basis), then renumber all ids sequentially. connect: thr=1.1*avgEdgeLength; all ordered pairs a!=b, 2D dist<thr -> findOrAddEdge(a,b); then makeFaces(true). Never reorders. reset both.

**merge(gs, connect:)**: collect new vertex copies (pt, basis, shape, pivot = OLD vertex object) and new edges (ids offset, tangents copied). mergeVertices: for v: for vv from last down to v+1: if L1<0.01: any vertex whose pivot.id()==vv gets pivot=v (quirk, Merge.java:237: that id is the pivot's id in its ORIGINAL sub-graph, never offset, so for the 2nd and later graphs it can hit the wrong vertex); edges referencing id vv switch to v; ids above vv decrement; remove vv. removeDuplicateEdges (self loops survive). Graph(lists) (§1.3: pivots by position, faces recomputed). connect as union, then makeFaces(true). reset both. No reorder. Faces of inputs are discarded.

**intersect(gs)**: 1 graph -> itself. Copy gs[0] vertices and edges; drop edges lacking, in some other graph, an edge whose endpoints are L1<0.01 (either orientation); drop vertices lacking a coincident (0.01) vertex in every other graph; renumber; Graph(lists); reset both. Tangents lost.

**layers(n, g)**: evaluate g n times; layer k translate(0,0,k). For k>=1 into base: nv=layer |V|, start=base |V|: addVertex(pt) each; pivots remapped by start; addEdge each (tangents copied); for v<nv: addEdge(base[start-nv+v], base[start+v]); findOrAddFace for each layer face offset. Then base.reorder() (z ignored by score; ties keep append order). Basis of copies null. If g hands back the same object each time (a literal `(graph ...)`, also under shift/rotate/scale/trim etc.), n>=2 throws ConcurrentModificationException (Layers.java:85; confirmed by running). `(layers 2 (concentric {0 6 6}))` on Cells builds a correct graph, but Java then throws in Topology.computeLayers (TDoubleArrayList.insert), so such a board never loads.

**complete(g, eachCell:)**: eachCell: for each face, all pairs i<j findOrAddEdge (faces NOT remade). Else clear(Edge); all pairs i<j findOrAddEdge; makeFaces(true). reset basis.

**subdivide(g, min:=1)**: if siteType==Vertex makeFaces(true). for fid from last: if sides>=min: c=addVertex(centroid); findOrAddEdge(c, each face vertex); flag. If siteType==Cell: removeFace(flagged,false) from last, then makeFaces(true). **Else (Vertex or Edge) remove all faces** (Edge does no initial makeFaces). reset basis.

**splitCrossings(g)**: then makeFaces(true); reset basis.
```
crossing pass, repeat until no split:
  for ea (while !split): pivot = A.va.pivot, overridden by A.vb.pivot
    for eb>ea (while !split): if pivot none: take B's va/vb pivot   // persists across later eb
      X=crossingPoint(A,B) (margin 0.01, 2D); if X: v=addVertex(X); v.pivot=pivot
        removeEdge(eb); removeEdge(ea); findOrAddEdge (A.a,v),(v,A.b),(B.a,v),(v,B.b); split=true
touching pass, repeat until no split:
  for ea (while !split): for vertex in vertices (**no break after a hit**):
      if A contains vertex: continue;  if touchingPoint(vertex, A.a, A.b):
        set vertex pivot if pivot; removeEdge(ea)   // on a 2nd hit this removes whatever is now at index ea
        findOrAddEdge(A.a,v); findOrAddEdge(v,A.b); split=true
```
Edge removals also delete faces, rebuilt by the final makeFaces.

## 7. Mancala board graph (equipment/container/board/custom/MancalaBoard.java)
siteType Vertex. store default Outer, numStores 2. The constructor throws for rows <2 or >6 (MancalaBoard.java:333), so the fallback below is reached only through store/numStores. If store==Inner or numStores!=2 or rows outside 2..6: graph = square(rows) (that is RectangleOnSquare(rows,rows)). Else (C=columns): union(connect:true) of [leftStore], row0..row(R-1), [rightStore]; stores omitted if StoreType.None. row k = shift(0,k, rectangle(1,C)) (row 0 unshifted). Store = single-vertex `(graph)`; right store is additionally shifted by (dx,0). Coordinates are f32; shift amounts are f32 too:

| R | left store | right store (before shift) | shift dx |
|---|---|---|---|
|2|(-0.85,0.5)|(C,0.5)|-0.15|
|3|(-1,1)|(C,1)|0|
|4|(-0.9,1.5)|(C,1.5)|-0.1|
|5|(-1,2)|(C+0.1,2)|-0.1|
|6|(-0.9,2.5)|(C,2.5)|-0.1|

No reorder: vertex ids = left store, row 0 left-to-right, row 1, ..., right store.

## 8. MeasureGraph (G/MeasureGraph.java)
Clears properties, then in order: pivot, perimeter, innerOuter, extremes, majorMinor, corners, sides, phase, edgeOrientation, situation, centre.
Bits: INNER0 OUTER1 PERIMETER2 CENTRE3 MAJOR4 MINOR5 PIVOT6 INTERLAYER7 NULL_NBOR8 CORNER10 CONVEX11 CONCAVE12 PHASE0..5 13..18 LEFT25 RIGHT26 TOP27 BOTTOM28 AXIAL30 HORIZ31 VERT32 ANGLED33 SLASH34 SLOSH35 SIDE_N40 E41 S42 W43 NE44 SE45 SW46 NW47.

**pivot**: PIVOT on every referenced pivot vertex.
**perimeter**: covered={}. Loop: start = uncovered vertex with strictly smallest x (first wins; sentinel 1e6); none -> stop. Trace: if no edges -> [start]. Else first edge = min atan2(dx,-dy) over start's edges (strict <): straight DOWN scores 0 and is best, since start is leftmost (the source comment says "up", MeasureGraph.java:237). Loop { push v; prev=v; v=other(edge,v); i=pos of edge at v; for n in 1..deg: edge=edges[(i+n)%deg]; break if other(edge)!=prev.  (deg 1: edge unchanged, walks back) ; if v==start break }. Mark traced vertices covered; also every uncovered vertex inside the polygon (recorded as `inside`). Then drop (from last) any perimeter whose first point is inside another's polygon (tested against the current list).
Flags: for consecutive (a,b) cyclic: PERIMETER on a, b; edge a-b if exists: PERIMETER on edge and on edge.left, or else edge.right.
**innerOuter**: OUTER on all PERIMETER elements; faces with any PERIMETER vertex: OUTER+PERIMETER; edges with both ends PERIMETER and a null side: OUTER+PERIMETER; faces with an edge having a null side: NULL_NBOR; everything without OUTER: INNER.
**extremes**: per site type, tol .01 of min/max x,y -> LEFT/RIGHT/BOTTOM(min y)/TOP.
**majorMinor**: faces with max side count MAJOR else MINOR.
**corners**, per perimeter of length N:
- N<6: all CORNER+CONVEX.
- else score[n]=sum_{k=1..3} (±distanceToLine(P[n],P[n-k],P[n+k]))/k, negated if clockwise(P[n-k],P[n],P[n+k]). One smoothing pass s'=(4s[n]+s[n+1]+s[n-1])/6.
- convex set: all n, drop if s<0.320 or s<s[n-1]-.001 or s<s[n+1]-.001. Then iterate set bits ascending (live: newly set higher bits are visited too; indices wrap): add neighbour m if s[m]>=0.95*s[n]. Mark CORNER+CONVEX.
- concave set: all n, drop if s>-0.25 or s>s[n-1]+.001 or s>s[n+1]+.001. Mark CORNER+CONCAVE (no expansion).
Then for each CORNER vertex v (id order), conc = v has CONCAVE; X = conc?CONCAVE:CONVEX:
  single=false; for edge of v: if other end is CORNER: edge gets CORNER+X; its left face (else right) gets CORNER+X; single=true.
  if !single: for each PERIMETER edge of v: CORNER+X on edge; if conc: every face of v with exactly 1 PERIMETER vertex gets CORNER+CONCAVE; else left (else right) face CORNER+CONVEX.
**sides**: mid = vertex average. For each perimeter and each CORNER index from: run to next CORNER (cyclic); avg = mean pt of run inclusive; d=discreteDirection(atan2(avg-mid),16). d=0 E, 4 N, 8 W, 12 S, 1-3 NE, 5-7 NW, 9-11 SW, 13-15 SE; OR onto all run elements. Then for CORNER vertices, per side bit they have: edges whose other end has it get it; all their faces get it. Then every vertex ORs its side bits onto all its edges and faces.
discreteDirection(a,k): normalise a into [0,2pi]; ((int)((a+pi/k)/(2pi/k)) + k) % k.
**phase**, per site type: while some element (first in id order) has no phase: set PHASE_0 on it; deque=[start]; visited.
```
pop front; skip if visited
used = phases of nbors (each nbor contributes only its lowest-numbered phase bit)
p = first of 0..3 not used, else 4; OR PHASE_p; visit
for nbor in nbors (unvisited): if |phases of nbor's nbors| > 1 push_front else push_back
```
Nbors: vertex = other ends in edge order; edge = other edges of vertexA's list then of vertexB's; face = for edges in order, the face on the other side.
**edgeOrientation**: d=discreteDirection(vA->vB,16): 0|8 AXIAL+HORIZONTAL; 4|12 AXIAL+VERTICAL; 1-3|9-11 ANGLED+SLASH; else ANGLED+SLOSH.
**situation**, types in order Vertex, Edge, Cell (skip empty): unit=(w+h)/2/sqrt(count) of that type's bounds.
- Vertex and Cell: best row angle over 0,15,30,45,60 deg (rad = a/180*pi): keep strictly smaller error (<1000), stop early if <0.01; recluster with best. Column angle over bestRow+90,105,120 deg likewise; recluster. The chosen thetas are stored in a shared pair (initially {0,0.5}).
- Edge: reuses the pair as left by Vertex.
- Layer: cluster on z.
cluster(dim, theta): b=bounds of elements. Row: A=(b.cx, b.y-b.h); Column: A=(b.x-b.w, b.cy); B=A+b.w*(cos,sin). value = distanceToLine(pt,A,B) (Layer: z). Stable sort ascending; new bucket if |value - current bucket running mean| > 0.6*unit; index = bucket number. error = sum over buckets of ((mean - LAST item)^2 / size) [overwrite, not sum: quirk] + 0.01*buckets.
Label: col letters: s=chr('A'+col%26); while col>=26 {col/=26; s=chr('A'+col%26-1)+s}; + (row+1); + "/layer" if any two consecutive elements differ in layer. Duplicates within a type set graph.duplicateCoordinates[type].
**centre**, per site type: ref set = (PERIMETER elements, only if count<100) followed by CORNER elements (both may include the same one twice); d(a)=sum of squared 2D distances; min starts at 1e6; CENTRE where |d-min|<1e-4 (none if all >1e6+1e-4).

## 9. Adjacency steps emitted per element (G/Vertex,Edge,Face stepsTo; order matters to Trajectories)
- Vertex: to each edge neighbour (Orthogonal, Adjacent, All); for each face with >=4 vertices (vertex face-list order): the face vertex != self minimising distanceToLine(faceCentre, self, to) (strict <) as Diagonal, All; then to each edge, then each face (Orthogonal, Adjacent, All).
- Edge: other edges of vA then vB; vA, vB; left face, right face; remaining faces of vA then vB. All Orthogonal/Adjacent/All.
- Face: (1) across each edge: Orthogonal,Adjacent,All. (2) per vertex: among unused faces at that vertex the one minimising distanceToLine(vertex, selfCentre, other) -> Diagonal,Adjacent,All. (3) per vertex: all still unused faces -> OffDiagonal,Adjacent,All. (4) per vertex with exactly 3 edges: o = other end of its first edge not on this face; for unused faces f of o: if (dLine(v,c,f)+dLine(o,c,f))/dist(c,f) <= 0.1 -> Diagonal,All. (5) vertices, then edges: Orthogonal,Adjacent,All.

## 10. Exactness traps
- Keep f32 rounding only where Java has it: Float literals (graph, mancala, poly points, remove coords, step values), float functions, createGraphFromVertexList.
- Java calls Math.*, not StrictMath. Measured on this Mac (JDK 25 aarch64, 3M random inputs in [-20,20]): **Math.sin and Math.cos differ from StrictMath in about 7% of inputs** because HotSpot replaces them; tan, atan2, exp, log, log10, pow never differed. `-XX:+UnlockDiagnosticVMOptions -XX:DisableIntrinsic=_dsin,_dcos` makes them equal StrictMath (0 differences in 300k). **Run the oracle with these flags when comparing graphs with Rust's fdlibm port.**
- Effect on the 1,296 games (default setups, both modes dumped and compared): ids, coordinates (to 1e-4), edge ends and face vertices are the same in all. Only four differ: Paradis and El Mundo (row/col labels and property bits), Wagner (face labels), Gioco dell'Orso (one vertex's edge order: a due-west edge flips between -pi and +pi). Recordings 0 and 1 of all four replay fully in Java in both modes.
- All sorts are stable (TimSort/List.sort).
- Null basis vs NoBasis is observable: hexagon-on-hex, hexagon-on-tri, regular, repeat, spiral/concentric-circle variants differ (isRegular(): true if graph basis is Square/Triangular/Hexagonal; else all elements must share a non-null, non-NoBasis basis of face 0 (else edge 0, vertex 0); so a plain hexagonal `hex` board is NOT "regular", and Topology.computeNumEdgeIfRegular skips it).
