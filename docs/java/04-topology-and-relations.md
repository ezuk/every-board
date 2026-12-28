# 04. Topology and relations (Ludii 8ba67089)

Paths: `G/` = Core/src/game/util/graph, `D/` = Core/src/game/util/directions, `T/` = Core/src/other/topology, `C/` = Core/src/game/equipment/container. Line numbers are approximate anchors (method location), names are exact.

SiteType order: Vertex=0, Edge=1, Cell=2. "Face" in the graph = "Cell" in topology. All "for each SiteType" loops use that order.

## 0. Pipeline (order matters)
Board.init (C/board/Board.java): `graph = graphFn.eval(null, defaultSite)` -> `graph.measure(boardless)` -> `graph.trajectories().create(graph)` -> createTopology copies -> Equipment.initContainerAndParameters computes relations, lists, coords, distances -> Game.create builds tracks etc.

QUIRK: `Graph.measure(boardless)` calls `MeasureGraph.measure(this, false)` (G/Graph.java ~1996). The flag is ignored: boardless boards get the full measurement.

## 1. AbsoluteDirection (D/AbsoluteDirection.java): ordinals are significant (iteration order)
```
0 All 1 Angled 2 Adjacent 3 Axial 4 Orthogonal 5 Diagonal 6 OffDiagonal 7 SameLayer 8 Upward 9 Downward
10 Rotational 11 Base 12 Support 13 N 14 E 15 S 16 W 17 NE 18 SE 19 NW 20 SW 21 NNW 22 WNW 23 WSW 24 SSW
25 SSE 26 ESE 27 ENE 28 NNE 29 CW 30 CCW 31 In 32 Out 33 U 34 UN 35 UNE 36 UE 37 USE 38 US 39 USW 40 UW
41 UNW 42 D 43 DN 44 DNE 45 DE 46 DSE 47 DS 48 DSW 49 DW 50 DNW
```
- `convert(abs) -> Option<DirectionFacing>`: None for Adjacent, All, Axial, Angled, Diagonal, OffDiagonal, Orthogonal, Upward, Downward, SameLayer, Rotational, Base, Support. 16 compass names -> CompassDirection; CW/CCW/In/Out -> RotationalDirection; U*/D* -> SpatialDirection of same name. `specific()` = convert != None.
- `converToRelationType`: Adjacent, Diagonal, All, OffDiagonal, Orthogonal map to RelationType; everything else None.
- `matches(base, dirType)` (used rarely): compares DirectionFacing.uniqueName. Adjacent/Orthogonal/Diagonal/OffDiagonal/SameLayer/Base/Support return false; All true; Axial = N,S,E,W,U,D; Angled = NW,NNW,WNW,WSW,SE,SW,SSE,SSW,NNE,ESE,ENE,NE; Rotational = CW,CCW,In,Out.
- IMPORTANT: no step or radial is ever filed under Angled, Axial, Base or Support; lists for them are always empty.

## 2. DirectionFacing families (D/)
### CompassDirection (16, index = ordinal, clockwise from N)
N, NNE, NE, ENE, E, ESE, SE, SSE, S, SSW, SW, WSW, W, WNW, NW, NNW.
right = +1, left = -1, rightward = +4, leftward = -4, opposite = +8 (mod 16).

### RotationalDirection (index: Out 0, CW 1, In 2, CCW 3) (D/RotationalDirection.java)
| d | left=leftward | right=rightward | opposite |
|---|---|---|---|
|Out|CCW|CW|In|
|CW|In|In|CCW|
|In|CW|CCW|Out|
|CCW|Out|Out|CW|

### SpatialDirection (ordinals) (D/SpatialDirection.java)
D0 DN1 DNE2 DE3 DSE4 DS5 DSW6 DW7 DNW8 U9 UN10 UNE11 UE12 USE13 US14 USW15 UW16 UNW17. leftward=left, rightward=right.
```
LEFT     = [D,DNW,DN,DNE,DE,DSE,DS,DSW,DW, U,UNW,UN,UNE,UE,USE,US,USW,UW]
RIGHT    = [D,DNE,DE,DSE,DS,DSW,DW,DNW,DN, U,UNE,UE,USE,US,USW,UW,UNW,UN]
OPPOSITE = [U,US,USW,UW,UNW,UN,UNE,UE,USE, D,DS,DSW,DW,DNW,DN,DNE,DE,DSE]
```
(each array indexed by own ordinal). QUIRK: `SpatialDirection.DNW` has uniqueName DSW and `toAbsolute()` returns **DSW**. `convert(AbsoluteDirection.DNW)` gives SpatialDirection.DNW, which converts back to DSW.

DirectionUniqueName equals the variant name otherwise (so track strings match "N", "NNE", "CW", "Out", "UNE"...).

## 3. RelativeDirection (D/RelativeDirection.java)
`directions(base, supported) -> list` (supported = a list of DirectionFacing):
| variant | result |
|---|---|
|Forward|[base] if supported, else []|
|Backward|[opposite(base)] if supported|
|Rightward / Leftward|[rightward(base)] / [leftward(base)] if supported|
|Forwards|d = right(leftward(base)); while d != rightward(base): push if supported; d=right(d). (compass: base-3..base+3)|
|Backwards|same with base:=opposite(base)|
|Rightwards|d=right(base); while d != opposite(base): push if supported; d=right(d) (+1..+7)|
|Leftwards|d=left(base); while d != opposite(base): push if supported; d=left(d) (-1..-7)|
|FL, FLL, FLLL|d=left(base); while d not supported d=left(d); [d]. All three are IDENTICAL (extra while loops are no-ops)|
|FR, FRR, FRRR|same with right. All identical|
|BL, BLL, BLLL|d=left(opposite(base)); while unsupported d=left(d). All identical. (from N this is SSE side, i.e. going left from S)|
|BR, BRR, BRRR|d=right(opposite(base)); while unsupported d=right(d). All identical|
|SameDirection, OppositeDirection|[] here (handled by Directions ludeme)|
F*/B* diagonal ones loop forever if no supported direction is reachable by rotation in that family.
Non-compass bases (the `while d != opposite` loops need the opposite to be reachable by rotation):
- Rotational: `Leftwards` NEVER ends for any base (left cycles only Out<->CCW and CW<->In, opposites are In and CW/CCW across the two cycles). FL*/BL* search only that 2-cycle. `Rightwards`/`Forwards` do end.
- Spatial: `Rightwards`/`Leftwards` NEVER end (D* and U* rotate within their own half, the opposite is in the other half). `Forwards`/`Backwards` reduce to [base]/[opposite] if supported.
Rust: bound every rotation loop (at most 18 turns) and return an error, never spin.

## 4. Directions ludeme (Core/src/game/functions/directions/Directions.java): result is List<AbsoluteDirection>, duplicates possible
`convertToAbsolute(graphType, element, newComponent, newFacing, newRotation, context)`:
1. Absolute form: returns the given list as written (precomputed in preprocess). Single-arg form = [that].
2. Random form `(random type dirs num:n)`: expand `dirs` iterating it in REVERSE: relation names (Adjacent/Orthogonal/Diagonal/OffDiagonal/All) become element.supportedX directions' toAbsolute (skipping those already in `dirs`), others pushed as is. num=min(n,len); loop: pick `list[rng.nextInt(len)]`, push if not already chosen (rejection sampling consumes RNG), until num chosen. `len` counts duplicates, so if the list has fewer than num DISTINCT entries Java never returns (Directions.java:392-406): report an error.
3. `(directions Type from: to:)`: out of range -> []. For d in topology.supportedDirections(All,type) (sorted list), for radial in radials(type, from, d.toAbsolute), for steps[1..]: if id==to push d and break inner step loop (can repeat per radial).
4. Relative form (default [Forward], `of` default Adjacent, `bySite` default false). If element==null -> []. 
```
site = element.index; cid = graphType != Cell ? 0 : containerId[site]
what = containerState(cid).what(site, graphType)
component = newComponent ?? (what>=1 ? components[what] : None)
supported = bySite ? element.supportedDirections(rel) : topology.supportedDirections(rel, graphType)
facing = newFacing ?? component?.dirn ?? Compass N
rot = newRotation ?? cs.rotation(site, graphType)
while rot != 0 { facing = FR.directions(facing, supported)[0]; rot -= 1 }
cache lookup by facing (see below)
for r in relativeDirections:  (concatenate in declared order)
   SameDirection: lf=lastFrom, lt=lastTo; for d in supported: for radial in radials(graphType, lf, d.abs):
                  if lt in radial.steps[1..]: push d.abs, found=true (break step loop only; other radials of same d may push again); after all radials of d, if found break
   OppositeDirection: same with radials from lastTo looking for lastFrom
   else: push toAbsolute of r.directions(facing, supported)
```
QUIRK: when !bySite and no Same/Opposite, result is cached per ludeme instance (per thread) keyed ONLY by the post-rotation facing: graphType/topology is not part of the key, so the first computed answer is reused for another site type.

Union(a,b) (Union.java): expand each list: relation names -> element.supportedDirections(rel).toAbsolute (element-level order, deduped within that list); non-relation entries pushed as is. Result = expanded a (all), then each of expanded b not already present. Difference: expanded(a) minus anything in expanded(b). If: picks a branch.

## 5. Steps (G/Trajectories.java generateSteps; G/Steps.java)
For each element of each type, `element.stepsTo(steps)` with a single flat list `steps` (to all types). `Steps.add(s)`: if a step with same from and same (toType,toId) exists, OR s's relation bits into the existing step's bitset and return (it is NOT appended to any further direction list). Else append to `steps`, `toSiteType[t]`, and for every bit set: `inDirection[bit]`, `toSiteTypeInDirection[t][bit]`. Element identity here and in radials is (siteType, id) (G/GraphElement.java:191).
Relation bits below: O=Orthogonal, Adj=Adjacent, A=All, Di=Diagonal, Off=OffDiagonal. Creation order within stepsTo is the pre-sort order (ties in the sort keep it).

Orders used: vertex.edges sorted ascending by atan2(other-v) in (-pi,pi] (Vertex.sortEdges, re-sorted on every addEdge); vertex.faces = as linked (Graph.linkFacesToVertices sorts by atan2 of face centre - vertex; faces added by findOrAddFace are appended); face.vertices/edges = face winding; edge = (vertexA, vertexB); edge.left/right faces. (Graph construction details belong to the graph notes.)

### Vertex.stepsTo
1. for edge in edges: ->other vertex {O,Adj,A}
2. for face in faces with >=4 vertices: bestTo = vertex of face (!= self) minimising distanceToLine(face.pt2D, self.pt2D, to.pt2D) (strict <, first wins); step ->bestTo {Di,A} (NOT Adj). If bestTo is already an edge neighbour, bits merge only: step gains Di bit but is not in the Diagonal list.
3. for edge: ->edge {O,Adj,A}
4. for face: ->face {O,Adj,A}

### Edge.stepsTo
1. for v in [A,B]: for e in v.edges, e!=self: ->e {O,Adj,A}
2. ->vertexA, ->vertexB {O,Adj,A}
3. ->left, ->right (if present) {O,Adj,A}
4. for v in [A,B]: for f in v.faces not yet used: ->f {O,Adj,A}

### Face.stepsTo (used = {self})
1. for edge in edges: other=edge.otherFace; if some: mark used, ->other {O,Adj,A}
2. Diagonal by vertex: for vertex in vertices: among vertex.faces not used, minimise distanceToLine(vertex.pt, self.pt, other.pt) (strict <); if found: mark, ->it {Di,Adj,A}. (at most one per vertex)
3. Off-diagonal: for vertex, for every remaining unused face: mark, ->it {Off,Adj,A}
4. Non-adjacent diagonal (hex): for vertex with exactly 3 edges: ov = first of vertex.edges not in face.edges, its other end; for f in ov.faces unused: err=(distanceToLine(vertex,self,f)+distanceToLine(ov,self,f))/dist2D(self,f); skip if err > 0.1, else mark, ->f {Di,A}. Write it as `!(err > 0.1)`: two faces with the same centre give 0/0 = NaN, which is ACCEPTED (G/Face.java:389-391)
5. ->each vertex {O,Adj,A}
6. ->each edge {O,Adj,A}

`distanceToLine(p,a,b)`: if |dx|+|dy| < 1e-7 -> dist(p,a); else sqrt(c*c/(dx^2+dy^2)), c=(p.y-a.y)*dx-(p.x-a.x)*dy. EPSILON = 1e-7 (Common/src/main/math/MathRoutines.java).

## 6. Direction assignment (setDirections)
Order: (a) compass for all types/elements, (b) circular, (c) "set known directions": for each type, element, for dirn in all AbsoluteDirection ordinals: for step in inDirection[dirn]: set bit dirn on the step and `addToSiteTypeInDirection(step.to.type, dirn, step)` (skips if already present); mark totalDirections. (d) sort all lists.

### (a) setCompassDirections(element)
`unit = graph.averageEdgeLength()` (0 if no edges). Pass 1 over ALL steps of the element (every target type): map each with 8-way; if any two give the same direction -> collision=true. Pass 2: map each with 16-way if collision else 8-way; append to inDirection[dir]; if dir is one of the 16 compass names also append to SameLayer; if U,UN,UE,US,UW,UNE,USE,USW,UNW also Upward; D.. likewise Downward.
Note: since steps to vertices/edges/faces share headings, nearly every element collides and uses 16-way (e.g. hex cell neighbours at 60 deg become NNE, not NE).

mapAngle(from,to,unit,sixteen):
```
dz = to.z-from.z; elev = dz < -0.1*unit ? -1 : dz > 0.1*unit ? 1 : 0
if elev!=0 && dist2D < 0.1*unit: return elev<0 ? D : U
a = atan2(dy,dx); while a<0 a+=2pi; while a>2pi a-=2pi
8-way:  off=2pi/16; sectors tested in order `if a < off + k*(2pi/8)` for k=0..7 -> E,NE,N,NW,W,SW,S,SE; else E
        (Java writes: off, off+2*PI/8, off+4*PI/8, ... off+14*PI/8 : keep that exact float arithmetic)
        elev<0: DE,DNE,DN,DNW,DW,DSW,DS,DSE,DE.  elev>0: UE,UNE,UN,UNW,UW,USW,US,USE,UE
16-way: off=2pi/32; thresholds off, off+2*PI/16, ..., off+30*PI/16:
  elev 0: E,ENE,NE,NNE,N,NNW,NW,WNW,W,WSW,SW,SSW,S,SSE,SE,ESE, else E
  elev<0: DE, DNE,DNE,DNE, DN, DNW,DNW,DNW, DW, DSW,DSW,DSW, DS, DSE,DSE,DSE, else DE
  elev>0: UE, UNE,UNE,UNE, UN, UNW,UNW,UNW, UW, USW,USW,USW, US, USE,USE,USE, else UE
```

### (b) setCircularDirections
Pivot vertices = set of vertex ids referenced by any vertex.pivot(). First: for each pivot vertex, every step -> Out and Rotational. Then for every element of every type (skipping pivot vertices) with element.pivot() != null (Vertex: its pivot; Edge: A's else B's; Face: first vertex's that has one): for each step:
```
AB = normalise(to - from); AP = normalise(pivot - from)   // 3D, z included; a vector shorter than 1e-7 is left unscaled
if step has Diagonal bit: skip
dot = AB.AP (3D)
if dot > 0.9: In, Rotational
elif dot < -0.9: Out, Rotational
else: if graph.findEdge(from.id, to.id, curved=true) is none: skip   // ids used as VERTEX ids whatever the site types; curved = has both tangents
      if whichSide(p=from, a=pivot, b=to) > 0: CW else CCW ; plus Rotational
whichSide(p,a,b): r=(b.x-a.x)*(p.y-a.y)-(b.y-a.y)*(p.x-a.x); r<-eps:-1, r>eps:1, else 0
```

### Step sort (used for every step list)
```
theta = atan2(to.y-from.y, to.x-from.x)   (2D; coincident => 0)
score = PI/2 - theta + 0.0001; while score<0: score+=2PI
stable sort ascending
```
`atan2` must be the fdlibm result bit for bit (Java's Math and StrictMath agree on it): with the platform libm, two steps with the same heading (e.g. a cell and a vertex on one line) get scores 1 ulp apart and swap places (seen on Adugo cell 28 and Owasokotz vertex 12). With fdlibm atan2 every list agrees.
i.e. clockwise from North; a step pointing within 0.0001 rad counter-clockwise of due north still sorts first.

## 7. Radials (G/Trajectories.generateRadials, followRadial; G/Radials.java; G/Radial.java)
Phase 1: for type, id, for dirn over ALL AbsoluteDirection ordinals, for step in (sorted) inDirection[dirn] with to.type==type: `radial=[from]; follow(radial, dirn, step.to)`.
```
follow(radial, dirn, cur):
  prev = radial.last; radial.push(cur)
  next = steps[cur].inDirection[dirn] (sorted), only same type and with bit dirn set
  if dirn in {CW,CCW,In,Out}:
      nxt = first of next
      if nxt and nxt not in radial: follow(radial, dirn, nxt) else addSafe(radial)
  else:                       // includes All, Adjacent, Orthogonal, Diagonal, compass, Rotational, SameLayer...
      best = tan(0.25); cands=[]
      for s in next: t = absTanAngleDifference3D(prev.pt, cur.pt, s.to.pt)
          if t < best: best=t; cands=[s.to]; if t==0.0 {break}
          elif t == best: cands.push(s.to)          // exact float equality
      if cands empty: addSafe(radial)
      else for c in cands: copy=radial.clone(); if c not in radial: follow(copy,dirn,c) else addSafe(radial)
absTanAngleDifference3D(a,b,c): v=b-a,u=c-b; d=u.v; if d<=0: +inf; else |u x v|/d
```
"in radial" = same element. A cycle stops just before repeating (start included). Note initial `best` is tan(.25) and the first test is strict <, the tie test is ==.

### addSafe(r)
1. If an existing radial has same direction and identical element sequence: drop.
2. For each existing radial e (in insertion order): pair if (r,e) dirs are (CW,CCW),(CCW,CW),(In,Out),(Out,In), OR (isOpposite(r,e) AND ((r.dir.specific && e.dir.specific) || r.dir==e.dir)). If pair: r.addOpposite(e); e.addOpposite(r).
   isOpposite: absTanAngleDifference3D(r.steps[1], r.steps[0], e.steps[1]) < tan(0.1).
   addOpposite(opp): if list empty push; else return early if (self.dir.specific || opp.dir==self.dir) or opp's elements equal an existing opposite's. Since pairing needs both specific or equal dirs, every radial keeps AT MOST ONE opposite: the first one paired to it.
3. Append to `radials`, `inDirection[r.dir]`, totalDirections.

### Post-processing
- removeOppositeSubsets (no-op given the above).
- For every element: CLEAR THE STEP LIST inDirection[Rotational] (quirk: the *steps* list, so `steps(type,id,Rotational)` is empty afterwards, while `toSiteTypeInDirection[t][Rotational]` is not cleared and still works). Then append to radials.inDirection[Rotational] (which already holds radials followed in dirn Rotational) all of inDirection[In], [Out], [CW], [CCW] in that order; then removeSubsets(Rotational): for n from last down to 0: if radial n is a prefix-or-equal of any other radial still in the list, remove n. (So among identical ones the earliest survives.)
- setDistinct, per direction, over inDirection[dir] in insertion order: r is distinct unless some already-distinct x has an opposite whose element sequence equals r's. Append to distinct[dir].
- THEN sort `radials`, every inDirection and every distinct list: score = PI/2 - atan2(steps[1]-steps[0]) + 0.0001, +2PI while <0, stable ascending. Distinctness is decided before sorting.

`Radial.steps[0]` is the origin; length >= 2.

## 8. Topology construction (C/board/Board.createTopology)
- Vertices in graph order (index=i), then pivots; edges in graph order, appended to vA.edges then vB.edges (so topology vertex.edges is in edge-id order, unlike the graph); cells in graph order: cell.vertices/edges in face order; vertex.cells and edge.cells in cell-id order. Properties, row/col/layer, label copied from graph. Edge centroid = midpoint. Edge tangents copied.
- numSites = #cells; `Container.numSites()` returns #elements of defaultSite if not Cell.
- numEdges = cells[0].edges.len() only if graph.isRegular (basis Square/Triangular/Hexagonal, or see Graph.isRegular) and cells non-empty; else it stays at its initial **-1** (UNDEFINED; T/Topology.java:68, 2535-2538), never 0. Hand/Dice/Deck treat -1 as 4 (C/other/Hand.java:104). It is 4 also for a regular board of Vertex use, and `(hex ...)` alone is not enough to get 6: a plain `(board (hex 3))` gives -1.
- LABELS: topology `Edge.label()` is overridden to return the index as a string (T/Edge.java:346-349), so an edge's A1-style label is never visible. `SiteFinder.find(board, coord, type)` (T/SiteFinder.java:19-36; used by Coord, SitesCoords, Region, Map, PlaceItem, SetSite, PlaceCustomStack): linear scan in index order over cells (type Cell, or no type and board default Cell) or vertices (same for Vertex), first exact label match; type Edge -> none.

### computeRelation (per type; Topology.java ~2075)
neighbours = to-same-type steps in All; adjacent = in Adjacent; orthogonal; diagonal; off = OffDiagonal: each in the sorted (CW from N) step order.
Edge elements: adjacent/orthogonal/diagonal/off adds are ignored; only neighbours is filled, and Edge.adjacent(), orthogonal(), neighbours() all return THAT list; diagonal()/off() are empty. `Edge.type()`: Orthogonal if vA.orthogonal contains vB, else Diagonal if vA.diagonal contains vB, else OffDiagonal.

### computeSupportedDirection (per type; ~2353)
For elements in index order; for each of All, Orthogonal, Diagonal, Adjacent, OffDiagonal: for step in toSiteTypeInDirection[same type][rel] (sorted), for each bit ascending: d=convert(bit); if Some push (unique) to topology list and element list.
- ELEMENT lists stay in encounter order.
- TOPOLOGY lists are stably sorted by d.index() ONLY, mixing families (Compass N and Rotational Out and Spatial D all have index 0; ties keep encounter order).
`supportedDirections(RelationType)` picks Adjacent/Diagonal/All/OffDiagonal/Orthogonal list, else All.

### Property lists (convertPropertiesToList, elements in index order)
inner, outer, interlayer, perimeter, corners, cornersConcave, cornersConvex, major, minor, centre, left, top, right, bottom, axial, slash, slosh, vertical, horizontal, angled, phases[0..5] (also element.phase=k; MAX_CELL_COLOURS=6), sides[E,W,N,S,NE,NW,SW,SE] (map has all 16 compass keys, only these 8 filled). `diagonals` lists are never filled. crossReferencePhases: phaseByIndex[i] = first k whose list contains i else -1 (not computed for boardless).

### Rows / columns / layers (computeRows ~2124)
If graph==null (hand etc.) OR graph.duplicateCoordinates(type) OR game is 3D (rows/cols only):
 rows: distinct centroid y among elements with z==0 (tolerance 0.001, first seen representative), sort ascending; row i = all elements (any z) with |y-ci|<0.001, in index order; element.row=i. Columns same on x. (Elements matching no ground value keep old row.)
Else: bucket by element.row (col, layer) from graph; list may contain empty buckets.
Layers duplicate path (no 3D flag): collects z values by `insert(-idx)` with idx = binarySearch result = -(ip+1), i.e. inserts at ip+1 (off by one; descending input would give unsorted list, an insert past the end THROWS: checked with the bundled Trove, z values met in the order 0,1 give ArrayIndexOutOfBoundsException, 1,0 gives [1,0], and 2,1,0 gives [2,0,1]). So duplicate coordinates plus a higher z met later cannot compile; no such board was found in 309 dumped boards (only one of them has several z values). Buckets by exact z equality. Duplicate coordinates themselves are COMMON (294 of 927 type/board pairs), so this path matters.
computeCoordinates (only if graph==null or duplicates; skipped for boardless): label = [if col>=26: char('A'+col/26-1)] char('A'+col%26) + (row+1).

### computeDoesCross
For edge pairs i<j sharing no endpoint position (all four distances >= 0.001): if segments intersect (det = xnm*ylk - ynm*xlk, |det|<1e-7 => no; params in [-eps,1+eps]) set both bits.

## 9. MeasureGraph (G/MeasureGraph.java). Order:
clearProperties; pivot; perimeter; innerOuter; extremes; majorMinor; corners; sides; phase; edgeOrientation; situation; centre. Types iterate Vertex, Edge, Cell.

### pivot
PIVOT on every vertex that is some vertex's pivot.

### perimeter
Repeat: start = uncovered vertex with smallest x (strict <, start min 1e6; first by id on ties); none -> stop.
follow(start): no edges -> single-vertex perimeter. Else first edge = incident edge minimising `atan2(dx, -dy)` (literally y=dx, x=-dy; strict <). Loop: add current; next = edge.other; i = position in next.edges (sorted list) of the first edge with the same two endpoint vertices (matched by endpoints, not edge id: G/Vertex.java:200, G/Edge.java:249; differs only with doubled edges); for n in 1..len: edge = next.edges[(i+n)%len]; break if its far end != previous. (degree 1: same edge, goes back.) Stop when vertex == start.
Then mark perimeter vertices covered, and every uncovered vertex inside the polygon covered (+inside).
After all: for pa from last down, remove perimeter pa if its first point is inside any other perimeter polygon.
pointInPolygon (crossing): j=n-1; for i: if (yi<py && yj>=py || yj<py && yi>=py) && (xi<=px || xj<=px): odd ^= xi+(py-yi)/(yj-yi)*(xj-xi) < px; j=i.
For each consecutive pair (cyclic): both vertices PERIMETER; their edge (if any) PERIMETER; edge.left PERIMETER **else if** edge.right.

### innerOuter
PERIMETER elements -> OUTER. Face with any perimeter vertex -> OUTER+PERIMETER. Edge with both ends perimeter and (left or right null) -> OUTER+PERIMETER. Face with any edge lacking left or right -> NULL_NBOR. Everything not OUTER -> INNER.

### extremes (per type, tol 0.01, over element centres)
LEFT x-minX<tol; BOTTOM y-minY<tol; RIGHT maxX-x<tol; TOP maxY-y<tol (min/max init +-1e6).

### majorMinor
Faces with max vertex count MAJOR, others MINOR.

### corners
Per perimeter (cyclic, n vertices): if n<6 all CORNER+CONVEX. Else
```
score[i] = sum_{k=1..3} d/k, d = distanceToLine(p[i], p[i-k], p[i+k]); if clockwise(p[i-k], p[i], p[i+k]) d=-d
clockwise(a,b,c) = ((b-a) x (c-a)) < 1e-7          // (x1-x0)*(y2-y0)-(x2-x0)*(y1-y0); collinear counts as clockwise
one smoothing pass from old values: s[i] = (4s[i]+s[i+1]+s[i-1])/6
convex: keep all; drop i if s[i] < 0.320 || s[i] < s[i-1]-0.001 || s[i] < s[i+1]-0.001
  then for n = keep.nextSetBit(0).. (LIVE iteration: newly set higher bits are visited too):
       if s[n-1] >= 0.95*s[n] set n-1;  if s[n+1] >= 0.95*s[n] set n+1
  kept -> CORNER|CORNER_CONVEX
concave: keep all; drop if s[i] > -0.25 || s[i] > s[i-1]+0.001 || s[i] > s[i+1]+0.001; no expansion; kept -> CORNER|CORNER_CONCAVE
```
Thresholds are absolute in graph units.
Propagation, per CORNER vertex in id order (concave = has CORNER_CONCAVE; "kind" = CONCAVE if concave else CONVEX):
- for edge whose other end is CORNER: edge CORNER+kind; its left face (else right face) CORNER+kind; singleEdge=true.
- if not singleEdge: for each incident PERIMETER edge: edge CORNER+kind; if concave: every vertex.face with exactly 1 perimeter vertex gets CORNER+CONCAVE; else edge.left (else right) gets CORNER+CONVEX.

### sides
mid = mean of all vertex positions. For each perimeter, for each index `from` that is CORNER: to = next corner index (walking forward, may wrap the whole loop); run=to-from; avg = mean of the run+1 points; dirn = ((int)((a + arc/2)/arc)+16)%16, arc=2pi/16, a=atan2(avg-mid) normalised to [0,2pi].
0:E 4:N 8:W 12:S; 1..3:NE; 5..7:NW; 9..11:SW; 13..15:SE (the odd-looking conditions `dirn > dirn/4` reduce to this). All run+1 vertices get the SIDE bit (accumulates).
Then: for each CORNER vertex, per side it has (order N,E,S,W,NE,SE,SW,NW): edges to vertices also having it get it; all its faces get it. Then EVERY vertex ORs all its side bits into all its incident edges and faces.

### phase (per type, if non-empty)
```
while some element has no phase (take first by id): 
  set PHASE_0; deque=[start]; visited(local)
  while deque: g=pop_front; if visited skip
      used = set of neighbour phases (each nbor contributes its lowest set phase)
      p = first of 0..3 not in used, else 4; SET bit p (bits are OR-ed, never cleared)
      visited
      for nb in g.nbors(): if !visited: if |phases among nb.nbors()|>1 push_front(nb) else push_back(nb)
```
nbors: Vertex = other ends in vertex.edges order; Edge = vertexA.edges then vertexB.edges excluding self; Face = otherFace over face.edges. `phase()` reads the lowest set bit.

### edgeOrientation
dir = 16-sector of atan2(vB-vA) as above. 0,8: AXIAL+HORIZONTAL; 4,12: AXIAL+VERTICAL; 1..3 or 9..11: ANGLED+SLASH; else ANGLED+SLOSH.

### situation (row/column/layer/label), per type in order, skipping empty
bounds = bbox of that type's centres; unit = (w+h)/2/sqrt(n).
- Vertex and Cell: row theta: try 0,15,30,45,60 deg, keep strictly smallest error (break if error<0.01, which is unreachable since error>=0.01*buckets); re-cluster rows with best; column theta: bestRow + 90,105,120 deg, same; re-cluster.
- Edge: no search; reuses the best (row,col) thetas of the Vertex pass (initial array {0,0.5} if there was none).
- then layers.
cluster(dim, theta):
```
Row: a=(x0+w/2, y0-h)   Column: a=(x0-w, y0+h/2)     b = a + w*(cos th, sin th)   (both use WIDTH)
score = distanceToLine(centre, a, b)   (Layer: z)
stable sort ascending; new bucket when none or |score - bucket.mean| > 0.6*unit; mean = running total/count
assign bucket index as row/col/layer
error = sum over buckets of (mean - LAST item score)^2 / size   (QUIRK: `=` not `+=`)  + 0.01*nBuckets
```
Theta in radians = angle/180.0*PI.
TRIG TIES: symmetric boards give two angles with equal error, and then the last bit of `Math.cos`/`Math.sin` picks the winner. Ludii calls `Math`, never `StrictMath`, and on this Mac (arm64, JDK 25) the two differ in about 6% of random angles each for sin and cos, including thetas used here (0+120, 30+90 deg); atan2 and tan were identical in 3 million samples. Effect on 309 boards: StrictMath (fdlibm) values change the cell columns, labels and duplicateCoordinates of math/graph/Wagner; `Math` values match all. Whether Java on another CPU gives the same `Math.sin` bits is unknown.
Labels: distinctLayers = any two consecutive elements differ in layer.
```
c=col; s = char('A' + c%26)
while c>=26 { c/=26; s = char('A' + c%26 - 1) + s }     // differs from computeCoordinates for large cols
s += row+1; if distinctLayers: s += "/" + layer
```
If a label repeats within a type, graph.duplicateCoordinates[type]=true.

### centre (per type)
P = elements with PERIMETER **only if the type has < 100 elements**; C = elements with CORNER. d(a) = sum of squared 2D distance to each of P, then each of C (an element in both counts twice). min starts at 1,000,000 (G/MeasureGraph.java:962). CENTRE = all with |d - min| < 0.0001; if every sum is >= 1e6 nothing is CENTRE. (The bbox midpoint computed beforehand is unused.) If P and C are empty, EVERY element is CENTRE.
`Topology.centrePoint()` = mean of centre cells, else (0.5,0.5) (used for symmetries only).

## 10. Distances
### preGenerateDistanceTables(type) (non-boardless only): distanceToCentre (seeds=centre), ToCorners (seeds=corners), ToSides (seeds=perimeter)
dist=-1. For seed in list order: dist[seed]=0; mark seed as starting point; level BFS from seed over `.adjacent()` (Edge: its neighbour list): skip if it is this seed or an earlier seed, or if 0<dist<=currDist; else dist=currDist, maxDistance=max(maxDistance,currDist), enqueue its adjacents. maxDistance starts at -1 (T/Topology.java:1386), so if the seeds reach nothing every other site gets 0. Finally every -1 -> maxDistance+1. QUIRK: maxDistance is the max of all tentative assignments, including values later lowered, so it can exceed the true final max. No seeds -> all 0. Type with no elements -> no table.

### distanceToOtherSite(type, relation) and element.sitesAtDistance
Computed if game flags have, in priority order, StepAdjacent else StepAll else StepOff else StepDiagonal else StepOrthogonal distance (one table per type; later calls return if present; the SitesDistance/CountSteps ludemes set the flag, default relation Adjacent). It runs in initContainerAndParameters, and again for the board in **Game.setMetadata** (Game.java:344, 412-451, not Game.create) with flags recomputed to include the metadata; that second pass only fills a type whose table is still null.
BFS from each element over adjacent/neighbours(All)/diagonal/off/orthogonal; unreachable = 0; self = 0.
QUIRK: maxDistance is computed by scanning others in index order with `if maxDist < d { maxDist += 1 }` (increments by ONE, not to d), so it can be less than the true maximum and sitesAtDistance is TRUNCATED. sitesAtDistance[0]=[self]; [k]= elements with distance k in index order, k<=maxDist.
`(sites Distance ...)` without a step move reads sitesAtDistance over [min..max] (empty if min >= len) whatever its own relation says; with a step move it runs its own BFS (SitesDistance.java ~100).

### distanceToRegions[region][site] (container 0, Cell boards use cells else vertices; used by AI heuristics)
Per equipment region: static only (every RegionFunction of the right type and static, else null); multi-source BFS on adjacent, unreachable 0.

### Not rule-relevant
pregenerateFeaturesData (sortedOrthos with placeholders), symmetries (Container.createSymmetries with 24, then 5, then 7): features/AI only.

### shortestWalk(type, origin, target) (Topology ~2550): BFS producing StepType F/L/R
Start facing = supportedOrthogonal[0]. FIFO queue of (site, facing, path). For head: try F (facing); then for i in 1..=len(ortho)/2: right i times (each turn = right() repeated until in supported list) then left i times; "to" = last same-type step in steps(type, site, dir.abs). If to not reached: enqueue with path + i*R (or L) + F, mark reached; On reaching target its path is recorded; a hit on the F try exits the whole search, a hit on an R/L try only exits the i-loop (the search then drains the queue; target stays marked so the result is unchanged). The right turn is tried before the left for each i. origin==target or out of range -> [].

### (sites Walk) (SitesWalk.java)
from==OFF -> empty. orthogonal = supportedOrthogonal(type); start directions = all of them if rotations else just [0]. For each start dir, each step list: F: to = last same-type step's target of steps(type,loc,dir.abs); none -> abort that walk; R/L: rotate until in orthogonal. Final locs collected (region = set, ascending).

## 11. Sides regions (functions/region/sites/side/SitesSide.java)
useCells = type==Cell || (type==None && defaultSite!=Vertex) (preprocess replaces None by defaultSite, then Cell vs else Vertex). Direction form: sides(type)[compass]. Role Shared -> outer(type). Player/role form: dirn = players[pid].direction; none or pid out of range -> empty. Results are bitset regions (ascending site order). preprocess precomputes `sides.get(direction)` whenever the index is static, which with a constant player/role (direction==null) would NPE; shipped .lud files only use the compass form.

## 12. Tracks (C/board/Track.java)
Fields: name (default "Track"), owner = owner ?? role.owner ?? 0 (Shared/Each etc. => 0), looped=false, directed=false. trackSteps form is ignored entirely (elems stay null). buildTrack runs in Game.create (after equipment), only parses strings if board default is Cell or Vertex.
String form "0,N3,E,12,End": split ","; first must be all digits.
- all-digit token: push that site (current = it, or none if >= count)
- "End": push -2 (current unchanged)
- else: direction = token with all digit chars removed; size = int(token[len(direction)..]) if lengths differ (digits must be trailing); direction = first of topology.supportedDirections(type) whose uniqueName == direction (else error). radials = radials(type, current, dir.abs) fetched once; for each radial (sorted), for idx 1..len (and idx <= size if given): push site, current=site.
Bump compression over the int list t:
```
cnt=0; for i: if i==last || t[i]!=t[i+1] { out(t[i]), bump=cnt, cnt=0 } else {cnt++, hasBump=true}
```
(no merging across the loop seam).
Elem{site, prev, prevIndex, next, nextIndex, bump}, -1 for none. n=len(out):
| case (tested in order) | prev | next |
|---|---|---|
|i==0 && looped|out[n-1], n-1|out[1],1|
|i==0|none|out[1],1|
|i==n-1 && looped|out[i-1]|out[0],0|
|i==n-1|out[i-1]|none|
|directed|none|out[i+1]|
|else|out[i-1]|out[i+1]|
(n==1 crashes). internalLoop: only if !hasBump: any site (incl. -2) occurs twice. siteIndex(site) = first index or -1.
trackIdx = position in board.tracks. ownedTracks[p] has length players.size()+1 = playerCount+2, so p runs 0..=count+1 (Equipment.java:582, Players.java:99-109), tracks with owner==p in order; owner beyond -> empty. It is set only if the board has tracks, else null.
There is no region-based track form: the constructors take Integer[], String or TrackStep[] (ignored) only. A string track on a board whose default is Edge leaves the elems null and crashes on use.

## 13. Custom boards
### SurakartaBoard (C/board/custom/SurakartaBoard.java): default Vertex, loops=?, from=1
After normal createTopology: compute rows/cols; dim0=#rows-1, dim1=#cols-1; default loops: Square (min(dim0,dim1)-1)/2, Triangular dim0/2. rows=dim0+1, cols=dim1+1 (triangular: both dim0+1). For lid in 0..loops, loop=from+lid, build signed list (negate = corner marker; note -0 is not negative):
Square:
 1. col 0..cols-1: loop*cols+col, negated at col 0 and cols-1
 2. row 0..rows-1: cols-1-loop+row*cols, negated at ends
 3. col: rows*cols-1-loop*cols-col, negated at ends
 4. row: rows*cols-cols+loop-row*cols, negated at ends
Triangular: v=0,dec=cols; repeat loop times: v+=dec--. 
 run1: step 0..rows-loop-1: emit v (negated if step==0 or step>=rows-loop-1); v++
 run2: v=cols-1-loop; dec=rows-1; emit; v+=dec--
 run3: dec+=3; emit; v-=dec++
forward = for n: a=t[n], b=t[(n+1)%len]: push |a|; if a<0&&b<0 push |a| again (bump). Then reverse t and do the same -> backward.
Tracks "Track{loop}F", "Track{loop}B": looped, directed, owner 0, appended F then B per loop. style Graph.

### MancalaBoard (C/board/custom/MancalaBoard.java): default site VERTEX
(rows, columns, store=Outer, numStores=2, largeStack, track(s)). rows outside 2..6 throws. If store==Inner or numStores!=2: graph = Square(rows) generator (columns ignored). Otherwise union (connect=true) of, in this order: [leftStore], rows bottom..top each = Rectangle 1 x columns (a line of `columns` vertices on Vertex use) shifted by y=0,1,..,rows-1, [rightStore]; stores omitted if store==None. Stores are single-vertex graphs; numbers are Java float literals widened to double:
| rows | left (x,y) | right: point, then shift |
|2|(-0.85f,0.5)|(cols,0.5) shifted (-0.15f,0)|
|3|(-1,1)|(cols,1) shift 0|
|4|(-0.9f,1.5)|(cols,1.5) shift (-0.1f,0)|
|5|(-1.0,2.0)|((float)(cols+0.1),2.0) shift (-0.1f,0)|
|6|(-0.9f,2.5)|(cols,2.5) shift (-0.1f,0)|

## 14. Other containers
Board/Boardless style: Board use default Cell; values[] => deduction puzzle (ranges default 0..0 for missing types, tracks not stored). Boardless: Square -> RectangleOnSquare(dim or 41), Hexagonal -> HexagonOnHex(dim or 21), Triangular -> TriangleOnTri(dim or 41); Cell; isBoardless => skips crossReferencePhases, layers, coordinates, distance tables (measure still full).

Hand(role, size=1), Dice(d|faces|facesByDie|from, role=Shared, num, biased), Deck(role=Shared, cardsBySuit, suits, cards): topology = 1 x numLocs rectangle grid (RectangleOnHex if board numEdges==6, OnTri if 3, else OnSquare); cell i index = face.id + beginIndex (global site), centroid = face centre (x=i+0.5 on square), row 0, col i, labels A1,B1,...; vertices are not registered; no relations/trajectories. Vertex/Edge lists empty.
QUIRK: Hand takes only the first numLocs faces (C/other/Hand.java:117), but Dice and Deck take ALL faces of the grid (C/other/Dice.java:270, Deck.java:385). `RectangleOnTri(1,n)` has 2n-1 faces (the n upward ones first at x=i+0.5, y=0.2887, then the n-1 downward ones at x=i+1, y=0.5774), so on a board with numEdges==3 `(dice num:3)` makes a container of **5** sites (run in Java: sitesFrom, containerId and totalDefaultSites all count 5) while numLocs stays 3. None of the 161 shipped dice games hits this. Hex cells are at x=i*1.7321, y=0.
Names (in constructors): "Hand{o}"/"Dice{o}"/"Deck{o}" with o=role.owner (Shared/Neutral 0). Hand role Each leaves name null.
Dice: numFaces = d ?? faces.len ?? facesByDie[0].len ?? 6; faces[die] = facesByDie | faces repeated | from(default 1)..from+n-1.
Deck: numLocs=1; type Hand; cardsBySuit default 13 (or cards.len), suits 4; no cards: values=ranks=trumpRanks=trumpValues=1..n, types=CardType.values()[1..n]. generateCards: for suit 1..suits, for j: Card "Card{k}" (k counts across decks), suit index 1-based.

## 15. Equipment.createItems (game/equipment/Equipment.java)
ItemType order: Container(board), Hand, Fan, Dice, Hints, Regions, Map, Dominoes, Component. Items are stably bucketed by this order (declaration order within a type; Decks have type Hand).
components[0] = Piece "Disc" Neutral (empty). Then per item:
- Containers:
  - role Each (hand-type): clone per player 1..N: name (null->"Hand") + pid; role=Pid. 
  - Dice: `multiDiceSameOwner` compares `owner()` which is still -1 for everything at this point (ownerID is set in create()), so **any second Dice merges into the first Dice container regardless of role**. Die components "Die{k}" (k global across all dice, from 1) appended with that definition's faces. On merge the container at that index is REPLACED by Dice(d=numFaces, facesByDie=new def's faces, role=new def's role, num=old.numLocs+new.numLocs): name and role come from the LAST definition, and its getFaces() holds only that definition's faces; the Die components keep their own faces and their own definition's role (run in Java: P1 num:2 d:4 + P2 num:3 d:6 -> one container Dice2/P2 with 5 sites, Die1-2 owned by P1 with 1..4, Die3-5 by P2 with 1..6). biased dropped on the container.
  - Deck: add, append generated cards to components immediately.
  - others: add (a hand still unnamed, e.g. role All, -> "Hand{owner()}" = "**Hand-1**", because owner() is -1 until create(); Equipment.java:381).
  - If deduction puzzle: after EVERY container, if cellRange.max != 0 add Pieces "n" (P1) for n=min..max. The container is cast to Board first (Equipment.java:393), so a hand or dice in a deduction puzzle throws ClassCastException.
- Component (type Component): role Each -> clone per player 1..N (null name -> Java class simple name), role = player. Else null name -> className + owner() (= "-1").
- Dominoes: append generated.
- Regions, Map: collected in order. Hints: where/values truncated to min length, stored by type (a later Hints of same type replaces).
If only the empty component and not a deduction puzzle: add "Ball{p}" owned by Pp for each player.
Then initContainerAndParameters; container.create (ownerID = N+1 for Shared/All else role.owner; NOBODY=0), component.create, regions, maps; set trackIdx and ownedTracks.
No Board item -> error. Game with no equipment: 3x3 square cell board.

Game.create afterwards, for components i>=1: tile with numSides==OFF(-1) gets cells[0].edges.len. Name suffix: if players!=1 and name lacks "Domino"/"Die" and (role Neutral or **role.owner()** 1..16): name += role.owner(). This is RoleType.owner(), NOT Component.owner(): Shared, All and Each are 0 there (Team1 is 1, Team2 is 2, ...), so a Shared piece "Z" stays "Z" although its component owner is N+1 (Game.java:2553-2560; run in Java) ; if players==1: only Neutral gets "0". (So default "Ball1" becomes "Ball11"; Neutral gets "0".) Then tracks built, maps computed, player facing directions copied onto components with owner==pid, dice/deck lists, ..., component index = position; name->component map (later duplicates win).
At start, each Dice container places "Die1".."Die{numLocs}" into its cells (numbering restarts per container; only matters if several dice containers existed).

### initContainerAndParameters
index=0; for e, cont: createTopology(beginIndex=index, numEdges=containers[0].topology.numEdges) ; then for each type: computeRelation, computeSupportedDirection, property lists, rows, columns, [!boardless: phases xref, layers, coords, distance tables], step distances, doesCross. cont.index=e; index += e==0 ? max(#cells, #defaultSite elements) : numSites.
- totalDefaultSites = sum of numSites().
- M = max(#cells0, #default0). sitesFrom[0]=0, sitesFrom[1]=M, then +numSites each.
- offset[g] = local index; length M + sum of other containers' cells.
- containerId[g] = container of global index g (same length). (With one container it is all zeros.)

## 16. How these notes were checked
A Python port written from sections 1-10 only (steps, directions, radials with opposites and distinct lists, MeasureGraph properties, labels, relations, supported directions, rows/columns, distance tables, sitesAtDistance) was compared with a dump from live Java, list order included, over 309 distinct boards of shipped .lud files (the first 461 of a varied list of 532; at most 420 elements per type): no difference, given Java's own `Math.sin`/`cos` values (see TRIG TIES in section 9). A port of section 12 rebuilt 105 of 105 plain track definitions exactly, bumps included; 31 more (site ranges, options, defines) were not tried. Mancala vertex positions (section 13) matched exactly on 7 boards. NOT run against Java: boardless boards and the 3D-flag rows/columns path (none in the sample), layers, doesCross, symmetries, shortestWalk, SitesWalk, boards above 420 elements, Surakarta loops, `(random ...)` directions; these were compared with the source by eye.
