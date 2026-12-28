# Ludii value functions (Core/src/game/functions, non-graph): implementer notes

Paths are relative to `Core/src/` unless stated. `F/` = `game/functions/`. Line numbers are real source lines.
Classes marked unused in the language scope are omitted or only named.
**[ran]** marks a claim confirmed by an independent checker in live Java (ludii-ref.jar, small made-up games, expressions built with `Compiler.compileObject`); everything else is from source reading.

## 0. Global rules

### 0.1 Constants (Common/src/main/Constants.java)
OFF=-1 (:83), UNDEFINED=-1 (:89), END=-2, INFINITY=1_000_000_000 (:92), NOBODY=0, NO_PIECE=0, UNUSED=-4,
MAX_PLAYERS=16, MAX_DISTANCE=1000 (:50), MAX_SCORE=1e9, DEFAULT_ROTATION=0, DEFAULT_VALUE=0, DEFAULT_STATE=0, GROUND_LEVEL=0.
OFF == UNDEFINED, so any "== OFF" test also catches UNDEFINED.

### 0.2 Region = bit set (game/util/equipment/Region.java)
Every RegionFunction returns a `Region` backed by a ChunkSet (1 bit per site).
- `sites()` returns set bits in **ascending order, no duplicates** (:198-205). Whatever order/duplicates a function collects internally is lost when it wraps into `new Region(int[]/list)` (:118-160). A negative index would make the bit set throw.
- `count()`=cardinality; `nthValue(n)` = n-th set bit ascending (:235-245); add/remove/contains/union(or)/intersection(and)/remove(region)=andNot. `equals` = same bit set.
- `Region(count)` = bits 0..count-1 (:72-77).
- `Region.expand(region, topology, layers, type)` (:362-378): each layer adds `element.adjacent()` of every current site (snapshot per layer).
- `Region.expand(region, topology, layers, direction, type)` (:390-430): each layer iterates a snapshot of current sites; type Edge adds `edge.adjacent()` (direction ignored); else adds `to` of every `trajectories().steps(type, site, direction)` whose from/to site types match.
- int-array functions (`IntArrayFunction`) return plain `int[]`: order and duplicates DO matter there.

### 0.3 Evaluation context and caching
- Evaluation variables: from, to, between, site, level, value, player, region, hint, edge, pipCount, track, team. They belong to the Context of the play and last from one move to the next: after `(or (move Add ... (then (set Var "x" (to)))) (move Add (to 8 if:(is Occupied (to)))))` the second rule leaves `to` at 8, and `x` becomes 8 when the first kind of move is made [ran]. Each class below says which it sets and whether it restores. Missing restores are observable (later ludemes in the same eval see the leftover).
- `preprocess(game)` calls children's preprocess, resolves `SiteType` null -> `game.board().defaultSite()` (`SiteType.use`, game/types/board/SiteType.java:33-42; only where stated), and many classes then cache `eval(new Context(game, null))` if `isStatic()`. Int caches use sentinel OFF (-1): a static value that equals -1 is simply re-evaluated every time (same answer). Region caches return the **same object** by reference.
- **Static flags are not always honest: these read state yet report static when their arguments are** (none caches itself unless noted, but a caching parent such as `and/or/not/=/>`, `union/intersection/difference`, `expand`, `count Sites`, freezes them at the empty state the game has before its start rules):
  IsVisited, IsEnemy (IsEnemy.java:83-85), IsFriend (:76-78), IsPipsMatch (:140-144), all Different (sites form), TrackSiteMove and CountStepsOnTrack (internal-loop case; `(+ 100 (trackSite Move from:1 P1 steps:1))` keeps the answer for the empty board [ran]), **SitesAround with a type word such as Own or Enemy** (SitesAround.java:301-313; `(union (sites Around 0 Own) (sites {24}))` stays {24} whatever is on the board [ran]), and, caching themselves, IsHidden(/What) (IsHidden.java:151-152), SitesIncident with an owner, `>= > <= <` in deduction puzzles (1.19). IsMover/Next/Prev/Active/Triggered/Empty/Occupied and what/who/state/count are never static.
- A static-flagged value whose eval needs a trial is evaluated with `trial == null`, so it fails at game creation, not in play: `(trackSite FirstSite from:(last To))`, `(sites Start (piece <static>))` [both ran]. Same for `(sites Side P1)` [ran].
- Game preprocess order: components indexed (from 1), state initialised, equipment regions preprocessed, start rules, end rules, phases (game/Game.java:~2615-2645).
- `RoleType.toIntFunction(role)` (game/types/play/RoleType.java:190-196): if `role.owner() > 0` -> constant owner (P1..P16 **and Team1..Team16 -> 1..16**; static), else `Id(null, role)` (dynamic for Mover etc.).
- `RoleType.manyIds` = team roles (name contains "Team"), Ally, Enemy, NonMover, All, Friend (:160-174).
- `Player` ludeme: `index()` returns the given IntFunction or `Mover()` if null; `originalIndex()` returns the given one (may be null) (game/util/moves/Player.java:30-55).

### 0.4 PlayersIndices (other/PlayersIndices.java)
`players.size()` includes the neutral entry 0, so real ids are 1..size-1 and `size` is the "Shared/All" owner id.
`getIdPlayers(ctx, role, id)` (:315-):
| role | ids in order |
|---|---|
| All | **0..=size inclusive** (neutral, players, shared) (:323-326) |
| Enemy | 1..size-1 except mover (and except mover's team if teams) |
| Ally | teams only: team mates excluding mover; else empty |
| Friend | teams: all in mover's team; else [mover] |
| Mover/Next/Prev | that one |
| NonMover | **0**..size-1 except mover (includes 0) (:371-374) |
| TeamN | teams: members of team N; else [N] |
`getIdRealPlayers` (:20-) is the same with All and NonMover starting at 1; it maps P1..P16 to the number except **P10 -> 0** (bug, :106-108), Player -> context.player(), TeamMover.

## 1. Booleans

Base (`F/booleans/BaseBooleanFunction.java`): isStatic=false, autoFails=false, satisfyingSites=empty. Constants `true`/`false` are static.

### 1.1 Math / logic
See section 1.12.

### 1.2 all
**all Groups** (`all/groups/AllGroups.java`): `(all Groups [type] [dirs] [of:cond] if:cond)`; dirs default Adjacent; static=false.
```
save from,to,region; who = mover; cs = containerState(0)
sitesToCheck = of != null
   ? concat over i in 0..=players.size(): owned().sites(i) (keep site < numElements(type))
   : owned().sites(mover) (same filter)                                   // owned order, may repeat
for f in sitesToCheck, skipping f already in sitesChecked:
   from=f; to=f
   seed iff (of==null ? cs.who(f,type)==mover : of.eval)
   if seeded: from=f
     BFS in list order: for site in group (growing): dirs = dirnChoice.convertToAbsolute(type, element);
        for dir, for step in steps(type,site,type,dir): t=step.to
           if t in group: continue
           to=t; if (of==null ? who(t)==mover : of.eval) append
     region = Region(group)          // bit set
     if !If.eval: return false       // QUIRK: from/to/region NOT restored (:165-166)
     sitesChecked += group
restore; return true
```
**all DiceEqual**: `state.isDiceAllEqual()`. **all DiceUsed**: every `currentDice[h][d]==0` (:37-46). **all Passed**: `moveNumber >= players.count` && `context.allPass()`.
`allPass()` (other/context/Context.java:1311-1360; a match context delegates to its subcontext): 1 player -> lastMove.isPass. Else walk moves backwards: lastMover=state.mover, countInTurn=0, passFlag=false; for i in 1..=numPlayers: loop { if no more moves: return passFlag; if countInTurn>1 return false; m=next; if m.mover != lastMover { if !passFlag return false; lastMover=m.mover; countInTurn=0; passFlag=m.isPass; break } countInTurn++; passFlag=m.isPass }. Return true.
**all Different** (sites) `(all Different region If:)` (`all/sites/AllDifferent.java:56-89`): for site in region (ascending): set `site`; If false -> false; `w=containerState(0).what(site, board.defaultSite)`; if w already seen -> false (empty sites have w=0, so two empties fail). Restore site, true. static = both children static. satisfyingSites = all region sites when eval true.
**all Sites** (`AllSites.java:50-66`): same loop, only the condition. Restores `site`.
all Values: unused.

### 1.3 can Move (`can/CanMove.java:56-71`)
If `game.requiresVisited()`: take lastMove.fromNonDecision/toNonDecision, `state.visit` both, `moves.canMove(ctx)`, unvisit both. (Unvisit removes them even if they were visited before.) Else `moves.canMove`. static = moves.isStatic.

### 1.4 Deduction puzzles
State API: `cs.isResolved(site,type)`, `cs.what(site,type)` = the assigned value.

**ForAll** (`deductionPuzzle/ForAll.java:63-191`): saves to, **saveFrom = context.to() (bug, :66)**, hint, edge.
- type != Hint: for every element of that graph type in index order: from=idx; constraint false -> restore (from := saved **to**), false.
- type Hint: regions=`equipment.withHints(defaultSite)`, hints=`equipment.hints(defaultSite)`; for i < min(len): for each j in region i: nbEdges=0 (reset every j, so only the LAST vertex counts, :101-117), scanning all board edges containing vertex regions[i][j]: resolved -> nbEdges += whatEdge else allEdgesSet=false (flag not reset per j). After loop: if !allSet && hint!=null && nbEdges<hint: edge=hint else edge=nbEdges. from=regions[i][0] if len>0; to=regions[i][1] if len>1; hint=hints[i] if non-null; hintRegion = SitesCustom(region entries); constraint false -> restore, false.
Restore, true. (hintRegion not restored.)

**all Different (puzzle)** (`deductionPuzzle/all/AllDifferent.java`): exceptions = `excepts` | `[except]` | [] ; type null -> board default at eval; static=false. Evaluate exception values once. For each checked list, `history` empty: skip unresolved sites; w=what; `w==0 && !except(w)` -> false; `!except(w)`: seen -> false else record.
- with region: one list = region sites (empty -> true).
- without: every `equipment.regions()`: if regionTypes: for each area, each list of `convertStaticRegionOnLocs(area)` (skip null entries; for area AllDirections skip the list if `what(locs[0])==0`); else if region functions: each function's sites; else `sites()`.

**is Unique** (`is/graph/IsUnique.java:49-99`): type default Cell. Only regions with regionTypes. For each static list pair i<j: if both fully resolved and `what` equal position by position (len of set1) -> false.

**is Count** (`is/regionResult/IsCount.java:70-100`): region null -> false; what default 1. count = resolved sites with what==w; assigned = all resolved. false iff (assigned && count!=result) || count>result.

**is Sum** (`IsSum.java:77-146`): type default Cell, name default "".
- with region: sum of resolved `what`; false iff (all resolved && sum!=result) || sum>result.
- else: result evaluated once; hints = cellHints/vertexHints/edgeHints by type; every equipment region with `reg.name().contains(name)` and regionTypes: for each area: indexRegion=0; for each list: if `resultFn.isHint()`: hint=hints[indexRegion], re-evaluate result; same test; indexRegion++. (hint not restored.)

**is Solved** (`is/simple/IsSolved.java:43-75`): vars = `game.constraintVariables()`; constraints from phase 0's Satisfy moves. TempContext; set every unresolved var to value 0; true iff every constraint true on it (null constraints -> true).

### 1.5 is Hidden / is Hidden What
`(is Hidden [What] [type] at: [level:] to:P|Role)`; level default 0; whoFn = `RoleType.toIntFunction(To)` for Hidden but **`Id(null,To)` for HiddenWhat** (same value). site<0 -> false; cid=containerId[site]; return `cs.isHidden[What](who, site, level, type|default)`. Cached if static. (Who/State/Value/Rotation/Count variants unused.)

### 1.6 is Freedom / Within
**IsFreedom** (`is/component/IsFreedom.java:68-103`): pid = toPlace value or -1. For loc in region sites: steps to N, then S, W, E (type); true if any neighbour != pid with `what==0` and **vertex[neigh].layer==0** (reads `topology.vertices()` even when type is Cell, :95-96). Else false.
**IsWithin** (`IsWithin.java:47-81`): `(is Within piece [type] at:|in:)`; default region = [LastTo] (if LastTo is <0 the int-array is empty). owner = components[pid].owner; true if any of `owned().sites(owner,pid)` is in region.

`IntArrayFromRegion(int, region)` (other/IntArrayFromRegion.java:45-62): int form -> `[v]` if v>=0 else []; region form -> sites(); cached if static.

### 1.7 is Threatened (`is/component/IsThreatened.java:72-230`)
Constructor: if no site/sites/what -> region = `sites Occupied by:All`; `sites` -> that; `site` -> int; only `what` -> `WhereSite(what)` (the where-site of that piece).
`autoFail` is a thread-local flag; `autoFails()` returns it.
```
if autoFails(): false                 // every nested is Threatened is false while one is running
realSiteType = (type==Cell || (type==null && board.default!=Vertex)) ? Vertex : Cell
      // after preprocess type is non-null: type Cell -> Vertex, anything else -> Cell (used only by setSite)
if what != null:
   if what.eval < 1: false
   if context.recursiveCalled(): false
   owner = components[what.eval].owner
   for site in region (skip OFF):
      t = TempContext(ctx); t.state.setPrev(owner)
      t.containerState(containerId[site]).setSite(t.state, site, who=owner, what=what.eval(t), count/state/rotation/value = UNDEFINED, realSiteType)
      autoFail = true
      for enemy in players[owner].enemies():
         t.state.setMover(enemy); t.setRecursiveCalled(true)
         m = specificMoves ?? phases[t.state.currentPhase(enemy)].play.moves
         if m.canMoveTo(t, site): autoFail=false; return true
      autoFail=false                  // inside site loop
   false
else:
   sites = region; empty -> false
   cs = containerState(containerId[sites[0]])   // the first site's container for all
   for site:
      p = cs.what(site,type); skip if p<=0 or site==OFF
      owner = components[p].owner
      if state.next()==0 || state.next() > players.count: return false    // aborts whole call (:189-191)
      t = TempContext; setPrev(owner); setSite(... what=p, on t.containerState(containerId[site])); autoFail=true
      for enemy in enemies(owner): t.setMover(enemy); t.setNext(owner)    // recursiveCalled not set here
          m = as above; if m.canMoveTo(t,site): autoFail=false; return true
      autoFail=false
   false
```
No finally: an exception would leave autoFail set.

### 1.8 is Blocked (`is/connect/IsBlocked.java`)
`(is Blocked [type] [number] [dirs] regions|role|regionType)`; dirs default Adjacent; static regions built as in IsConnected (1.9). who = role value or mover.
Region lists: precomputed, else regions[] evaluated / static `regionTypes[0]` lists (empty lists dropped) / regions owned by role. number default = count of lists.
```
for from in lists[0] (ascending):
   others = copy(lists) without index 0
   group = [from] if cs.who(from)==who || cs.what(from)==0 else []
   n = 1; if n==number: return false          // checked even if group empty
   BFS over group with dirnChoice steps: add t not in group if who(t)==who || what(t)==0;
       for k = others.len-1 down to 0: if others[k] contains t: n++, remove k
            if n==number: return false        // test inside k loop
return true
```
(:186-268). The seed site itself is never tested against the other regions.

### 1.9 is Connected (`is/connect/IsConnected.java`)
`(is Connected [number] [type] [at:] [dirs] regions|role|regionType)`; at default `(last To)`; dirs default Adjacent; static=false.

**Precompute** (preprocess :446-545), first that applies:
1. regions[] all static -> list of their bit sets.
2. regionType -> lists of `convertStaticRegionOnLocs(regionType)` in order. **Empty lists are KEPT** (and count in `need`): the guard `regionToAdd.size() > 0` (:167, :500, also :607, :770) calls `ChunkSet.size()` = 64 x allocated words, 64 for a new empty set (Common/.../ChunkSet.java:987) [ran]. (is Blocked 1.8 uses an int list there, so it really does drop them, but only on its regionType path; an empty list from `regions[]` is kept by both, so `{(sites Left) (sites {})}` can never be connected and is always blocked [ran].)
3. role given -> table indexed by owner (0..players.size()-1): for each equipment region in declaration order append one bitset per region function, else one for its `sites()`. The Java condition is "all equipment regions static", but `Regions.isStatic()` always returns true (game/equipment/other/Regions.java:463-474, real body commented out), so **the table is always built at preprocess from an empty state, even for dynamic region functions**. A region owned by Shared (index players.size()) is out of range and throws.
Otherwise (dynamic) built at eval in the same way: regions[] eval, else owned regions with `owner()==playerRegion`.
```
from = at.eval; if from<0 || from>=numElements(type) -> false
who = containerState(0).who(from,type); if who<=0 -> false
playerRegion = role==null ? UNDEFINED : role.eval
L = region list (copy); need = number==null ? |L| : number.eval
group = [from] if (who==playerRegion || playerRegion==UNDEFINED) else []
n=0
for j = |L|-1 down to 0: if L[j] has from: n++, remove L[j]
                         if n==need: return true          // checked every iteration (:220-232)
visited[from]=true
for i over group (growing): dirs = dirnChoice.convertToAbsolute(type, element(site))
   for dir, step: t=step.to; if visited[t] continue; visited[t]=true
       if who == cs.who(t):
           for j = |L|-1 down to 0: if L[j] has t: n++; if n==need return true; remove L[j]
           group.append(t)
return false
```
Connectivity is by **who** (owner), not what. With role given and `from` not owned by that role's player, group is empty (only the region-containing-from test can succeed).

**satisfyingSites** (:554-735): [] unless eval true. Repeats the above collecting `FullLocation(from)` first then each added site (who computed with `type` field), no visited array (group-contains test, all neighbours of same who). As soon as need reached, `filterWinningSites` (:741-898): rebuild L and need; `min = copy(group)`; for i = last down to 0: rest = sites of min except i; if empty continue; flood from rest[0] through rest only (dirnChoice); single = |flood|==|rest|; n = number of regions in L (counted high->low, stop when n==need) that contain any site of rest; if single && n==need remove i from min. Result = min (order preserved).

### 1.10 is LastTo / In / integer predicates
- **is LastTo** `type`: `trial.lastMove().toType()==type`.
- **is In** (`is/in/IsIn.java:49-182,376-380`): site default `(to)`.
  - single site + region: `loc>=0 && region.contains(ctx,loc)` (contains is overridden by SitesPending, SitesToClear, SitesCustom and SitesEquipmentRegion (3.14); else eval().contains).
  - sites[] + region: for each: `loc==OFF -> false`; `region.eval.bitSet.get(loc)` (region re-evaluated per site). All must be in.
  - array form: each site value must occur in array.eval (no sign check).
  Static = sites and container static.
- **is AnyDie** v: without v the game cannot be made, since preprocess calls `valueFn.preprocess` without a test [ran]; v ∈ `state.currentDice(0)`.
- **is Even** `(v&1)==0`; **is Odd** `(v&1)==1` (two's complement, so -1 is odd). Cached if static.
- **is Visited** s: `state.isVisited(s)`. Note isStatic = site.isStatic but eval reads state (no cache, but parents may cache it).
- **is Flat** [s=(to)] (`IsFlat.java:50-73`): the guard is `s==OFF && s>=n` (never true; s=-1 crashes). vertex layer 0 -> true; else every Downward Vertex step target has `what!=0`.
- **is PipsMatch** [s=LastTo] (`IsPipsMatch.java:59-134`):
```
what=cs(cid[s]).what(s,Cell); what==0 -> true; not domino -> true
locs = component.locs(ctx,s,state(s),topology)
around=[]; for loc in locs: v=cs.valueCell(loc); for Orthogonal step to t not in locs:
      if !cs.isEmpty(t) && cs.valueCell(t)!=v -> false
      if cs.isOccupied(t): around.append(t)          // duplicates possible
if moveNumber > 1:
   ok=false
   for c in around: nb=[c]; for radial in Orthogonal radials(c): for k>=1: if step[k] in around: nb+=step[k]
                              (after each radial) if |nb|>2 -> return false; if |nb|==2: ok = countCell(nb0)==countCell(nb1)
   return ok                                          // false if around is empty
true
```
- **is SidesMatch** [s=LastTo] (`IsSidesMatch.java:56-227`): s==UNDEFINED false. ratio = |supportedAdjacentDirections(Cell)| / |supportedOrthogonalDirections(Cell)| (int). what==0 false; not tile true. n=numEdges; rot=cs.rotation(s)/ratio; terminus counts = component.terminus (or numTerminus repeated n times); colored[side][terminus]=path.colour for each path; then rot times rotate the side array right by one (new[i]=old[i-1]). For each `cell.orthogonal()` neighbour o holding a tile (same processing): i = index in supportedOrthogonalDirections of the first direction whose step from the cell reaches o; j=(i+n/2)%n; require `colored[i][k]==other[j][len-1-k]` for all k, else false. True.

### 1.11 is Line (`is/line/IsLine.java`)
`(is Line [type] len [dir] [through:|throughAny:] [Role|what:|whats:] [exact:] [contiguous:] [if:] [byLevel:] [top:] [throughHowMuch:] [isVisible:] [useOpposites:])`
Defaults (:148-177): dir Adjacent; through `(last To)`; exact false; if true; contiguous true; byLevel/top/isVisible false; useOpposites true. static=false.
Dispatch: `game.isStacking()` -> Stack; else deduction puzzle -> Puzzle; else Flat.

Radials: `topology.trajectories().radials(type, site).distinctInDirection(dir)`; `radial.steps()[0]` is the site itself; `radial.opposites()` is null or a non-empty list.

#### Flat (:184-534)
```
contiguous, throughnum (default 1) evaluated first
if throughAny: pivots = region sites (ascending); if what given, drop pivots whose what is not listed
else pivots=[through.eval]
for pivot p:
  p<0 -> return false
  origTo = to; to=p; if !cond: to=origTo; return false
  playOnCell = type==Cell (or null && default!=Vertex); p >= count of that type -> return false   // `to` stays p (:253-257)
  if isVisible && container[p] not a hand:
       covered = some element with same centroid x,y, higher index, what!=0  -> continue   (to stays p)
  whats = what-values | [cs.what(p)] if no role | all component indices owned by role player
  if cs.what(p) not in whats: continue            // `to` NOT restored (:321-322)
  len, exact evaluated
  for radial in radials:
     who = [what(p)]; count=1
     for k>=1: t=radial[k]; to=t
        (isVisible: covered t -> break; "upward neighbour" test below)
        if what(t) in whats && cond && visible: count++; record what(t) distinct
               if !exact && count==len && throughnum<=|who|: to=origTo; return true
        else if contiguous: break              // non-contiguous keeps scanning past gaps
     if radial.opposites != null && useOpposites:
        for opp in opposites:
           oc=count                             // forward count, not accumulated across opposites
           walk opp the same way (incl. early return when !exact && oc==len)
           if oc==len && throughnum<=|who|: to=origTo; return true      // also when exact
     else if count==len && throughnum<=|who|: to=origTo; return true
  to=origTo
return false
```
- `exact` only disables the early return; a line passes if a direction total equals len exactly.
- Non-exact: a line longer than len returns true at the moment count hits len. With len==1 no increment happens in-walk; the final equality tests succeed only if count stays 1.
- `throughnum` = number of distinct `what` values in the line; the `who` set accumulates over opposites of a radial.
- Empty pivot with no role/what: whats=[0], so lines of empties are possible.
- isVisible "upward" test: collect Upward neighbours of p (all, and occupied); for each walked t likewise (second walk over opposites does not add to the "all" list). t is invisible if |occupied(prev) ∩ occupied(t)|!=0 and equals |all(prev) ∩ all(t)|; on a successful step the lists shift prev:=t. (Lists for the pivot accumulate across pivots.)

#### Puzzle (:546-707)
through/throughAny as above (no throughnum, no isVisible). p==-1 false; to=p; cond; bounds; `!isResolved(p)` -> return false; whats = whatFn values else [what(p)]; p's what not in whats -> return false (these three returns leave `to`=p, :600-621). For each radial: count=1; walk while resolved (else break): match = what in whats && (whatFn==null || t != context.from) && cond. Same exact/contiguous/opposite logic as Flat (opposite count starts from count; useOpposites ignored; opposites==null -> count==len).

#### Stack (:718-1085)
p=through (throughAny ignored); UNDEFINED false. whats = [what(p) top] | role's components | whatFn. **len==1 -> true** (before anything else). cond is not evaluated on p, and byLevel never evaluates cond at all. `what(i,L)` = piece at level L; `h(i)`=sizeStack.

byLevel:
```
if h(p) >= len: level=h(p)-2; count=1; repeat len-1 times i=0..: if what(p,level-i) not in whats break; count++; (!exact && count==len -> true)
                if count==len -> true
L = h(p)-1; L<0 -> false
for radial:
 (A horizontal) count=0; for k>=0 (includes p): t=radial[k]; h(t)<=L break; what(t,L) in whats ? count++ (!exact&&count==len -> true) : break
   if opposites: for opp: oc=count; k>=1 same test; after: oc==len -> true      else count==len -> true
 (B descending) count=0; d=0; for k>=0: if L-d==-1 continue; t; if h(t)<=L-d break; what(t,L-d) in whats ? count++,d++ (early return) : break
   if opposites: d=1 (once); for opp: oc=count; k>=1: if h(t)<=L+d break; what(t,L+d) match ? oc++,d++ (early) : break
                        after each opp: **count**==len -> true (not oc; :903)          else count==len -> true
 (C ascending) count=0; d=0; for k>=0: h(t)<=L+d break; what(t,L+d) match ? count++,d++ : break
   if opposites: d=1 (once); for opp: oc=count; k>=1: if L-d==-1 continue; h(t)<=L-d break; match ? oc++,d++ : break
                        after: oc==len -> true                                      else count==len -> true
false
```
d is NOT reset between opposite radials.

not byLevel:
```
found(t) = top ? topWhat(t) in whats : any level of t in whats
if !found(p) -> false
for radial: count=1; k>=1: to=t; if found(t)&&cond: count++ (!exact&&count==len -> true) else break
   if opposites: for opp: oc=count; k>=1 same; (to=t); after: oc==len -> true      else count==len -> true
false
```
`contiguous` ignored (always break); `to` is **never restored** in the stack path.

#### satisfyingSites (:1423-1595)
Own simpler algorithm (never stack-aware): [] unless eval; pivots as Flat; per pivot: p==-1 / cond false / out of bounds -> return []; whats as Flat; p not matching -> continue. Per radial: list cleared to [p]; count=1; contiguous walk (cond, what) collecting; early return when !exact && count==len; opposites (oc=count, list keeps accumulating across opposites; after each, oc==len -> return list); no opposites: count==len -> return. Else []. Ignores contiguous/throughnum/useOpposites/isVisible.

### 1.12 is Loop (`is/loop/IsLoop.java`)
`(is Loop [type] [surround:Role|{Roles}] [dirs] [colour] [start|regionStart] [path:])`. Defaults (:128-153): colour `(mover)` (a player id), start `(last To)`; regionStart = `SitesLastTo` only when both start and regionStart are null; path false; dirs Adjacent. `outer` = `topology.outer(type)` from preprocess. static=false.
```
from=start.eval; from<0 || >=numElements -> false
w=cs0.what(from); colour=colour.eval; w<=0 -> false
if component[w].isTile && path: tilePath()
around = [to for Adjacent dirs/steps from `from` if to not in outer
              && (surround==null || cs.who(to) in surround ids)]
for k = |around|-1 down to 0:
  group=[around[k]]                        // seeded unconditionally
  flood (FIFO): for site, for dir in Orthogonal(site), for radial in radials(type,site,dir), for j>=1:
        t=radial[j]; if t in group: continue (keep scanning the ray)
        if cs.what(t) != w:
             if surround==null || who(t) in surround: group+=t
             if t in outer: abort this k            // even if not added
             // continue along the ray
        else break ray
  if aborted: continue
  loop = orthogonal STEP neighbours of group sites that are not in group (dedup, discovery order)
  if any loop site has who != colour: continue
  walk: i=0, prev=0, explored=[]
    repeat: if loop empty: break
       s=loop[i]; if what(s)!=w: remove value s from loop; i=prev; continue
       n = first neighbour of s in dirs order that is in loop with what==w
       none: remove s from loop and explored; i=prev; continue
       explored.add(s); if |explored|==|loop| -> return true      // duplicates allowed
       prev=i; i=loop.indexOf(n)
return false
```
Consequence of the walk: once one step succeeds it can bounce back and forth forever, so **a candidate succeeds iff every boundary site is owned by `colour` and the boundary contains two dirs-adjacent sites whose what == w** (no real cycle check). This assumes s in dirs(n) whenever n in dirs(s); with a one-way direction set run the walk literally.

**tilePath** (:414-510): region = regionStart sites, else [start]. dirFn = relative Forward with RelationType Orthogonal. For from in region: queue=[from], origin=[from]; for idx over queue: site; comp=component[what(site,Cell)]; rot = (cs.rotation(site)*2)/topology.numEdges(); for each path of comp with colour==colour.eval: for side in (side1, side2) = ((path.from+rot) % numEdges, (path.to+rot) % numEdges) (component/tile/Path.java:112-125): d = dirFn.convertToAbsolute(Cell, cell, rotation=side)[0]; steps(cell,d) non-empty -> t=first.to: if origin[idx]!=t && t==from -> **true**; if origin[idx]!=t && what(t)!=0 && tile: queue+=t, origin+=site. False. (No visited set; a loop not passing through `from` would not terminate.)

**satisfyingSites** (:635-799): same search (no eval shortcut beyond eval true; tile path -> []); for the first enclosed candidate (highest k) return `filter(loop)` **without the colour/walk tests**. filter (:807-906): for i = last..0: rest=min\{i}; flood from rest[0] through rest where **each direction adds at most one neighbour (first) and after finding one the direction loop stops** (snake walk, :841-866); if flood covers rest and last-added site has a dirs-neighbour == rest[0]: remove i.

### 1.13 is Path (`is/path/IsPath.java`; graph "path" games)
`(is Path type [from:] who|Role length:(range) [closed:])`; from `(last To)`; closed false; from==OFF false; dispatch on the written type. `p` = who; min/max = `range.min/max(ctx)`; "owned" = `cs0.who(x,type)==p`.
`scc(start,v1,v2)` (:559-658): recursive Tarjan (skip parent) over owned neighbours: Cell -> adjacent cells owned; Vertex -> adjacent vertices (!= self) owned; Edge (vertex graph) -> other endpoints of all owned edges in edge-index order. Result = size of start's component if it contains v1 and v2, else 0; that component's members = `T`.

**Edge** (:121-231): e=edge[from], v1=vA, v2=vB; sc=scc(v1,v1,v2).
- closed: adj = owned edges; E = owned edges with both ends in T.
  if min==max { if sc==|E|==min -> true } else if max>2 && sc<=max { if sc==|E| && sc>2 -> true }.
  if |E|>sc: path=search(v1->v2); d=1; i=v2; while path[i]!=i {d++; i=path[i]}; if min==max && d==min -> true; if max>2 && d<=max -> true.
  search (:677-728): Dijkstra-like, `PriorityQueue<Integer>` ordered by **vertex index** (not distance), weight 1, skips the edge joining v1-v2, stops when v2 popped; visited once popped; `path[]` zero-initialised, path[v1]=v1.
- open: sc!=0 -> false. E=all owned edges. sz = max (=min if equal). a=dfsDepths(v1,parent v2), b=dfsDepths(v2,parent v1) from edge e; len=(|a|-1)+(|b|-1)+1; V = union of visited edges. true if (min==max && len==min && |V|+1==len) || (max>min && len<=max && |V|+1==len).
  dfsDepths(prevEdge, v, depth) (:848-888): if depth==2*sz return; for owned edge i (ascending) != prevEdge touching v: V+=i; recurse(edge i, other end, depth+1). Then depths+=depth.

**Cell** (:241-392): v1=from; v2=first adjacent owned cell, else 0 ("isolated"). isolated && closed -> false; isolated && open && min==max==1 -> true. sc=scc(v1,v1,v2). N = owned adjacent cells.
- closed: if min==max { sc==min -> true; if min<sc: any n in N with d=cyc(n), d==min && d>2 -> true } else if max!=0 { sc<=max && sc>2 -> true; if sc>max: any n with d<=max && d>2 -> true }.
- open: sc!=0 -> false; **max>0 -> true**; (remaining code only for max<=0: |N| in 1..2 else false; |N|==1: walk(0,from,v1)+1==min; |N|==2: walk(1,from,n0)+walk(1,from,n1,parent n0)+1==min.)

**Vertex** (:401-535): same setup on adjacent vertices; isolated && open && (min==1 **||** max==1) -> true. closed: min==max { sc==min -> true; sc>min: cyc search d==min && d>2 } else if max>min { sc<=max && sc>2 -> true; sc>max: d<=max && d>2 }. open: sc!=0 false; **max>min -> true**; |N| not in 1..2 -> false; if min==max: |N|==1: walk(0,from,v1)+1==min; |N|==2: walk(1,from,n0)+walk(1,from,n1,parent n0)+1==min. else false.

`cyc(n)` = dfsCycle(index=1, start=from, present=n, parent=-1, minDepth=INFINITY) (:749-828). Arrays `visits[]`, `idx[]` are **shared across all n** and never reset:
```
deg = vertices[present].adjacent.size()      // vertices even in Cell mode
if ++visits[present] > deg return index
if minDepth==3 return 3
if idx[present]==0: idx[present]=index;  ni=idx[present]
if start==present && minDepth>index: return index+1
Cell: for adjacent c != parent, owned: dfsCycle(ni+1, c, parent=present)        // result ignored
Vertex: for owned adjacent u: if ni==1 && u!=start && u!=present: dfsCycle(ni+1,u,present)   // result ignored
return ni+1
```
`walk(index, start, present, parent=-1)` (:906-955): if index==2*min return index; N=owned neighbours of present (Cell via whoCell); |N|>2 -> INFINITY; empty -> index; first n != parent && n != start: return walk(index+1,start,n,present); return index.

### 1.14 is Pattern / PyramidCorners
**is Pattern** `(is Pattern {StepType..} [type] [from:] [what:|whats:])` (`is/pattern/IsPattern.java:80-177`): from default LastTo; from<=OFF false; graph = topology of from's container; cs = container **0**; from>=numElements false. whats = evaluated list, else [what(from)] (0 -> false). For startDir in supportedOrthogonalDirections (order): cur=from; if what(from)!=whats[0] return false; wi=1 mod n; for step: F: to = `to` of the last step in steps(cur, dir) with from/to same site type, UNDEFINED if none; fail if UNDEFINED or what(to)!=whats[wi]; cur=to, wi++ mod n. R/L: dir = dir.right()/left() repeated until supported. All steps ok -> true. False.
satisfyingSites (:286-391): same, accumulating from + each F target (duplicates kept); a failed direction clears the whole list.
**is PyramidCorners** (`IsPyramidCorners.java:69-165`): pivots = froms sites, else [LastTo]. Per pivot: out of vertex range -> **return false**. Four pointers start at pivot, directions DNW,DNE,DSW,DSE. Repeat: for i in 0..3: steps must be exactly 1 (else stop searching), advance, id[i]=what. After the round, if all four ids equal, != -1, still searching, and == what(pivot) -> true. Then the same with UNW,UNE,USW,USE from the pivot. satisfyingSites always empty.

### 1.15 is <player>
- Active p: p==0 || p>players.count -> false; `context.active(p)`.
- Enemy p: p==0 false; teams: p not in mover's team; else p != mover (true also for Shared ids).
- Friend p: teams: p in mover's team; else `p==mover || mover==players.size()`.
- Mover/Next/Prev p: `p == state.mover()/next()/prev()`.
- Triggered "event" p: `context.active(p) && state.isTriggered(event,p)` (`is/triggered/IsTriggered.java`).
Role forms use `RoleType.toIntFunction`.

### 1.16 Graph-theory predicates (all on Edge pieces, via `(last To)`; LastTo==OFF -> false)
p = who; if p==0: p = what at edge[lastTo], or 1 if 0.
- **is Tree** (`is/tree/IsTree.java`): union-find on vertices over owned (what==p) edges; see 1.17.
- **is SpanningTree**: union-find, edges index high->low; cycle -> false; true iff number of edges == |V|-1.
- **is CaterpillarTree**: spanning tree check (low->high, one root), then backbone = owned edges whose both endpoints have owned degree>1; `backbone.nextSetBit(0)` (throws if empty); dfsDepths both ways over backbone (cap |V|*2); true iff path length == |backbone|.
- **is RegularGraph** `(who [k:|odd:|even:])`: k default 0 => degree of first vertex (index order) with degree>0. Every vertex (isolated ones too) must have that degree. Then odd -> deg%2==1; else even -> deg%2==0; else true.

### 1.18 is Related / Repeat / Cycle / simple
- **is Related** rel [type] siteA (siteB|region): cached if static. Cell type: any st with `cell[st].<rel>.contains(cell[siteA])`. Vertex: st among siteA's rel list. Edge: Adjacent/All/Orthogonal -> st among edges of vA or vB (includes itself); Diagonal/OffDiagonal false. rel lists: adjacent/diagonal/neighbours(All)/off/orthogonal. siteA<0 throws.
- **is Repeat** [PositionalInTurn|SituationalInTurn|Positional(default)|Situational]: Positional -> `trial.previousState().contains(state.stateHash())`, Situational uses `fullHash()`; InTurn variants use `previousStateWithinATurn()`.
- **is Cycle** (`IsCycle.java:37-69`): n=players.count^2; needs previousState.size>=3n; the last n hashes (read backwards) must equal the preceding n and the n before that.
- **is Full**: `containerState(0).emptyRegion(defaultSite)` empty. **is Pending**: `state.isPending()`.
- **is Empty [type] s**: s<0 false; cid = s<containerId.len ? containerId[s] : 0; cid==0 && s>=numElements(type) false; `cs.isEmpty(s,type)`. **is Occupied**: s<0 || s>=containerId.len false; `what(s,type)!=0`.
- **is Decided "x"**: `state.isDecided()==voteStringId(x)`; **is Proposed**: `state.propositions().contains(id)`; ids registered in preprocess (`game.registerVoteString`).
- **is Target** (`is/target/IsTarget.java:89-193`): container (id|name, default 0), config int[], specificSite(s). Non-stacking: no specific: cells count must equal len(config), and for every element of default type `what==config[index]`; specific: lengths equal and `what(site_i)==config[i]`, else false. Stacking: no specific: for cells in order: if stack height != len(config) **stop (false)**; else all levels match -> true. specific: true if ANY listed site's stack matches.

### 1.17 Trees (continued)
- **is Tree** (`is/tree/IsTree.java:54-93`): LastTo==OFF false; union-find over edges index high->low with what==p; cycle -> false; else **true** (a forest counts; no connectivity requirement).
- **is TreeCentre** (`IsTreeCentre.java:53-155`): no OFF guard; siteId=LastTo (used as a **vertex** index). Edge set: if p==players.count+1: all edges with what!=0; if p<that: edges with who==p. Union-find (roots marked, itemsList = members); any cycle -> false. centre = 0; for first root i whose members contain siteId: build tree from `itemsList[i].nextSetBit(0)`, centre = descend from that root into the first child (ascending) whose subtree size > total/2, repeatedly. siteId==centre -> true. Else if degree(centre)==degree(siteId)==1 -> true. Else if an owned edge joins them: depth(siteId) == depth(centre) -> true, where depth(u) walks `u -> first unvisited neighbour` (ascending, a single path, not a max) over the component set, counting nodes. Else false.
(`find` treats parent -1 or self as root.)

### 1.19 Math booleans (`booleans/math`)
| class | eval | static/cache |
|---|---|---|
| And | left-to-right, short circuit | cached if all static |
| Or | left-to-right, short circuit | same |
| Not | !a; autoFails/autoSucceeds swapped | cached |
| If | cond ? ok : (notOk? notOk : false) | not cached; static if all |
| = / != ints | `==`; second operand may be RoleType | cached |
| = / != regions | sizes equal and A subset of B (set equality) | cached |
| >= <= < | ints | cached |
| > | `valueA.exceeds(ctx, valueB)`: default `a.eval > b.eval`; CountLiberties overrides with early exit | cached |
Deduction puzzles (`>= > <= <`): both operands are **site indices** (default type); if either unresolved -> true; else compare `what` values. This holds whatever the operand is: Slitherlink's `(< (count Groups Edge) 2)` compares the values on edge number |groups| and edge 2, not the count. If both operands are static the answer is precomputed on the unresolved board, so `(< 0 1)` and `(> 0 1)` are both true for ever [ran].
satisfyingSites: And concatenates children's lists (if eval); Or returns the first true child's.

### 1.20 no
**no Moves** (`no/moves/NoMoves.java:55-93`):
```
if role==Next:
   if autoFail: return false
   save prev, mover, next
   if !trial.over && context.active():            // active() = any-player-still-active check as implemented by Context
       setMoverAndImpliedPrevAndNext(next); setPrev(oldMover)
   autoFail=true; game.computeStalemated(context); autoFail=false
   restore prev, mover, next
return state.isStalemated(Id(role))
```
Only role Next recomputes; other roles read the stored stalemate flag. autoFail is a thread-local separate from IsThreatened's.
**no Pieces** (`NoPieces.java:79-178`): `(no Pieces [type] [Role|of:] [name] [in:])`; role default All when `of` null; whoFn = of or role-int. ids = `getIdPlayers(ctx, role, who)` (role null -> handled with the int). componentIds = ids whose name **contains** name. For pid in ids: seen={} ; for each location list in `owned().positions(pid)`: for loc (skip if type given and differs): site once per pid; skip if not in `in` region; cid = 0 when type given (realType=type), else containerId[site] (cid>0 -> Cell else default). Stacking: any level with who in ids (and what in componentIds) -> false. Else who(site) in ids and what matches -> false. True.

### 1.21 was Pass
`trial.lastMove().isPass()`.

Unused (skip): ToBool, all Values, is Acute/Obtuse/Reflex/Right/Crossing/LastFrom, Xor, IsHidden Count/Rotation/State/Value/Who. IsCaterpillarTree used only through options.

## 2. Ints

Base (`F/ints/BaseIntFunction.java:18-35`): isHint=false, isHand=false, `exceeds(c,o)=eval>o.eval`. IntConstant static.
"Cached" below = preprocess stores eval(new Context) when static (sentinel OFF).

### 2.1 board
- **ahead** `(ahead [type] site [steps:] [dir])` (`ints/board/Ahead.java:81-189`): steps default 1, dir default relative Forward. site<0 -> UNDEFINED. from = `context.from` (UNDEFINED -> lastMove.fromNonDecision), to likewise.
  - SameDirection (first relative dir): first supported direction d (topology order) whose radials from `from` contain `to` (k>=1).
  - OppositeDirection: first d whose radials from **`to`** contain `from`.
  - else d = convertToAbsolute(...)[0]; none -> return site.
  In the Same/Opposite case d may stay null when not found (next line would fail). Then for radials(site,d): if len > distance return radial[distance] (first such radial). Else return site. distance<=0 -> site.
- **arrayValue** `(arrayValue a index:)`, **regionSite** `(regionSite r index:)`: index<0 or >= len -> OFF, else element (region is ascending). Cached.
- **centrePoint** [type]: `topology.centre(type)[0]`.
- **column/row/layer** of:s: s<0 or >=numElements -> OFF else element.col()/row()/layer(). Cached.
- **coord** "A1" | row: column: : by label via SiteFinder (scans cells or vertices for the type; any other type -> OFF) or first element with (row,col); else OFF. String form is static.
- **cost** [type=Cell] at:|in: : sum of `element.cost()` over sites (cached only via static check which is always false).
- **handSite** role|player [site=0]: first container that is a hand with owner==player -> `sitesFrom[cid]+site`, else OFF. Cached if static. isHand=true.
- **id** `(id [name] Role)` (`Id.java:73-208`): role Player -> context.player(). Role only: Neutral 0; P1..P16; Team1..16 -> 1..16; TeamMover -> team of mover; Shared/All/Each -> players.count+1; Mover/Next/Prev; else OFF. name+role (roles Neutral, P1..P8, Shared, Mover, Next, Prev; else OFF): first component i>=1 whose name **contains** name and owner==pid, else -1. name only: first container with exact name (index i), else first component with exact name, else -1. Static only for Neutral,P1..P8,Shared,All,Each (also when a name is given). `IndexOfComponent` = the name-only lookup, static.
- **mapEntry** `([name] key|Role)` (`MapEntry.java:72-92`): k=key; for maps in order (name==null or equal): v=map.to(k); if v!=OFF && v!=map.noEntryValue return v. Return **k** if nothing. Cached if key static. noEntryValue is **-99** in the bundled Trove (stock Trove would be 0), so a mapped 0 is a normal value [ran] and a mapped -99 counts as missing [ran]. Pairs (equipment/other/Map.java:132-181): key or value -1 is resolved by name (coordinate on the default site type, else exact component name, else landmark); later pairs overwrite; a plain int value of -1 crashes game creation [ran].
- **phase** of:s: s<0 UNDEFINED; `element.phase()` (cell colouring class). Not cached.

### 2.2 where
**where (site)** `(where "Name" P|Role [state:] [type])` / `(where whatFn [type])` (`ints/board/where/WhereSite.java`):
- by name: matching components = those whose name **contains** namePiece (component index order); what = first with owner==player; none -> OFF. Positions from `owned().sites(player, what)` in owned order (see code 2.2a).
- by what: what<=0 -> OFF. Scan sites 0..board.numSites()-1 ascending (stacking: every level), return the first with that what (and `state` if given). OFF if none. Uses `type`.
**where Level** (`WhereLevel.java:139-211`): site<0 or >=board.numSites -> OFF; fromTop default true; what from whatFn (<=0 -> OFF) or name+owner; returns first **level** from top (or bottom) with what (and state). Else OFF.

(`getIdPlayers`: roles not in the table above, or role null, give `[id]`; TeamMover is supported.)

**Code 2.2a, where by name order**: `owned().sites(player, what)`; skip site>=numSites; stacking: any level with what (and state) -> site; else top what (and state). First hit in owned order.

### 2.3 count
Constants: `(count Cells|Vertices|Rows|Columns|Players)` = board topology sizes / players.count (cached). `Moves`=`trial.moveNumber()`, `MovesThisTurn`=`state.numTurnSamePlayer()`, `Turns`=`state.numTurn()`, `Trials`=completedTrials.size of the match context (walks to parent), `Active`=number of pid 1..count with `context.active(pid)`.

**count (site) / Number** `(count [type] at:|in:)` (`ints/count/site/CountNumber.java`): sites = `in` else `[at]` else `[LastTo]`; type default board. Sum over sites (skip <0): cid=0, or containerId[s] if type==Cell (skip if out of range). Stacking game: `+= sizeStack(s,type)`; else `+= count(s,type)`.
**count Sites** (`CountSites.java:48-89`): sites as above; `containerId = (name==null && at==null) ? null : ContainerId(index=at, name)`. **Quirk:** `(count Sites at:x)` returns `containers[x].numSites()` (x is a container INDEX). `in:` -> number of region sites. If containerId present it is "static": value precomputed in an empty context even if `at` is dynamic.
`ContainerId` (other/ContainerId.java:45-147): index -> index; site -> containerId[site] (UNDEFINED -> 0); name only -> mapContainer[name]; name+role/player -> first hand whose name contains name and owner==pid (else error).
**count Orthogonal** (`CountOrthogonal.java:63-90`): uses sites[0] (empty throws): Cell/Vertex: `element.orthogonal().size()`; Edge: `vA.edges().size()+vB.edges().size()`; out of range UNDEFINED. Cached if static.
**count SitesPlatformBelow** (`CountSitesPlatformBelow.java:89-129`): site default To. vertex[site].layer==0 -> 0. Over Downward steps(type): whats given: count what(t,Vertex) in whats; else count who(t,Vertex)==who role.
**count Pieces** `(count Pieces [type] [Role|of:] [name] [in:] [If:])` (`CountPieces.java:85-201`): name exactly "Bag" -> `state.remainingDominoes().size()`. Structure as `no Pieces` (1.20: role default All, ids, name-contains filter, per-pid site dedupe over owned positions, region filter). Stacking: per level with who **in ids** (not ==pid) and matching what: set level, site; If true -> count++. So a stack with several owners is counted once per owner in ids: 10 pieces on 4 mixed stacks give `(count Pieces)` = 17 [ran]. Else: who/what match: set site; If true -> `count += cs.count(site)`. Restores site, level.
**count Pips** `(count Pips [Role|of:])`: default role Shared id; first handDice whose owner==pid -> `state.sumDice(i)`; else 0.
**count Value** `(count Value v in:arr)`: occurrences of v.
**count Stack** `(count Stack [FromBottom|FromTop] [type] at:|to: [If:] [stop:])` (`CountStack.java:80-144`): default FromBottom, if true, stop false. For each site > -1 with top what!=0: iterate levels in direction 0..sizeStack-1; set to=site, level; if stop true break; else if cond true count++. Restores to, level. Sum over all sites.

**count Groups** `(count Groups [type] [dirs] [if:] [min:])` (`CountGroups.java:81-172`): dirs Adjacent, min 0, condition `is Occupied type (to)`.
```
save to; candidates = deduction ? sites with what!=0 : sites s with cond(to=s), index order
for c not yet visited: to=c; group = [c] if cond else []
   BFS: dirs/steps order; skip if in group; to=t; if cond: append
   if |group|>0: { BFS above; if |group| >= min: count++; visited |= group }   // an empty group is never counted (CountGroups.java:128-167) [ran]
restore to
```
`from` is never set. The factory accepts throughAny and isVisible for Groups and ignores them, and ignores min for SizeBiggestGroup (Count.java:334-350).
**count SizeBiggestGroup** (`CountSizeBiggestGroup.java:88-257`): same, returns max group size; `[throughAny] [if:] [isVisible:]`. throughAny restricts the candidate list to those sites (growth is NOT restricted). With isVisible: candidate covered (higher-index element at same x,y occupied) and not in a hand is skipped, and `sites.get(from)` indexes the candidate **list** (wrong element/out of range when throughAny given); when expanding, t excluded if covered or if >=2 occupied Upward neighbours are shared between site (Vertex steps) and t.
**count SizeBiggestLine** `(count SizeBiggestLine [type] [dir] [if:])` (`CountSizeBiggestLine.java:68-177`): default Adjacent, cond `is Occupied`. pivots = all elements with cond(to=element) (to left at last element index; per-pivot save/restore restores to that). For pivot, for radial in distinct radials: count=1 + contiguous run of radial sites in pivots; oc=count; for each opposite add its run (**accumulated over all opposites**); biggest=max(oc). Returns 0 if none; -1 if a pivot exceeds the cell/vertex count. Membership only (no same-owner test).
**count Liberties** `(count Liberties [type] [at:] [dirs] [If:])` (`CountLiberties.java:75-274`): at LastTo, dirs Adjacent.
```
to=at; group=[at] if (If==null || If) else []; w = cs0.what(at)         // may be 0
if non-empty: from=at; BFS: t not in group: to=t; if what(t)==w && cond: add
restore from,to
return |{ t : step neighbour of a group site, t not in group, what(t)==0 }|
```
`exceeds(other)` (used by `(> (count Liberties) n)`): v=other; during BFS, if a neighbour has what!=w, what==0 and v<=0 -> true; after BFS scan liberties and return true as soon as cardinality > v; else false. So with v<0 and no liberties -> false although 0>v.

**count Steps** `(count Steps [type] [relation] [stepMove [newRotation:]] a (b|region))` (`CountSteps.java:90-198`): relation default Adjacent. b list = `[b]` if b>=0 else [], or region sites. a<0 -> 0; drop negatives; empty -> 0.
- no stepMove: min over b of `topology.distancesToOtherSite(type)[a][b]` (see 2.3a; unreachable pairs are 0, a==b is 0).
- with stepMove: a>=n -> INFINITY; drop b>=n (empty -> INFINITY); a in b -> 0. what/rotation/facing taken from the piece on a (cs0).
  `stepMove(site)`: from=site; dirs = step.directions.convertToAbsolute(type, element, component, facing, rotation); for each step t: to=t; if goRule -> add (restores from,to).
  frontier=unique(stepMove(a)); checked={a}+frontier; steps=1; while frontier non-empty && no b in frontier: for site in frontier: if newRotation: value=rotation; rotation=newRotation.eval; (restored value) -> then stepMove(site); next += those not in checked and not in next. checked+=frontier; frontier=next; steps++. Return steps if a b is in frontier else INFINITY. **rotation is updated once per expanded site and carries over** (order dependent). Never cached with stepMove.
**2.3a distance tables** (other/topology/Topology.java:995-1118; chosen in game/Game.java:413-455): built only for games flagged as needing step distance, using the FIRST applicable relation in order Adjacent, All, OffDiagonal, Diagonal, Orthogonal (one table per site type for the whole game, so the relation written on a particular call is ignored at eval). BFS from each element over that neighbour relation; table[a][a]=0; unreached =0. `element.sitesAtDistance()[d]` lists elements at distance d in index order, for d=0..**m**, where m is NOT the true maximum: scan others in index order with `if m < dist: m += 1` (Topology.java:1095-1100; see 04-topology-and-relations.md). Far levels can be missing: on a 1x6 board `(sites Distance from:4 (exact 4))` is empty although site 0 is 4 away [ran]. `distancesToOtherSite` itself is complete. The same choice of relation is made earlier in equipment/Equipment.java:688-697, before any preprocess.

**count StepsOnTrack** `(count StepsOnTrack [Role|P|name] [a] [b])` (`CountStepsOnTrack.java:75-195`): player default Mover (note a,b are required by the Java signature here). Track: if name given: first board track whose name contains name && owner==pid; if there is no name **or no such track**: `ownedTracks(pid)[0]`, else `ownedTracks(0)[0]`, none -> OFF (:80-104). So naming an unowned track is ignored when the player owns another one [ran].
- non-looped track in a game with internal loops in tracks: a<0 OFF; w = what at a, replaced by the what of the lowest level owned by pid (default site type); if w!=0: i = first index in `onTrackIndices.locToIndex(trackIdx,a)` whose `whats(trackIdx,w,index)>0`, else i=len; if w==0: first track index with site a (else len). Count forward linearly to first b; none -> OFF.
- else: i = first index of a (len if absent); count forward to b, then wrap from index 0 up to i. None -> OFF. (Result = number of track positions from a to b; wraps even on a non-looped track; the index of b if a is not on the track [ran].)

### 2.4 size
- **size Array**: `array.eval.length`.
- **size Stack** `[type] in:|at:` (default LastTo): sum of `sizeStack(site,type)` on containerStates[containerId[site]] (cast to stacking state: non-stacking game would fail).
- **size Group** `(size Group [type] at: [dirs] [If:])` (`ints/size/connection/SizeGroup.java:74-136`): dirs Adjacent. to=from; group=[from] if If==null or true (from never range checked); w=what(from); from context set; BFS in dirs/steps order; a new t joins if (If==null ? what(t)==w : If(to=t)). Restores from,to. Size (0 if seed fails).
- **size Territory** `(size Territory [type] Role|P [dir])` (`SizeTerritory.java:77-198`): dir Adjacent; empties = cs0.emptyRegion(type) ascending; ids = getIdPlayers(role, who). Flood empty regions (`to`=t set and not restored). (Quirk :123 adds the seed, not the current site, to the explored list; termination is by list size so harmless.) A region counts (size added) if every neighbour outside it is owned (`who` in ids): Edge uses `edge.adjacent()`, else steps(dir) with matching site types. Empty neighbours cannot occur outside for Adjacent; a region with no outside neighbours counts.
### 2.5 stacking
**topLevel** [type] at: (`ints/stacking/TopLevel.java:56-89`): non-stacking -> 0; loc==UNDEFINED -> 0; cid = loc<containerId.len ? containerId[loc] : 0; cid>0: type:=Cell, if `loc-sitesFrom[cid] >= numElements` -> OFF; else if loc>=numElements(type) -> OFF. Return sizeStack-1, or 0 if empty.

### 2.6 state
| ludeme | value |
|---|---|
| mover / next / pot / counter | state.mover()/next()/pot()/counter() |
| prev [Mover\|MoverLastTurn] | state.prev() (default) / `trial.lastTurnMover(mover)` = mover of the latest move not by current mover, else -1 (other/trial/Trial.java:445-456) |
| score P | `context.score(pid)` |
| amount P | 0<pid<players.size ? state.amount(pid) : UNDEFINED |
| var ["k"] | no key: state.temp(); else state.getValue(k) |
| matchScore Role | parent context score, or own if match, else UNDEFINED |

**what** `(what [type] at: [level:])`: level **default 0**. site==OFF -> 0; container = containerId[site]; stacking game: level -1 -> `what(site,type)` (top), else `what(site,level,type)` — so without `level:` a stacking game reads **level 0 (bottom)**. Non-stacking: what(site,type).
**who** (`ints/state/Who.java:49-107,207-246`): factory: no level (or a static -1) -> WhoNoLevel: site<0 -> 0; cid = type==Cell ? containerId[site] : 0; `cs.who(site,type)` (top). With level: site==OFF -> 0; cid=containerId[site]; stacking: level -1 top else that level; else who(site). Stacking is only the Stacking flag here, not `isStacking()`: with cards or largeStack alone the level is ignored.
**state** / **rotation** `[type] at: [level:]`: site==OFF -> 0; only if stacking game **and container 0**: level null -> top, else that level; otherwise `cs.state/rotation(site,type)` (hands ignore level).
**value Piece** `[type] at: [level:]`: level default -1 -> top; site OFF -> 0; stacking (only the flag, as for who) -> level or top `value`; else `cs.value`.
**face** s: s==OFF or >= containerId.len -> OFF; what=cs.whatCell<1 -> OFF; not die -> OFF; state=cs.stateCell<0 -> OFF; `component.getFaces()[state]`.

### 2.7 iterators, last, value
- `(from)` = context.from; `(from at:StartOfTurn)` = context.fromStartOfTurn. `to, between, level, pips(pipCount), player, site, value` read the context.
- **edge**: `(edge)` = context.edge. `(edge a b)`: graph = container of site a; `findEdge(vertex a, vertex b)` index or OFF. Cached if both static (an OFF result is recomputed).
- **hint** `[type] [at:]`: no at -> context.hint. With at: type switch (**null type crashes**; preprocess does not default it); first hint region whose element [0]==site -> its hint, else UNDEFINED. isHint=true.
- **last From/To/LevelTo** `[afterConsequence:]` default false: false -> `fromNonDecision/toNonDecision/levelTo`; true -> `...AfterSubsequents`. No move -> UNDEFINED. (LastLevelFrom unused.)
- **value Iterated** `(value)`; **value Pending**: if pendingValues.size==1 that element else 0; **value Player** p: `state.getValue(pid)`; **value MoveLimit/TurnLimit**: game limits; **value Random** (range): min,max from the range functions; min>max UNDEFINED and no draw; else `rng.nextInt(max-min+1)+min` (a draw is made even when min==max [ran]).
- **pathExtent** `([colour] [start|regionStart])` (`ints/tile/PathExtent.java:88-215`): colour mover, start LastTo, regionStart SitesLastTo if both null. extent=0; for from in region: if from==-1 return extent; cell; **if no tile on from, return extent** (aborts remaining). BFS exactly like Loop tilePath (1.12) but no return-on-cycle: for each path endpoint with a neighbour: extent=max(extent,|row(n)-row(from)|,|col(n)-col(from)|) (even if neighbour empty); enqueue tile neighbours != origin. No visited set.

### 2.8 math
| op | semantics | cache |
|---|---|---|
| + | sum of array (empty 0) | if static |
| - | a-b; a default 0 | yes |
| * | product; **empty 0** | yes |
| / | b==0 throws; Java truncation; b evaluated first | yes |
| % | Java `%` (sign of dividend) | yes |
| ^ | `(int)Math.pow(a,b)` | yes |
| abs | Math.abs | yes |
| min/max | empty -> UNDEFINED(-1) | no cache |
| if | cond ? a : b | no cache |

### 2.9 trackSite
Track elements: `elems[i].site`, `elems[last].next`; `context.tracks()`, `board.tracks()`, `board.ownedTracks(pid)`.
- **FirstSite** `(trackSite FirstSite [P|Role] [name] [from:] [If:])` (`TrackSiteFirstTrack.java:76-175`): pid default 0; If true. First track: name && pid==0: name contains; name: contains && owner==pid; no name: owner==pid or 0. Fallback board track 0; no tracks UNDEFINED. from default UNDEFINED; start index i = first element with site==from (or 0 if from UNDEFINED); not found -> UNDEFINED. Scan circularly from i, to=site, first If -> that site; else UNDEFINED. Restores to. **Cached when the player is absent or static** (If and from staticness are effectively ignored by the final test :165-173: non-static If or pid prevents it, but a non-static `from` with static If still gets cached: `(trackSite FirstSite from:(mover))` stays at the first stop that `from` gives before the game [ran]).
- **EndSite**: same track choice; last element's site; empty UNDEFINED; cached if pid absent/static.
- **Move** `(trackSite Move [from:] [Role|P|name] steps:)` (`TrackSiteMove.java:93-220`): player default Mover; from default `(from)`. Track: name && contains && owner==pid; else name contains; else ownedTracks(pid)[0]; else ownedTracks(0)[0]; none OFF. i = index of from: non-looped track in a game with internal loops: from<0 OFF; what = as CountStepsOnTrack (lowest level owned by pid, else top), if !=0 first `locToIndex(trackIdx,from)` index with whats>0 else len; else first index of from (len if absent). Other tracks: first index (len if absent). `i += max(steps,0)`. If i<len -> elems[i].site. Else if last.next != OFF: loop { i-=len; if i==0 return last.next; if i-1<len return elems[i-1].next }. Else OFF. (An absent `from` with a closed track therefore still returns a site.)

## 3. region
**General:** a Region is a bit set: every region result, however built (lists with order or duplicates), comes out **ascending and deduped** (section 0). The "order" of building only matters where an int array is consumed before conversion. `contains` default = eval then test.
### 3.1 math and iteration
- **union/intersection** (2 or array): copy first then combine; empty array -> empty. Precomputed if all static.
- **difference** a (b | siteInt): copy of a minus b, or minus site if >=0. The precompute path calls `remove(site2)` without the sign test (region/math/Difference.java:214-215), so a static negative site throws at game creation.
- **if** cond ok [notOk=empty]: lazy.
- **expand** (`region|origin:` [steps: 1] [dirn] [type] [container]) (`region/math/Expand.java:61-119`): base = region or {origin}; if steps>0 `Region.expand(region, containers[cid].topology(), n, [dirn,] type)`. Precomputed if base and steps static (type resolved in preprocess).
- **forEach (sites) region If:**: iterate original sites, context.site=s, keep if cond; restore site.
- **forEach of: <r1> <r2>**: for s in r1: context.site=s; union r2; restore.
- **forEach players|Team-array region**: saves context.player; null array case: pids 1..players.size-1; with array: skip pid<0 or > players.size (size includes entry 0, so pid==size passes); union; restore.
- **forEach Level at: [dir FromTop] [If:] [startAt:]** (`ForEachLevel.java:75-113`): cid = site>=containerId.len?0:containerId[site]; size = cs.sizeStack(site, type) (type preprocessed to the board default, not the Cell override); level saved; FromBottom: from max(startAt,0) up; else startAt (<0 or >=size -> size-1) down; level=l; keep if no cond or cond. Result is a Region (so level order is lost: ascending).
- **(sites)** = context.region(). **last Between**: `trial.lastMove().betweenNonDecision()` (empty if none).
### 3.2 custom / coords
- `(sites {ints...})` / array: drop values <0. Precomputed if static. `contains` for non-precomputed tests the raw array.
- coords `{"A1" ...}` (also `sites "A1"` when the name looks like a coordinate): `SiteFinder.find(board, coord, type)`; unfound skipped. Precomputed.
### 3.3 around (`region/sites/around/SitesAround.java:106-297`)
Args: site or region; optional `type` (RegionTypeDynamic); distance 1; dirs Adjacent; If; includeSelf false.
```
if sites empty -> empty;  if sites[0]==UNDEFINED -> empty (only first element checked)
for site (skip >= numElements): from=site; for radial in radials(realType,site,dirs):
   if dist >= len: continue
   for toIdx in 0..len:            // same step each time (duplicates only)
      to = steps[dist]; if cond(to) && (type==null || what(to) in typeSet) add
restore from,to
includeSelf ? add origins : remove origins
```
(state = containerStates[0].) typeSet (component indices; shared = players.size): Empty {0}; NotEmpty all; Own owner==mover or shared; Enemy: teams -> owner in players not mover and not in mover's team (no shared/neutral); else owner != mover, >0, <shared; **NotEnemy**: teams -> owner in that enemy list **or** shared (i.e. it selects enemies — quirk); else own or shared; NotOwn owner != mover and != shared (includes neutral 0 owners). None of these include 0 except Empty.
Static precompute (only if static **and type==null**): same, but sets from=steps[0] per radial.
`dist` 0 returns the origin itself (then removed/added by includeSelf). dist<0 would crash. In the static path a static site of -1 sets an empty region but then goes on to radials(-1) (:514-525).
### 3.4 between (`SitesBetween.java:91-170`)
from,to <= -1 or >= numElements -> empty. defaults fromIncluded false, toIncluded false, cond true, dirs Adjacent. from/to set; add from/to if included (result is bit set anyway). dirs = convertToAbsolute(from element, no component); radials(type, from, dirn); first radial (over dirs) containing `to` at index>=1: walk indices toIdx-1 down to 1, between=s, keep if cond; stop. Restores from,to,between (`between` also reset per radial).
### 3.5 direction (`SitesDirection.java:106-155`)
Args from site or region; dirs Adjacent; included false; stop false; stopIncluded false; distance MAX_DISTANCE; type default board.
For loc in origin: topology = containers[cid(loc)]; if loc==-1 **return** what's collected; if included.eval add loc (note: `to` not set for this test); dirs converted from element; for radial: for idx in 1..min(len, distance+1): to=s; if stop(to): add if stopIncluded; break; add s. Restore `to`. Cached-eval not used (no precomputedRegion field despite isStatic).
### 3.6 distance (`SitesDistance.java:95-213, 371-407`)
`(sites Distance [type] [relation Adjacent] [step] [newRotation:] from: range)`. from out of range -> empty. min<0 -> empty.
- Without step: `element.sitesAtDistance()` (per element precomputed table, **possibly truncated**, see 2.3a); if min>=len empty; union levels min..max (clipped). (The relation argument is **not** used here.)
- With step move: component = piece at from (if what!=0), facing = component dirn, rotation = cs0.rotation(from). `stepMove(site)`: from=site; dirs = step.directions.convertToAbsolute(site, component, facing, rotation); for each dir, each trajectory step `to`: to=to; keep if goRule(to). Restores.
  cur = dedup(stepMove(from)); checked = [from]+cur; if 1>=min add cur; `while cur nonempty && n<max`: for s in cur: (if newRotation: value=rotation; rotation=newRotation.eval; restore value — so rotation updates once per expanded site) next += stepMove(s) not in checked/next; checked+=cur; cur=next; n++; if n>=min add next. n starts 1. Note cur is added even if max<1, and cur is added to result even when min=0 does not include `from`.
Precomputed only without step/newRotation and from,range static.
### 3.7 group
**group** `(sites Group [type] at:|from: [dirs Adjacent] [If:] [isVisible:])` (`region/sites/group/SitesGroup.java:87-217`):
```
for from in froms:                         // no range/UNDEFINED check
  group=[]; to=from
  if cond==null || cond: group=[from]      // empty site seeds too
  what = cs0.what(from,type)
  if group nonempty: from=from; i=0
    while i < len(group): s=group[i]
      for dir in dirs(element s): for step in steps(type,s,type,dir):
        t; skip if in group
        to=t; if (cond==null ? what==what(t) : cond) push t
result = union; restore from,to
```
With cond, `what` is ignored. Without cond, an empty start groups empties. `(to)` for the seed is the site; during expansion `(from)` stays the start.
**isVisible** (stacked 3-D boards): if the flag evaluates true: skip neighbour t (unless in a hand) when some element of the board with equal centroid3D x and y and larger index is occupied; and skip the step when the sets "occupied Vertex `Upward` neighbours of s" and "of t (tested with what(.,type))" share >=2 sites.
### 3.8 hidden
`(sites Hidden [What|Who] [type] to:|Role)`: all elements with `cs0.isHidden[/What/Who](pid, site, 0, type)`; many-id roles use getIdRealPlayers over each pid. (Count/State/Rotation/Value unused.)
### 3.9 incident
`(sites Incident resultType of:type at:i [owner:|Role])`, index out of range -> empty (`SitesIncident.java:106-264`):
| of \ result | Cell | Edge | Vertex |
|---|---|---|---|
| Cell | cells sharing an edge (not self) | edges | vertices |
| Edge | edge.cells | edges at vA or vB (not self) | vA,vB |
| Vertex | vertex.cells | vertex.edges | **bug**: for edge in vertex.edges, the indices of edge.**cells** that != vertex index (returns cell numbers as vertex sites) |
Owner filter: keep site if (who!=0 && owner==players.size) or who==owner, who = cs0.who(site,resultType). Precomputed if index and owner static (**occupancy then frozen at empty initial state** when owner is static).
### 3.10 index sets
- **Column/Row/Layer/Phase** [type] i: i<0 -> empty; topology list get(i) (only Row bounds-checks the upper end; others throw). Precomputed if static.
- **State** [type] s: all sites 0..containers[0].numSites-1 with cs0.state==s (count is cell count even for other types).
- **Support** [type] [w]: each element having a step UNW|USW|UNE|USE (first step of each) whose target has what!=0 (w absent/-1) or ==w (w>=0); w<-1 none.
- **Empty** [type] [container]: container absent/static 0: `cs0.emptyRegion(type)`; else containerState[c].emptyRegion(Cell if c>0) then add sitesFrom[c] to each. Flat non-graph states return their single empty set **ignoring type**; graph states pick by type.
- **LargePiece** at: site>=num -> empty; empty -> empty; non-large {site}; else piece.locs(site, state).
### 3.11 LineOfSight (`SitesLineOfSight.java:86-145`)
`(sites LineOfSight [Piece|Empty|Farthest] [type] [at: (last To)] [dirs Adjacent])`. from==-1 empty; container>0 empty. **Quirk:** evaluation uses the inherited never-assigned `type` -> always board default site; the type argument is ignored.
```
for dir, radial: prev=-1
  for idx>=1: to; w=what(to)
    Empty:    if w==0 add to
    Farthest: if w!=0 && prev!=-1 add prev
              else if idx==last && w==0 add to
    Piece:    if w!=0 add to
    if w!=0 break;  prev=to
```
Farthest: an adjacent piece (prev -1) yields nothing.
### 3.12 move-derived
- **(sites From|To (moves))**: from/toNonDecision of every generated move (not filtered).
- **LastTo** (`SitesLastTo.java:38-62`): lastMove.toNonDecision (NPE if no move; -1 kept -> invalid bit), plus each action.to in [0, board.numSites), and evaluates lastMove.then() again, which draws its random numbers. The moves that this makes add nothing: Java reads the list of the rule, not the one that `eval` returned, and it is empty.
- **(sites Pending)** = pendingValues set. **ToClear** = state.regionToRemove.
### 3.13 occupied (`SitesOccupied.java:113-236`)
`(sites Occupied by:|Role [container] [component|Component|components] [top:true] [on:type])`.
- `on` null is replaced by board default at preprocess, so results are filtered to that SiteType (hand (Cell) sites drop out on Vertex boards).
- cid = UNDEFINED unless container given; cid>0 sets the **type field to Cell permanently** (:120-121). String container containing "Hand" uses the By role to pick the hand.
- ids = getIdPlayers(role, who). Named components: ids of all components whose name-without-number equals (matched at preprocess), filtered by role (All: all; Enemy: owner != mover,0,<players.size; NonMover: owner != mover; default owner==whoId), then dropped if owner not in ids. `component:` expression: that single index.
- sites = owned().positions(pid[,comp]) of matching siteType for each; if cid given keep container range.
- **Large pieces:** if game has large pieces and **cid==0 exactly** (explicit board container), add all piece.locs and return (skip top filter). Without a container argument large piece bodies are not added.
- top && stacking: remove site unless who(site) (top) in ids.
Not cached.
### 3.14 start / equipment / hand / track
- **(sites Start (piece i))**: trial.startingPos()[i] (i in [1,len)) else empty. The piece index is never preprocessed, and a static index such as `(id "Disc1")` crashes game creation (SitesStart.java:109-112) [ran]; `(piece (mover))` works.
- **equipment region** `(sites [P|Role] ["name"])` (`SitesEquipmentRegion.java:79-292`): a coordinate-like name makes a coords ludeme instead. With P/Role: regions whose name **contains** name, bucketed by region.owner; result = concat for who (no fallback to shared/0). Without P/Role: regions with name **equals** name, any owner. name default "". The site type argument is dropped. Precomputed: all static -> once; regions static, who dynamic -> per player table (size MAX_PLAYERS+1). Without P/Role it is always static and always precomputed (:143-148, :290-291).
  **Equipment regions are frozen at game creation**: `Regions.preprocess` always stores its first evaluation (Regions.java:478-493) and `Regions.eval` returns it for ever, so `(regions "Dyn" (sites Occupied by:P1))` stays empty in play [ran]. Regions are preprocessed in declaration order; one that names a later region freezes that one first. Live state is seen only through `Regions.contains` (:434-455, asks each region function), which SitesEquipmentRegion.contains (:94-109) uses when it was not precomputed, i.e. P/Role given and some equipment region function dynamic.
  This matters for Mini Wars' "Random ... Map" options, whose map is chains of `(regions "X" (sites Random ...))`: drawn **once per compiled game**, not per play, each from a fresh `new Context(game,null)` whose generator has a random seed (Context.java:163-166), so Java gives a different map on every compile [ran: two compiles, two maps] and no trace can reproduce it without copying the map.
- **Hand** P|Role: pid<1 or >players.size -> empty; first hand container with owner==pid (role Shared: first hand of any owner). Returns all its sites. (Index for Shared = players.size passes the check.)
- **Track** `(sites Track [P|Role] ["name"] [from:] [to:])` (`SitesTrack.java:73-178`): if context.track != UNDEFINED that track (or none). Else pid default 0; name is never null (default "") so: first track with name equals, or (name contains && owner in {pid,0}). No from/to: all element sites. Else from index (UNDEFINED -> 0; absent -> empty); add from there until `to` (inclusive), wrapping to before fromIndex if not found. Cached only if pid present and static (and from/to static) — then ignores context.track.
- **Side** `(sites Side [type] [P|Role|CompassDirection])` (`SitesSide.java:76-216`): role Shared -> outer(Cell|Vertex); dir = given or player's direction (pid in 1..players.count), null -> empty; topology.sides(type)[dir] with type Cell unless default/declared is Vertex (Edge -> Vertex path in precompute). Quirk: **when static** (no player, or static role/player such as P1) preprocess uses the compass `direction` only (:204-214), so without a compass direction it does `new Region(sides.get(null))`, which throws at game creation [ran]; a literal `(sites Side P1)` was not found in Common/res (only compass forms and `#1`/`#2` define arguments).
### 3.15 simple board sets (precomputed)
Board (all elements of type), Bottom/Top/Left/Right/Outer/Inner/Perimeter/Corners/Centre = the topology lists for type (default board site). ConcaveCorners/ConvexCorners unused. Edge-direction sets (Axial etc.) unused.
### 3.16 LineOfPlay / Playable (same code)
Not boardless: moveNumber==0 -> (sites Centre); else occupied = cells i with !isEmpty(i,Cell) in cont.0; return `(sites Around occupied If:(is In (to) (sites Empty)))` (Adjacent, distance 1, includeSelf false). Boardless: all i < cont0.numSites with cs.isPlayable(i).
### 3.17 pattern, walk
**Pattern** `(sites Pattern {F R L ...} [type] [from: (last To)] [what:|whats:])` (`SitesPattern.java:79-176`): from<=-1 or >=num -> empty; whats default [what(from)]. For each supported orthogonal facing d: if what(from)!=whats[0] **return** what is collected (i.e. empty); k=1 (mod len); path=[from]; for step: F -> to = last same-type step in d.toAbsolute() (or -1); if -1 or what(to)!=whats[k] fail; push; loc=to; k++ mod len. R/L -> d = d.right()/left() until supported. Success: union path. The `from` element is taken from container-of-from topology, contents from cs0.
**Walk** `(sites Walk [type] [from (from)] {{F F R F}...} [rotations:true])`: from==-1 empty. start facings: all supported orthogonal, or only the first if rotations false. For each facing, each step list: walk as above with no content test; F with no step -> loc=-1, stop; add final loc if != -1.
### 3.18 around/crossing/random/winning
- **Crossing** at:edge (P|Role) (`SitesCrossing.java:62-116`): at==-1 empty. whoSite = role id; 0 in non-graph game **returns null** (crash on use). All edges k != from where (whoSite==players.count+1 and what(k,Edge)!=0) or (player<count+1 and who(k,Edge)==whoSite) and segments cross (MathRoutines.isCrossing on vertex centroids, Common/src/main/math/MathRoutines.java:826-852, doubles): xlk=a1x-a0x, ylk=a1y-a0y, xnm=b1x-b0x, ynm=b1y-b0y, xmk=b0x-a0x, ymk=b0y-a0y; det=xnm*ylk-ynm*xlk; |det|<1e-7 -> false; inv=1.0/det; s=(xnm*ymk-ynm*xmk)*inv; t=(xlk*ymk-ylk*xmk)*inv; true iff 0.01<s<1-0.01 and 0.01<t<1-0.01.
- **Random** `(sites Random [region] [num:1])` (`SitesRandom.java:56-74`): default region = empty cells of board. n=min(num,len); while got<n (break if region empty): x=region[rng.nextInt(len)], add if new. Draws are consumed on repeats. Negative num with non-empty region loops forever.
- **Winning** P|Role (moves) (`SitesWinning.java:62-113`): if pid==mover: for each generated move with to!=-1 and to not already listed: TempContext, game.apply, if mover in winners record. Else copy context, setMoverAndImpliedPrevAndNext(pid), same with pid. Generator evaluation and apply may consume rng in the copies.

## 4. intArray
Arrays keep order and duplicates (unlike regions). Region-valued inputs are ascending.
| ludeme | result |
|---|---|
| `{a b c}` / array {ints} | evaluated in order |
| `(array region)` | region.sites() |
| `(team)` (iterator) | context.team() |
| difference a (b\|int) | **multiset** difference: for each element of b in order (repeats included), remove its first remaining occurrence from a (`TIntArrayList.removeAll` calls remove once per element). {1 1 2 3} minus {1} = [1,2,3]; minus {1 1} = [2,3] [ran]. With int: first occurrence only |
| union | first list as is (dups kept), then append elements of later lists not already present |
| intersection two-arg | **elements of array2** (order, dups) that are in array1 |
| intersection n-ary | elements of arrays[0] (order, dups) present in all others |
| if | lazy; notOk default empty |
| results from:/From: to:/To: f | for from, for to (evaluated per from, with from set): to=to; push f; restores from,to |
| values Remembered [name] | state.rememberingValues, or map entry (empty if none), insertion order |
Static difference/union/intersection are precomputed.
### 4.1 players (`intArray/players/**`)
`of` default mover; if `of` given and (==0 or >= players.size) -> empty. cond default true, evaluated with context.player=pid (restored).
- **All**: pid 0..**players.size inclusive** (includes Neutral 0 and Shared index).
- **Ally**: teams only: pid 1..n-1, != of, in team(of). No teams -> empty.
- **Enemy**: teams: pid != **mover** (not `of`) and not in team(of). Else pid != of.
- **Friend**: teams: in team(of) (includes of); else [of] without testing cond.
- **NonMover**: 0..n-1, != mover (includes 0).
- **Team1..16** (`Team k`): teams: pid 1..n-1 in team k; else [k] if n > k (cond ignored).
(n = players.size(), including entry 0.)
### 4.2 sizes Group `(sizes Group [type] [dirs] [Role|of:|If:] [min:0] [isVisible:])` (`SizesGroup.java:104-270`)
who = of | role id | Id(All). allPieces = no If/of/role, or role All|Shared. Candidates: if allPieces, owned().sites(1..n-1) concatenated (player 0 and Shared-owned pieces excluded from seeds); else owned().sites(who); only sites < numElements(type) (type test is index only). Order = owned-list order, which fixes output order.
```
for from in cand: if from in checked: continue
  from=from
  if (who==who(from) && cond==null) || cond  -> seed   // note: `to` is not set for seed test
  elif allPieces && what(from)!=0 -> seed
  grow as SitesGroup with: to=t; add if (cond==null && who==who(t)) || cond ; else if allPieces && what(t)!=0
  if len>=min push len;  checked += group
```
So with allPieces, groups connect any occupied neighbours regardless of owner. **With If** (role and of are then absent, @Or) who=Id(All)=players.count+1 and allPieces=false (:91-97, :133-140), so the seeds are only pieces owned by the Shared player: with ordinary pieces `(sizes Group if:...)` is always empty [ran]. isVisible as 3.7; its covered test also applies to seeds (:152-167). Restores from,to.
### 4.3 rotations `(rotations Dir|{Dirs})` (static)
ratio = supportedDirections(default site).size / numEdges (integer). numEdges is -1 for a board that is not one regular tiling, so its rotations are negative; storing one in a piece crashes. For each: compass direction -> index/ratio; else relation (Orthogonal/Diagonal/...) -> every supported direction of that relation -> index/ratio. index = enum ordinal; the compass has 16 points N,NNE,NE,ENE,E,... (CompassDirection.java:134). Square board: Orthogonal -> [0,2,4,6], {N NE} -> [0,1] [ran]. Dedup, order of generation. Directions with neither skipped.

## 5. directions
`convertToAbsolute(siteType, element, component?, facing?, rotation?, ctx) -> list` of AbsoluteDirection; list order = expansion order.
Constructors: absolute {dirs} (returned verbatim, including group names like Adjacent; precomputed); relative (`relativeDirection(s)` default Forward, `of:` default Adjacent, `bySite:false`); `(directions type from: to:)`; `(directions Random dirs num:)`. Default direction argument everywhere else is absolute Adjacent.
**Resolution order** (`Directions.java:330-578`):
1. precomputed absolute.
2. Random: list = inner converted; scan it **backwards**; group names (Adjacent, Orthogonal, Diagonal, OffDiagonal, All) expand to the element's supported directions not already literally in the original list (duplicates between two groups possible); others kept. num=min(num,len); 0 -> []; rejection-sample `rng.nextInt(len)` until num distinct.
3. from/to: either out of range -> []; for each facing in topology.supportedDirections(All): if any radial from `from` in it contains `to` at idx>=1, add (once per radial containing it: duplicates possible).
4. relative with element==null -> [].
5. relative: cid = type==Cell ? containerId[site] : 0; what = cs.what(site,type); component = passed else piece; supported = bySite ? element.supportedDirections(rel) : topology.supportedDirections(rel,type); facing = passed, else component.dirn, else N. rotation = passed else cs.rotation(site); repeat rotation times: facing = FR(facing, supported)[0]. Cache (when not bySite and no Same/Opposite) keyed by **facing only** (ignores type/element). For each relative direction: SameDirection = first supported facing whose radial from lastFrom contains lastTo, at index>=1, both read from the last move (added once **per radial** of that facing containing it, :498-525); OppositeDirection = same with radials from lastTo containing lastFrom; else `rel.directions(facing, supported)` appended (duplicates across relatives kept).
### 5.1 RelativeDirection.directions(base, supported) (`game/util/directions/RelativeDirection.java`)
- Forward/Backward/Rightward/Leftward: the facing (base, opposite, right-90, left-90) if supported, else [].
- Forwards: d=base.leftward().right(); while d != base.rightward(): push if supported; d=d.right(). (Open half-plane.) Backwards: same around base.opposite().
- Rightwards: d=base.right() until base.opposite() (exclusive). Leftwards: d=base.left() stepping left() until opposite().
- FL: d=base.left(); while unsupported d=d.left(). FLL, FLLL: extra loops are no-ops; identical to FL. FR/FRR/FRRR identical likewise with right().
- BL/BLL/BLLL: all = base.opposite().left() then skip unsupported; BR/BRR/BRRR with right().
- SameDirection/OppositeDirection: [] (handled in step 5).
(right()/left() are one step on the compass rose of the DirectionFacing enum.)
### 5.2 operators
- **if** cond a b: lazy.
- **union / difference**: both converted; group names (those with a RelationType) expanded via element.supportedDirections(rel) (element must be non-null), dedup; other names appended literally (dups kept inside one operand). union = first expanded + second items not present. difference = first expanded minus items present in second.

## 6. range
min/max are int functions evaluated on demand (`range.min(ctx)`). `(range a [b])`: b default a. `(exact v)`: v,v. `(max v)`: **min=UNDEFINED(-1)**, max v (so `sites Distance` with it is empty, since min<0). `(min v)`: max=INFINITY(1e9). Static ranges precomputed to constants (Exact/Max/Min eval returns constants).

## 7. floats (32-bit f32)
constant; + (binary or list, sum from 0f in order); * (product from 1); -; / (b evaluated first; b==0 throws). Never static. Other float ops unused.
## 8. dim (compile-time ints, all static)
constant, + (binary/list), - , * (binary/list, empty 1), / (truncating; 0 throws), ^ `(int)Math.pow`, min. (abs/max unused.)
## 9. trackStep
BaseTrackStepFunction holds (dim, compass dirn, TrackStepType) read by track construction only; `eval` returns null. Marked unused.

## 10. Items not determined here
- Ordering/content of owned() position lists, topology lists (rows, sides, centre, sitesAtDistance), trajectories and radials: defined outside this package.
- Live Java confirmed the claims marked [ran] and, on 5x5 / 4x4 stacking / 2x4 track boards, the plain results of about 200 expressions over most classes in sections 1 to 4 (order of players/results/rotations, line, group, liberties, stack, where, track move wrap, step distances), IsLoop without surround or path (including gapped rings that still count), Forward/Forwards/Backwards/Rightwards/FL/FLL/BR, IsPath on edges, IsTree and IsRegularGraph. Not run, only read: IsLoop tile paths and surround, IsThreatened, IsPath on cells and vertices, SpanningTree/Caterpillar/TreeCentre positive cases, IsPipsMatch, IsSidesMatch on tiles, isVisible branches, satisfyingSites, SitesWinning, large pieces, hidden information.
- Mini Wars random maps: see 3.14; how to compare them with Java is a decision for the main design.
