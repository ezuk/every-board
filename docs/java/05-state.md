# 05 - Game state storage (Ludii 8ba67089)

Paths: `S/` = `Core/src/other/state/`, `C/` = `Core/src/`, `M/` = `Common/src/main/collections/`.
Constants (`Common/src/main/Constants.java:35-107`): UNDEFINED=-1, OFF=-1, END=-2, NOBODY=0, CONSTANT_RANGE=4,
MAX_PLAYERS=16, MAX_CONSECUTIVES_TURNS=16, MAX_PLAYER_TEAM=16, MAX_PHASES=16, MAX_VALUE_PIECE=1024, MAX_STACK_HEIGHT=32, INFINITY=1e9.
**OFF == UNDEFINED**, so "argument is OFF" and "argument is ignored" are the same value everywhere below.
"who/what/count/state/rotation/value" all default to 0 = empty/none.

---------------------------------------------------------------------------
## 1. Which container state class (S/container/ContainerStateFactory.java)

One ContainerState per `equipment.containers()[i]` (index 0 = board), built in State ctor.

Game predicates (C/game/Game.java):
| predicate | definition |
|---|---|
| isStacking | flag Stacking OR flag Card OR board.largeStack |
| hasLargeStack | board.largeStack (only `largeStack:True`: O An Quan, Laomuzhu, Ceelkoqyuqkoqiji, Yucebao). Only wip/War and wip/Belote contain `(deck` |
| hasCard | flag Card |
| requiresCount | false if isStacking; else true if ANY container isHand; else flag Count |
| requiresLocalState | flag SiteState or hasLargePiece |
| requiresRotation | flag Rotation |
| requiresPieceValue | flag Value or flag Dominoes |
| requiresItemIndices | (players.count+1 < components.length) OR some owner p in 0..=count owns >1 component (components from index 1; Shared owner = count+1 not examined) |
| isGraphGame | flag Graph |
| isDeductionPuzzle | flag DeductionPuzzle |

Flags: `SiteType.gameFlags`: Cell -> {Cell}; Vertex -> {Vertex, Graph}; Edge -> {Edge, Graph} (C/game/types/board/SiteType.java:45-65).
computeGameFlags (Game.java:1335+): board default site; `containers.length>1` adds Cell; then OR of every container, component, region, map, meta, start, end, phase ludeme, plus metadata. Some graph ludemes add Graph alone.
So any reference to a Vertex/Edge anywhere makes it a "graph game".
Metadata flags are ORed in last (Game.java:1335-1421), and `gameFlags` is still 0 while the ludemes compute theirs. For deduction puzzles State is built BEFORE `equipment.clearComponents()` (Game.java:2601-2606), so its sizes use the full component list. That list never holds the numbers that Equipment.java:391-411 means to add for each cell value: `isDeductionPuzzle()` reads `gameFlags`, which is still 0 in `createItems`, so a puzzle gets the default Ball instead (a puzzle with 31 cell values uses the small storage, seen by running two).
`isHand()` is true for Hand, Dice AND Deck (Dice.java:246, Deck.java:360): any dice game that is not stacking therefore has requiresCount=true, and dice containers take step 5.

Checked by running Java: the selection order below, the array presence in FlatState, the PLAYER/INDEX type of Stacks and the Owned table in section 6 match what Java builds for all 1,290 finished games without subgames (default options). Containers built: GraphState 866, FlatState 750, Stacks INDEX 398, FlatVertex 290, GraphStacks 94, small puzzle 19, Stacks PLAYER 16, FlatEdge 13, StacksLarge 8, GraphStacksLarge 4. Large puzzle: none. No finished game uses cards. Boardless and stacking together: Chex, Ringo. Hidden info with stacking: Chex, Minesweeper.

Selection order (Factory:36-140), per container:
1. deduction puzzle -> puzzle state (see 8).
2. hasCard -> `StacksLarge(INDEX_STATE)` (all containers).
3. hasLargeStack -> graph game && container not hand: `GraphStacksLarge`; else `StacksLarge`. (INDEX_STATE)
4. not hand && graph && stacking -> `GraphStacks(INDEX_STATE)`.
5. hand:
   - stacking -> `Stacks` (constructStack).
   - else maxWhat=numComponents (= components.length-1); maxCount = requiresCount ? M : -1, where M = maxCount==0?1:maxCount; maxState = 2+maximalLocalStates (ALWAYS); maxRotation = requiresRotation ? maximalRotationStates : -1; value = requiresPieceValue? maximalValue : -1.
     graph game -> `GraphState`; else `FlatState`.
6. stacking -> `Stacks`.
7. non-stacking board (and any other non-hand): maxCount = requiresCount?M:-1; maxWhat = requiresItemIndices ? numComponents : players.count; if !requiresCount && !requiresItemIndices && !requiresState && !graph -> maxWhat=-1; maxState = requiresState ? 2+maximalLocalStates : -1; rotation/value as above.
   graph: vertex && !cell && !edge -> `FlatVertexState`; edge && !cell && !vertex -> `FlatEdgeState`; else `GraphState`. non-graph -> `FlatState`.
   (Vertex/Edge-only classes only occur when there is one container, because >1 containers adds Cell.)

constructStack: non-hand && !requiresState && !requiresPieceValue && !requiresItemIndices -> `Stacks(PLAYER_STATE=1)`; else `Stacks(INDEX_STATE=2)`. (Args are passed in swapped order but the test is symmetric.)

Sizing helpers (Game.java):
- maxCount(): stacking ->1; dominoes -> components.length; else max(max component.maxCount, max(sum over start rules count*howManyPlace, equipment.totalDefaultSites)).
- maximalLocalStates(): m=2; start rules `state(game)` raise it; die components raise to numFaces, large pieces to walk.len*4; cm = max component.maxState. If nothing raised m: max(cm, players.size()) (players.size = count+1); else max(cm, m).
- maximalRotationStates(): max(#supported Cell directions, #supported Vertex directions) of board topology.
- maximalValue(): max(1024, max component.maxValue).

---------------------------------------------------------------------------
## 2. Common base (S/container/BaseContainerState.java)

- `offset = equipment.sitesFrom[container.index]`. Board offset 0. Hands use global site ids; arrays are indexed `site-offset`.
- `empty`: a Region (bitset) of container-RELATIVE indices. Initially all set; size = board ? topology.cells.size : container.numSites. `reset` sets all again. This differs from the size of the flat cell arrays (section 3), so a board without cells (Ashere: vertices only, but flagged Cell because of its hands) starts with no empty cell and yet stores what is written to cells 0..numSites-1.
  `isEmptyCell(site)` = empty.contains(site-offset). `emptySites()` returns the relative indices ascending. Region iteration is always ascending.
- Dispatch for `what/who/count/state/rotation/value/sizeStack/isEmpty(site, type)`: `type==Cell || type==null || container.index!=0` -> *Cell; Edge -> *Edge; else *Vertex.
  Base sizeStack for Edge/Vertex = what!=0 ? 1 : 0.
- isEmptyVertex/Edge default true; addToEmptyVertex/Edge default no-op; setPlayable default no-op.
- Numbers are stored in ChunkSets: chunkSize = nextPow2(ceil(log2(max+1))) bits (BitTwiddling). HashedChunkSet hash table is `[sites][max+1]`: writing a value >= 2^chunk throws IllegalArgumentException, a value in (max, 2^chunk) throws AIOOBE; negative throws. So the legal range is 0..max. A field whose max is above 65,535 gets 32-bit chunks, for which `1<<chunkSize` is 1 (ChunkSet.java:1403), so that every write other than 0 throws (seen with a test game that has counts up to 90,000 and values up to 100,000).
- addToEmpty/removeFromEmpty(site,type): FlatState ignores type (always the cell set). Non-graph Stacks use the base dispatch (Vertex/Edge: no-op). GraphState / GraphStacks / GraphStacksLarge throw NPE on a null type (as do emptyRegion(null) and GraphState.setSite(null type)), so resolve null to the board default site first.

---------------------------------------------------------------------------
## 3. ContainerFlatState (non-stacking, cell-indexed)

Arrays: who (always, max=players.count+1), what, count, state, rotation, value (only if max>0), playable (only boardless), hidden/hiddenWhat/Who/Count/State/Rotation/Value[player 1..n] bit sets (only flag HiddenInfo). All are sized `container.numSites()`, which for a board is the number of sites of its default type (ContainerFlatState.java:147, ContainerGraphState.java:132), not its number of cells: with fewer default sites than cells, higher cells throw.

Getters:
```
who   = who[i]
what  = what? what[i] : who[i]
count = count? count[i] : ((who[i]!=0 || (what && what[i]!=0)) ? 1 : 0)
state/rotation/value = array? a[i] : 0
isOccupied = count != 0                     // with a count array, who/what do NOT make a site occupied
sizeStackCell = isEmptyCell ? 0 : 1         // based on the empty set
sizeStack(Edge/Vertex) = 0/1 from isEmpty* (which is true -> 0)
*Vertex/*Edge getters = 0
(site, level) getters ignore level
```
`setSite(state, site, who, what, count, st, rot, val, type)` (type ignored):
```
wasEmpty = !isOccupied
if who!=-1: who[i]=who
if what!=-1: (what ?? who)[i]=what        // without a what array, `what` OVERWRITES who
if count!=-1: if count array: count[i]=max(count,0)  else if count>1: throw
if st!=-1:  array? set : (st!=0 ? throw : ignore)
same for rot, val
isEmpty = !isOccupied
if wasEmpty==isEmpty: return                // empty set and playable untouched
if isEmpty: empty.add; if playable && val==-1: checkPlayable(site) and each adjacent cell
else:      empty.remove; if playable && val==-1: playable[site]=false; each unoccupied adjacent cell = true
if playable && what==0 && !wasEmpty:        // regardless of val
    for c in [site] ++ adjacent(site): if !occupied(c): playable[c] = any adjacent(c) occupied
checkPlayable(s): occupied -> false; else any adjacent occupied ? true : false
```
Note `val==-1` (the "not given" value) is what enables playable updates; callers passing val=0 only get the what==0 branch.
- `remove(site,type)`: w=what(site,type); setSite(site,0,0,0,0,0,0); return w. `remove(site, level, type)` ignores level. Hidden bits are NOT cleared by removal or emptying.
- setCount(site,n): ignore -1; if count array set max(n,0), else throw if n>1. setValueCell: ignore -1; set, or throw if nonzero. **Neither updates the empty set** (callers call removeFromEmpty). GraphState inherits both, so they always act on the CELL layer, even for a vertex/edge game. In FlatVertex/FlatEdge and every stacking state both are no-ops.
- addItem*/insert*/removeStack*: no-ops.
- isPlayable = playable? bit : true.
- Hidden getters: false if no arrays; player outside 1..n throws. Setters throw if game has no HiddenInfo.
- reset clears every array except `playable`.

### ContainerGraphState (extends FlatState)
Adds parallel whoVertex/Edge, whatV/E, countV/E, stateV/E, rotationV/E, valueV/E, hidden*V/E, and `emptyVertex`, `emptyEdge` regions (all set initially). Cell part = FlatState.
- Vertex/Edge getters mirror flat rules (what falls back to who; count derived if no array) but index by raw site. Level args ignored.
- setSite: `type==Cell || container.index!=0` -> FlatState.setSite; Edge/Vertex -> same value rules on that layer, emptiness by countEdge/Vertex!=0, no playable handling.
- addToEmpty/removeFromEmpty(site,type) choose the set by TYPE ONLY (Cell uses site-offset); emptyRegion(type) likewise.

### ContainerFlatVertexState / FlatEdgeState (single layer)
- Only the vertex (edge) arrays matter. whoCell=whatCell=0. isEmptyCell (and the other unused layer) = true. isPlayable = true.
- setSite ignores `type` and writes the single layer (same value rules; count-based occupancy).
- `sizeStack(site,type)` returns 0 unless type is exactly Vertex (Edge); then what!=0?1:0.
- addToEmpty*/removeFromEmpty* all act on the one set; emptySites/numEmpty use it.
- setCount/setValueCell are no-ops. remove(site,type) = what(site,type) then setSite(all 0).
- `ContainerFlatEdgeState.valueEdge` calls itself without end when piece values are stored (:1576), so an edge-only game with piece values ends in StackOverflowError (seen by running one). No finished game has both.

---------------------------------------------------------------------------
## 4. Stacking states

### 4.1 ContainerStateStacks (S/stacking/ContainerStateStacks.java)
`chunkStacks[cells]`: lazily created HashedChunkStack (null until first touched). ChunkStack (M/ChunkStack.java) = size + chunk arrays what, who (type>0), state/rotation/value (type>=2), hidden sets per player if HiddenInfo (type1: hidden, what, who only).

ChunkStack primitives:
```
getters (no level): size>0 ? a[size-1] : 0
getters (level):    level<size ? a[level] : 0
who with type 0 reads what (never used here); type 1: state/rotation/value always 0, setters ignored
setters(level): only if level<size; setters(no level): only if size>0
incrementSize: size++        decrementSize: if size>0 size--   (chunk data NOT cleared)
```
Hence a level that was never cleared keeps stale data which the next push inherits.

Container ops (i = site-offset):
- `addItem(site,what,who)`: create; size++; top.what, top.who. state/rotation/value/hidden NOT written (inherit stale). Boardless: see playable.
- `addItem(site,what,who,state,rot,value)`: also writes the three.
- `addItem(..., hidden[], masked)`: ignores hidden; same as 3-arg.
- addItem* do **not** update `empty`; the caller calls removeFromEmpty.
- `insertCell(site, level, what, who, st, rot, val)`: -1 -> 0. level==size: push all 5. level<size: size++, shift levels >= level up by one (what,who,rotation,value,state; NOT hidden), write at level. level>size: nothing. Updates empty from size 0<->nonzero. Does not touch playable.
- `setSite(site,...,type)`: acts only if `type==Cell` (null or other: nothing). Writes non-(-1) fields to the TOP; **does nothing on an empty stack** (no push; count ignored). Its empty/playable bookkeeping compares the empty set before/after, which never changes, so it never fires.
- `setSite(site, level, ...)`: same, at `level` (< size).
- `remove(site, type)` (top): w=top.what; set what,who,state,rotation,value=0; size--. Return w. null stack -> 0. Hidden bits remain.
- `remove(site, level[, type])`: w=what(level); for l in level..size-2: copy what,who,state,rotation,value from l+1; then set TOP what=0, who=0 only; size--. **state/rotation/value stay stale in the freed slot; hidden bits are not shifted or cleared.** If level>=size (size>0) it removes the top this way and returns 0.
- remove* never update `empty` or playable.
- `removeStack(site)`: XOR out the stack's hash, set null. Empty set not updated.
- countCell = who(top)==0 ? 0 : 1 (neutral pieces count 0). isOccupied = stack!=null && what(top)!=0. isEmptyCell = empty set. sizeStackCell = size. Vertex/Edge sizes and getters 0.
- isPlayable throws if not boardless. Hidden queries: false if no HiddenInfo; with HiddenInfo and a never-created stack -> NPE (both get and set). Level-based only; level>=size -> false / ignored.
- Height > 31 levels throws (hash tables have 32 entries; size index 32 invalid).
- Capacities differ from the flat ones in section 1: what 0..numComponents, who 0..players.count+1, state 0..maximalLocalStates (no +2), rotation 0..maximalRotationStates, value 0..1024 (MAX_VALUE_PIECE, NOT maximalValue).
- setValue etc. with a value beyond chunk capacity throws (state capacity from maximalLocalStates, value chunk 16 bits).

Boardless playable (board container): addItem: playable[site]=false, each unoccupied adjacent cell = true. Nothing else maintains it here (setSite path is dead).

### 4.2 ContainerGraphStateStacks
Cells behave exactly as 4.1 (super). Extra `chunkStacksVertex`, `chunkStacksEdge`, emptyVertex, emptyEdge, playableVertex/Edge (boardless only).
Same push/remove/removeStack semantics for vertex/edge stacks, raw site index. Differences:
- `insertVertex` with level==size calls `setValue(state, 0, value)`, whose signature is (val, level): it writes value **0 at level=`value`** (no-op unless value<size). So value 0 or -1 zeroes the value of LEVEL 0, and the new top keeps the stale value of its slot (ContainerGraphStateStacks.java:587). insertEdge is correct (:697).
- remove(site, level, type) frees the top clearing only what/who (as 4.1; :1003-1044).
- remove(site,type) and remove(site,level,type) with a null type act on the EDGE stack (:969, :1003). The int-only `remove(site,level)` is not overridden, so it always acts on the CELL stack. ActionSetValue and ActionPromote with a level call that overload, then insert/add with the real type: on a vertex/edge stack the old entry is NOT removed and the stack grows.
- who/what/state... null stack -> 0; countVertex/Edge = who==0?0:1.
- setSite Vertex/Edge: writes top only, no-op on empty stack (same dead bookkeeping).
- Vertex/Edge addItem never touch playable.

### 4.3 ContainerStateStacksLarge (cards, largeStack) - quirk-heavy
`listStacks[cells]` of ListStack (M/ListStack.java), all pre-created at construction and at reset (reset allocates `totalDefaultSites` entries, ctor allocated container cells). Uses growable int lists; **it never updates any hash**.

ListStack:
```
size is separate from list lengths
what()   = size>0 && what nonempty ? what[last]     : 0
who()    = size>0 && type>0 && who nonempty ? who.getQuick(size-1) : 0     // indexed by size!
state/rotation/value() = size>0 && list nonempty ? list[last] : 0
x(level) = level<size && level<list.len ? x[level] : 0
setWhat(v) APPENDS (always); setWho(v) appends (type>0); setState/Rotation/Value(v) append (size>0, type>=2)
setX(v, level): overwrite only if level<size && level<len
remove(): pop last of each non-empty list.  remove(level): removeAt(level) in each list that has it
```
(Trove getQuick has no bounds check: an index >= len but < capacity returns 0 or a stale value left by an earlier removal; beyond capacity (initially 10) throws.)

Ops:
- addItem(what,who): size++, append what, who only (state lists fall out of alignment). 6-field addItem appends all five.
- setSite(..., type==Cell): **appends** non-(-1) values without changing size (setWhat appends even when size 0; setState etc. only when size>0). Empty-set bookkeeping never fires.
- insertCell: level==size as push (with -1->0). level<size: size++; shift loop `set(x(i), i+1)` for i=size_old-1..level — the write at i+1==old len is silently dropped, so lists do not grow: the old top element is lost, then position `level` is overwritten. Updates empty on 0<->nonzero.
- remove(site,type) (top): w=what(); size--; pop all lists.
- remove(site,level,type): w=what(level); removeAt(level); size--.
- remove(site,level) (int only; used by e.g. ActionPromote lines 157/221): w=what(level); shift-copy down with set; then `setWhat(0); setWho(0)` **append** zeros; size--. Afterwards what() reads 0 while size may be >0.
- removeStack: entry = null; getters then 0; a later addItem throws NPE. Empty set not updated.
- countCell = who==0?0:1; isOccupied = what!=0; isPlayable = entry!=null; setPlayable no-op.
- Copying a state (new Context/TempContext) after removeStack left a null entry throws NPE (`new ListStack(null)`). Trove's copy constructor allocates capacity = size (TIntArrayList.java:106), so in a copy the "capacity" above is the list length at copy time, not 10: any getQuick past the end throws there.
- Hidden: the per-player hidden lists are created empty and never appended to: getters with level<size return false (level<10, else throw; in a copied state capacity is 0, so they always throw); setters with level<size throw AIOOBE (ListStack.set on empty list).
### ContainerGraphStateStacksLarge
Same, plus vertex/edge ListStack arrays and empty sets. Top removal uses `listStacksX[site-offset]`. insertVertex/insertEdge: level==size uses `setValue(0, value)` = set(val=0, level=value) (no append); level<size behaves like the cell version but indexes raw site. `remove(site, level, type)` with type==Cell calls super and **discards the result, then falls through to the edge branch** (removes the edge stack entry at that level too and returns its what).

---------------------------------------------------------------------------
## 5. Who maintains the empty set (important)
Automatic: flat/graph `setSite` (occupancy change); stack `insert*`.
Not automatic: stack add/remove/removeStack/setSite, flat setCount/setValueCell. Actions (ActionAdd, ActionMove*, ActionRemove*, ActionPromote, ActionSubStackMove, ActionInsert, ActionCopy, ActionMoveN) call removeFromEmpty/addToEmpty themselves; e.g. ActionRemoveTopPiece: if stacking, `if sizeStack==0 addToEmpty`. ActionPromote (stacking) updates only the CELL set (addToEmptyCell/removeFromEmptyCell) whatever the type. ActionCopy (stacking, addItem path) pushes back onto `from` without removeFromEmpty, so a site that the inner move emptied stays in the empty set.
ActionAdd type/container: null type -> board default site; `to >= #elements(type)` -> Cell; container = type==Cell ? containerId[to] : 0. (Remove, SetRotation, SetValue and SetHidden* use containerId[to] whatever the type, 0 if out of range. A flat hand takes a rotation or value of any type; a stacking one leaves it out unless the type is Cell.)
ActionAdd non-stacking: if what(to)==0: setSite(who,what,count,state,rot, value=(dominoes?1:value)) and owned.add; else setSite(-1,-1, requiresCount? old+count : 1, state,rot,value) (no owned change).
ActionAdd stacking: level=sizeStack; if any of state/rot/value != -1 use 6-field add (-1->0) else 3-field (stale inheritance); removeFromEmpty; owned.add(owner,what,to,sizeStack-1,type). The non-stacking block then ALSO runs: what(to)!=0 so setSite(-1,-1,1,state,rot,value) on the top. That is a no-op repeat in Stacks/GraphStacks, but in the *Large states it APPENDS each of state/rot/value != -1 a second time.
Large pieces (to < board numSites): for each occupied loc removeFromEmpty, setCount 1; dominoes: locs 0-3 value=value1, 4-7 value2, setPlayable false.

Playable reset: `State.resetStateTo` (start of every game) - if boardless and centre cell (topology.centre(Cell)[0]) empty, setPlayable(centre,true) (done here, on Context.reset, not in the State copy constructor); its hash effect is then overwritten by the copied stateHash (State.java ~1100). `(sites Playable)` on non-boardless boards does not read the bitset (move 0: centre; else empty cells around occupied ones); on boardless it lists board indices ascending with isPlayable.
Undo does not restore playable: it re-derives it from the `what==0` branch of setSite (playable = some neighbour occupied), so after apply+undo of the first move the centre is no longer playable. It matters where a move is tried on the live context: (no Repeat) and Automove (Trax is the only shipped `(automove)` game).

---------------------------------------------------------------------------
## 6. Owned (S/owned/*) — iteration order matters

Choice (OwnedFactory), on raw flags:
| condition | class |
|---|---|
| Cell && !Edge && !Vertex, stacking | CellOnlyOwned |
| Cell only, not stacking | FlatCellOnlyOwned |
| Vertex && !Cell && !Edge, not stacking, every owner p in 0..count+1 owns <=1 component, **counting component 0 for owner 0** (so any neutral piece rules this out) | FlatVertexOnlyOwnedSingleComp |
| Vertex only, not stacking, otherwise | FlatVertexOnlyOwned |
| everything else | FullOwned |

OwnedIndexMapper: for each player p in 0..=count+1, components with owner==p get dense indices 0.. in ascending component id. Component 0 is a real Piece "Disc" owned by Neutral (Equipment.java:296-298), so for player 0 mapped index 0 is component 0 and real neutral pieces start at 1; `positions(0)` has that extra first entry, and add/remove(0, comp 0) works instead of throwing. (After clearComponents in deduction puzzles components = [null].) reverseMap inverts. Player dimension of location tables is players.size()+1 = count+2 (includes 0 and Shared).

| class | storage | add | remove (no level) | remove(level) |
|---|---|---|---|---|
| Flat* | [p][comp] int list (SingleComp: [p]) | append | **swap-remove**: first index of site; move last into it; pop (one entry only; no-op if absent) | same as no level |
| CellOnly | [p][comp] list of (site,level), add without level = level 0 | append | remove ALL entries with that site, order preserved | remove entries (site,level) of that comp, then decrement level of EVERY entry (all players/comps) with same site and level>removed |
| FullOwned | [p][comp] list of (site,level,type) | append | remove all with site (and type, if type!=null), order preserved | as CellOnly with type filter; the decrement's type check is `type==null || i >= removedList.size() || entry.type==type` where i = the other entry's mapped comp index — so it can decrement entries of another site type |

removeNoUpdate = remove(level) without the decrement. `i >= removedList.size()` uses the size AFTER the removal (FullOwned.java:219-255). add/remove of an unmapped comp indexes -1 and throws in every class except SingleComp, which ignores the comp. `levels()` of an unmapped comp: CellOnly throws, FullOwned returns empty.
Owned can go stale, and the stale entries are visible to queries: ActionPromote (stacking) skips owned.remove when the promoted piece was the only one on the site, and with a level it records the pushed piece at `level` although it is on top; ActionMoveN appends `to` on every move, so a site may appear several times (Flat queries do not dedup and each swap-remove takes one entry).
(no Repeat) and Automove apply+undo on the LIVE context; Move.undo restores Owned and OnTrackIndices from a snapshot copy (Move.java:752-753, State.setOwned), so list order is unchanged by the test. But setOwned installs a NEW object: a `ForEachPiece` iterator that is still running goes on with the old one, which stays as the first failed move left it. Its lists are live for `FullOwned` and `CellOnlyOwned` (also for the flat classes with role All/Each, whose `positions` are fetched anew for each piece), so pieces can be skipped or looked for where they are not.

Queries (order):
- `sites(p, comp)`: list order (Full/CellOnly: first occurrence dedup). unmapped comp -> empty. Flat returns a copy.
- `sites(p)` and `sitesOnTop(p)`: concatenation over mapped comps in ascending index, within comp list order (Full/CellOnly dedup sites, across comps too and ignoring site type). **sitesOnTop does not check tops** — identical to sites.
- `levels(p, comp, site)`: levels in list order (Flat: unsupported).
- `positions(p, comp)`: the list (Full/CellOnly: live reference; Flat: fresh copies). `positions(p)`: array indexed by MAPPED index (SingleComp: always length 1, even for players with no component).

---------------------------------------------------------------------------
## 7. OnTrackIndices (S/track/OnTrackIndices.java)
Created only if game has tracks AND flag InternalLoopInTrack. Per track: counts[what 0..components.length-1][trackPosition] all 0; map site -> ascending list of track positions (duplicates when the track revisits a site).
add/remove(track, what, n, index): counts[...][index] +/- n. indicesWithWhat: ascending positions with nonzero count. locToIndexFrom(site, from): positions > from (strict).
Usage quirk: ActionAdd adds `count` (not 1) at only the FIRST position of the site, and in STACKING games it does so TWICE (once in applyStack, once at the end of apply; also for what==0, row 0); ActionInsert adds 1 at the first position; ActionMoveTopPiece / ActionMoveN take from the first position of `from` whose count is >0 and add at the first position of `to` after it, else the first position of `to` (MoveN moves `count`, but entering from off the track adds only 1); ActionRemoveTopPiece subtracts 1 at EVERY position of the site (counts can go negative). ActionMoveStacking, ActionSubStackMove and ActionPromote do not update the indices.
Copy is deep for counts; TempContext uses copy-on-write per track (same behaviour). Initially populated only through actions.

---------------------------------------------------------------------------
## 8. Deduction puzzle states (S/puzzle/*)
Factory: n_e = edgeRange max-min+1, n_v = **cellRange** max-min+1 ; if components.length>31 (numComponents+1>31) or n_e>31 or n_v>31 -> Large else small.
Small: per vertex/edge/cell a ChunkSet domain; n = range.max+1 (separately vertex/edge/cell), chunk = nextPow2(n); initially bits 0..n-1 set. (If factory chose small but any max+1>31, the arrays are never allocated.)
Large: List<BitSet> per element with n = max-min+1 bits, set 0..n-1 (values are still used as bit indices).
- what(x) = the single set bit index if exactly one bit set else 0. isResolved = exactly one bit. who = count = (what!=0)?1:0 (Large: whoCell always 0). sizeStack(site,Cell) = resolved?1:0 (so a cell resolved to value 0 has size 1, who 0), but sizeStack(site,Edge|Vertex) = what!=0?1:0 (BaseContainerStateDeductionPuzzles.java:397-406), so an edge/vertex resolved to 0 has size 0.
- set(var,v): domain := {v}. toggle: flip bit. bit(var,v) does not check v: past the chunk it reads the next variable's bits (small).
- addToEmpty/removeFromEmpty with a Vertex or Edge type changes the one (cell) set, at indices that may exceed the number of cells. resetVariable(type,var,num): small sets low `num` bits (OR; does not clear higher ones); Large re-sets 0..nbValues-1 ignoring `num`, and edges/cells not offset.
- values(type,var): BitSet of domain (small: a fresh copy; Large: the live set, so a caller's edit changes the state). state/rotation/value = 0. remove returns 0 and does nothing; addItem/insert no-ops; setSite throws; isPlayable/isOccupied throw.
- `empty` region sized totalDefaultSites (ctor), reset to container.numSites; never updated by set/toggle. isEmptyVertex/Edge = true.
- Puzzle states never update any hash.

---------------------------------------------------------------------------
## 9. Hashing

Zobrist: SplitMix64 seeded 3544273448235996400, tables drawn sequentially. Only equality matters for play (all uses are `==`/contains), so any good random table reproduces behaviour; what matters is WHICH data is included.

### stateHash (the "positional" hash)
XOR of per-container contributions plus a few State items. Contribution rules:
- Flat arrays (who, what, count, state, rotation, value, and vertex/edge layers): every chunk set site s contributes h[s][v] (including h[s][0]; setChunk XORs h[old]^h[new]). Equal contents <=> equal hash.
- playable and ALL flat hidden bit sets: XOR h[site] when bit set. So flat hidden info is part of stateHash.
- Stacks (4.1/4.2): per stack: sizeHash[size]^sizeHash[0], plus per level and field h[l][v]^h[l][0]; updates only via levels < size. Writes of 0 before pop cancel; **stale state/rotation/value left after a level-removal remain XORed into the hash** (and into the stack's own zhash), so two visually identical positions can differ. Re-pushing the slot with 3-field add keeps them (now legitimately). Hidden bits of chunk stacks are NOT hashed.
- StacksLarge / GraphStacksLarge / puzzle: contribute nothing (flat hand containers in the same game still do; in card/largeStack games all containers are Large, so stateHash sees only State items).
- State items in stateHash: playerOrder (on swap), teams (setPlayerToTeam), tempValue (table index old+5 and new+5, table length totalDefaultSites*max(1,maxCount)+5: State.java:409,1483; a larger temp value throws). Phases only if flag HashPhases — **no ludeme ever sets HashPhases or HashAmounts**, so neither phases nor amounts are hashed.
Not in stateHash: mover, scores, counter, dice sums, currentDice, diceAllEqual, pot, trump, pending, votes, propositions, remembered values, value map, values-per-player, visited, sitesToRemove, dominoes, numTurn.

### fullHash() (the "situational" hash) State.java ~313
moverHash ^ nextHash ^ prevHash ^ activeHash ^ checkmatedHash ^ stalematedHash ^ pendingHash ^ stateHash ^ consecutiveTurnHash(numTurnSamePlayer) ^ scoreHash ^ amountHash(always 0) ^ passHash(numConsecutivePasses)
- consecutiveTurn: table[0][n] if n<16 else table[1][n%16].
- passes: cap=2*players+1; table[n<cap?0:1][n<cap?n:n%cap].
- score (only flag HashScores = game uses SetScore/AddScore): XOR out old, XOR in new; index: >1024 -> high[s%1024]; <0 -> high[(-s)%1024]; else low[s] (so -5 and 1029 collide).
- pendingHash: every setPending(v) XORs h[(v+1) mod (totalDefaultSites+2)] even if v already present (values that far apart collide; v=-2 throws); rebootPending XORs once per distinct value. Setting the same value twice cancels, and leaves a residue after reboot. removePendingValue does not touch the hash. setPending works (hash only) even if pendingValues is null.
- activeHash toggled per player by setActive; updateHashAllPlayersInactive sets it to 0. clearTriggers/clearStalemates zero their hash.
- numTurn hash (playerNumSwitchesHash) exists but is not included.
`equals` = fullHash equality; `hashCode` = low 32 bits.

fullHash(context) = fullHash ^ lastFrom[(lastFrom+1) mod] ^ lastTo[(lastTo+1) mod]: no caller in Core game logic (AI only).
canonicalHash(validator, whoOnly): board container only; min over (player permutations if players<=4 else identity) x rotations x (none + each reflection) of a remapped XOR; returns stateHash if result is 0; puzzles/Large return 0. No caller in game logic; skip unless needed for AI.

### storedState
`storedState: long = 0`. ActionStoreStateInContext: storedState = state.stateHash (undo restores). `(do ... ifAfterwards)` AvoidStoredState keeps move m iff stateHash after applying m (on a TempContext) != storedState. Before anything is stored that compares with 0, which is the hash of an empty stacking board but never that of an empty flat one.

### Repetition histories (Trial)
`previousState` and `previousStateWithinATurn` lists of longs; consumers: (is Repeat), (is Cycle), (no Repeat), (do ...) check (Do.java:285-305, the Do check is skipped for pass moves): Positional -> stateHash in previousState; PositionalInTurn -> stateHash in within-turn list; Situational / SituationalInTurn -> fullHash likewise.
How each consumer gets its hash (this decides what fullHash sees):
- (is Repeat): the live state as is. During end rules the current position has not been appended yet.
- (no Repeat): NoRepeat.java:60-124 applies m on the LIVE context with move.apply only (no rebootPending, no end rules, no mover rotation), hashes, then undoes. Pass moves always allowed. Checked by starting every finished game with default options: none combines it with stacking, boardless or chance, so residue left by undo does not matter there. It does in other games. Left behind: evaluation variables, stalemated flags, triggered flags (always cleared, whatever they were), stacks rebuilt level by level (state/rotation/value of levels that the action did not store), the state/rotation/value of an empty flat site where a piece was added (every such ActionAdd marks itself as one of a large piece, so its undo only clears the site), a hand's state set by SetState (undo compares the site number with the size of the hand), sites that Promote/Insert/Copy took part in, a forgotten value put back in front, playable cells, and the hash: scores are written back to the raw array (fullHash keeps the marks of the tried scores) and pending values are set again one by one (values set twice get other marks). The undo of SetVar removes the name when it held -1 before, so a variable stored as -1 is gone once a tested move sets it (same for Automove) [ran]. With chance in the game, the undo ends with `game.moves(context)` (Move.java, end of undo), which draws again, tests its own moves and so calls itself: only a turn without moves to test ends it. Most such games die with a StackOverflowError; the others draw extra numbers [ran].
- Actions store what was there only the first time they are applied (`alreadyApplied`). Automove tries the same move once per round and (no Repeat) tries it again, so its own actions and the forced moves bring back what they met in the first try, even if a try in between left something else there. With pieces that are removed at the end of the turn, moves can then be forced without end. Consequents are evaluated anew each time, and store anew.
- (do ... ifAfterwards): Do.java:270-308, m.apply on a TempContext; then **if mover==next, next:=prev** BEFORE the hash and before ifAfterwards is evaluated, so fullHash and the condition see the altered next.
- (is Cycle) (IsCycle.java:40-75; 9 games): c = n*n (n = player count); false if previousState.size() < 3c; true iff the last c hashes equal the c before them AND the c before those, position by position. Not a set test. Reads previousState, which CycleDetection fills after every apply.
Appending — after start rules (Game.java ~2790) and after every apply (Game.java ~3146), in this order:
```
if (usesPositionalInGame && mover != prev) prev.add(stateHash)
   (in apply only: else if hasCycleDetection: prev.add(stateHash))
if usesPositionalInTurn:  if mover!=prev {within.clear()}; within.add(stateHash)
(apply only) if usesSituationalInGame && mover != prev: prev.add(fullHash)
(apply only) if usesSituationalInTurn: if mover!=prev {within.clear()}; within.add(fullHash)
```
(start rules only do the two positional ones, never the cycle one.) In apply these run at Game.java:3145-3178, BEFORE the rotation at 3200-3216: `mover` = the player who just moved, `prev` = the mover of the move before. So with several moves in one turn only the position after the FIRST move of the turn enters previousState, and `within` is cleared at that first move. fullHash is taken with the pre-rotation mover/next/prev. If the move ended the game, prev was already set to mover (3112-3114): no in-game append (the cycle append still happens) and `within` is not cleared.

---------------------------------------------------------------------------
## 10. State fields (S/State.java)

| field | type / size (n = players.count) | initial | notes |
|---|---|---|---|
| mover,next,prev | int | initialise: 1, (n>1?2:1), 0; Simulation mode 0,0,0 | |
| triggered | bitmask, bit p-1 | 0 | `(trigger)`; isTriggered ignores the event name |
| stalemated | bitmask | 0 | |
| containerStates | [] | | deep-cloned on copy |
| counter | int | -1 | +1 per non-setup applied move; `(set Counter)` |
| tempValue | int | -1 | |
| pendingValues | int hash set | null unless flag PendingValues | isPending = non-empty (false if null) |
| amount | [n+1] | zeros, only if Bet flag | amount(p)=0 if null; setAmount only for 0<p<=n |
| moneyPot | int | 0 | |
| currentPhase | [n+1] | only if rules.phases; else currentPhase(p)=0 | initPhase: first phase whose role owner == pid or role==Shared (phases without owner skipped), else 0 |
| sumDice / currentDice | [#dice hands] / [hand][locs] | 0 | only if hand dice |
| diceAllEqual | bool | false | |
| valueMap | string->int | only flag MapValue | getValue(key) absent -> -1 (OFF); setValue overwrites |
| numTurnSamePlayer | int | 0 | |
| numTurn | int | 1 | |
| trumpSuit | int | -1 | |
| propositions, votes | int lists | only flag Vote | cleared by initialise |
| isDecided | int | -1 | reset to -1 at start of every Game.apply |
| valuesPlayer | [players.size()+1 = n+2] | -1 | `(set Value Player)` |
| rememberingValues | int list | empty, always | unnamed `(remember Value)` appends |
| mapRememberingValues | name->list | only flag RememberingValues | list created on first add (get then put; `computeIfAbsent` would order a bucket the other way); removed when emptied by forget/undo |
| notes | map move->(player->string) | only flag Note | same move+player overwrites; getNote absent -> null. A copied State shares each move's inner map with the original |
| owned | Owned | | |
| onTrackIndices | | see 7 | |
| visited | BitSet(board.numSites) | only flag Visited | visit(s) only if 0<=s<BitSet.size() (multiple of 64) |
| sitesToRemove | int list | only flag SequenceCapture | order preserved, duplicates allowed (by list); removeSitesToRemove removes first occurrence; regionToRemove = sorted set (empty if null) |
| teams | [n+1] | only flag Team; initialise teams[i]=i | playerInTeam false / getTeam -1 if null or pid out of range |
| playerOrder | [n+1] | identity | swaps; not reset by initialise (but reference state is identity) |
| remainingDominoes | int list | only if any component name contains "Domino" | Game.start appends ids 1..components.length-1; adding/removing a domino calls remove(value) (first occurrence) |
| storedState | long | 0 | |
| numConsecutivePasses | int | 0 | pass ? +1 : 0 |

Player order API: currentPlayerOrder(p)=playerOrder[p]; originalPlayerOrder(id)= index p>=1 with playerOrder[p]==id (throws if none); playerToAgent(i): i>=len -> i; playerOrder[i]==i -> i; else index holding i, or -1. swapPlayerOrder swaps the two entries whose values are player1/player2. orderHasChanged = any non-identity.

initialise(game) (run once on Game.stateReference): zeroes all hashes (including those XORed in ctor), mover etc, pot, resets containers, amount, valuesPlayer=-1, new notes, phases, votes/propositions/isDecided, teams, diceAllEqual. Does NOT touch counter, temp, pending, visited, etc.
Each game: Context.reset -> resetStateTo(stateReference) (copy of everything incl. hashes; plus boardless centre playable). Unless `stochasticStartingRules`, later starts of the same Game object copy the cached post-start context (Game.java:2696, 2811). That flag is set only by a start RULE with the Stochastic flag (1374), so deck shuffles do not set it: a second start reuses the first shuffle.
TempContext copies with CopyOnWriteState (identical semantics).

### Turn-time updates (Game.applyInternal, C/game/Game.java ~3020-3250)
1. isDecided=-1. If move is pass and mover not flagged stalemated: recompute stalemated.
2. rebootPending() (pending values live exactly one move; set during move.apply survive to next).
3. move.apply.
4. If trial.numMoves > numStartingAction: end rules (phase end, then game end, then turn/move limits); if game over: prev=mover (mover unchanged); else for each pid 1..n apply the first nextPhase whose who is pid or n+1 (Shared) and whose eval != -1. Then counter++ (in both cases).
5. Repetition appends (section 9) — **they run BEFORE the rotation below**, so they see the pre-rotation mover/prev.
6. If still active: visited: if mover!=next clear, else visit(from), visit(to). prev=mover; mover=next; if prev==mover && !isSwap numTurnSamePlayer++ else {numTurnSamePlayer=0; numTurn++}; next = mover%n+1 advancing (wrap) past inactive players; passes update.
7. sumDice[h] = sum over die sites of faces[state] (currentDice NOT refreshed here; only at game start and by die actions; ActionUseDie sets it to 0). Then trial.saveState.
Stalemated flag is also set = (legal moves empty) for mover when Game.moves computes moves while active, but Trial.setLegalMoves (Trial.java:292) has already added the forced pass, so in alternating games moves() always stores false. True comes only from computeStalemated.
(CanMove with Visited temporarily visit/unvisit last from/to.)

pending: setPending(-1) stores 1. restorePending(set) = reboot then setPending each (no-op if set null). `(sites Pending)` = sorted region; `(value Pending)` = the element if size==1.
`(value Pending)` is 0 when the set has 0 or 2+ elements (ValuePending.java:41).
Votes: ActionVote appends; when votes.size==n it takes the most frequent vote (tie: the one cast first) and sets isDecided to it ONLY if its count > n/2 (integer division), then clears propositions and votes in both cases.
ForgetValue removes the FIRST occurrence. mapRememberingValues is a HashMap: `(forget Value All)` without a name forgets unnamed values in list order, then each named list in keySet order (ForgetValueAll.java:74-99), which fixes the order of actions in the recorded move.
Undo snapshot: Context.storeCurrentData (Context.java:1725-1764) stores deep copies of the lists above plus Owned, OnTrackIndices, pending, visited; it does not store temp, votes, notes, diceAllEqual, or value map (their actions undo themselves, not always exactly: see (no Repeat) in section "Hashes").

---------------------------------------------------------------------------
## 11. Start-of-game placement relevant to state (Game.start)
Order: reset; dominoes list; place dice into dice hands ("Die1".."DieN" via PlaceItem); for each deck, place all cards in random order (repeatedly idx=rng.nextInt(remaining.size), take and remove); start rules; meta rules; record starting positions per `what` over board default-site elements; dice currentDice/sumDice from faces[state]; repetition appends; saveState.
