# Game lifecycle: create, start, moves, apply, end rules, phases, meta rules, matches

Reference: Ludii `8ba67089`. Paths are relative to the checkout; `G` = `Core/src/game`, `O` = `Core/src/other`.
"Quirk" marks behaviour that looks like a bug but must be reproduced.

## 0. Constants (Common/src/main/Constants.java:35-115)
MAX_PLAYERS=16, MAX_CONSECUTIVES_TURNS=16, MAX_PHASES=16, MAX_VALUE_PIECE=1024,
DEFAULT_TURN_LIMIT=1250, DEFAULT_MOVES_LIMIT=10000, OFF=-1, UNDEFINED=-1, END=-2, NOBODY=0,
CONSTANT_RANGE=4, DEFAULT_NUM_PLAYERS=2.
`Status{winner:int, endType: NoEnd|Unknown|NaturalEnd|MoveLimit|TurnLimit}`; equality/hash use winner only.
`trial.over()` == status is set. winner: 0 nobody, p, n+1 (Tie), -1 (Abandon/Crash).

## 1. Game construction
- `players == null` -> 2 players (G/Game.java:278+). Player list slot 0 is null; `players.size() == n+1`; `count() == n`.
- Mode: n==0 -> Simulation; n==1 -> Alternating (declared mode ignored); else declared mode, else Alternating.
- Player(i) gets `enemies = [1..n] minus i`, optional facing direction.
- Missing equipment -> 3x3 square board. Missing rules -> Add Mover piece to Empty, `(is Line 3)` -> Mover Win (Game.java:2460-2540).
- `Rules(play,end)` = one phase "Default Phase", owner Shared, no nextPhase, no phase end. With `phases:`: a phase without play takes the top-level `play`; if both exist the phase play becomes `(or phasePlay topPlay)` in that order (G/rules/Rules.java:96-108). Top-level `end` is the game end.
- Phase owner defaults to Shared.

## 2. create() order (Game.java:2455-2670)
1. defaults (above); `equipment.createItems` (section 3).
2. For components 1..: tiles with numSides==-1 get `board.cells[0].edges.len`. Name suffix: skip names containing "Domino" or "Die". If n != 1: append `role.owner()` when role==Neutral or owner in 1..16 (P*, Team*). Shared role (owner 0, not Neutral) gets no suffix. If n==1: only Neutral gets suffix ("Name0").
3. Build tracks, then compute maps.
4. For each player j in 1..=n with a direction: every component owned by j gets that direction.
5. handDice / handDeck = containers that are dice / deck, in container order.
6. gameFlags = computeGameFlags (section 4). If UsesSwapRule: metaRules.usesSwap = true.
7. stateReference = new State. If deduction puzzle: components cleared to `[null]` AFTER this (`clearComponents`, Equipment.java:839), so a running puzzle has NO components at all (checked on Sudoku: components = [null], maxCount = 81 sites).
8. index components (e = 1..), name maps (container name, component name).
9. stateReference.initialise (section 5.2).
10. preprocess: regions, start rules, end rules, phases (play, nextPhase, phase end). `static` regions are precomputed here. Votes and proposals get their numbers in this order, and those in the `then` of a rule before those in the rule itself (Moves.preprocess).
11. precompute distance-to-region tables; (performance only: action caches, custom playouts).

## 3. Equipment creation order (G/equipment/Equipment.java:286-621)
- component 0 = dummy "Disc" Neutral.
- items are **stably sorted** by ItemType ordinal: `Container(board) < Hand < Fan < Dice < Hints < Regions < Map < Dominoes < Component`. Container and component indices follow this order (dice and cards are generated while processing containers, so they precede ordinary pieces).
- Hand with role Each -> clones for pid 1..=n named `<name or "Hand"><pid>`. A hand with no name -> `"Hand"+owner`.
- Dice: a new Dice container appends components `Die{indexDie+i}` for i in 0..numLocs (indexDie global, starts at 1). If an earlier dice container has the same owner (and is not equal to it), the new dice still append Die components but the earlier container is **replaced** by a merged Dice with numLocs = sum (no new container).
- Deck: appends `Card{k}` components, k global from 1; loop `for suit in 1..=suits { for c in 0..cardsBySuit }`. `deck.indexComponent` records their component indices.
- Component with role Each -> one clone per pid 1..=n (name = class name if unnamed; suffix added later in create). Unnamed non-Each component: `ClassName + owner`.
- Dominoes generate their list in place.
- If only the dummy component exists (and not a deduction puzzle): add `Ball{pid}` per player.
- Deduction puzzle: Equipment.java:391 has code making pieces "min".."max", but it is **dead**: `isDeductionPuzzle()` reads the `gameFlags` field, which is still 0 until create() step 6 (Game.java:2596) and createItems runs before it (:2531). A default Ball1 is created instead (:525) and then cleared in step 7. Values come from the board ranges, never from components.
- initContainerAndParameters (Equipment.java:648+): per container build topology (index e); `sitesFrom[0]=0`, `sitesFrom[i] = sum of previous`, where the board contributes `max(cells.len, defaultSiteElements.len)` and others contribute numSites. `offset[site]` = local index within container; `containerId[site]` maps site -> container. Container.numSites = element count of defaultSite if not Cell, else stored numSites.
- Tracks get trackIdx = position; ownedTracks[p] = tracks with owner p (p in 0..=n+1).

## 4. Game flags
computeGameFlags ORs (Game.java:1334-1427):
board default SiteType (Vertex|Edge -> +Graph); `Cell` if more than one container; every container/component/region/map gameFlags (only Boardless -> Boardless, Card -> Card, Map pairs); meta rules; start rules; end rules; each phase (play moves, nextPhases, phase end); any die -> Stochastic; any large piece -> LargePiece; mode Simultaneous -> Simultaneous; any hand dice -> NotAllPass; any track -> Track, plus InternalLoopInTrack if any track has an internal loop; metadata graphics flags. Ludeme flags are collected recursively (Moves base = its `then` flags). The body sits in one try/catch: an exception prints and returns the flags gathered so far (:1413). The equipment calls computeGameFlags once more, earlier, for the distance tables and ThreeDimensions (Equipment.java:650).
If a start rule reports Stochastic -> `stochasticStartingRules = true` (affects start caching).
**Quirk: a start `(forEach Value ...)` reports only the flags of min/max, not of the rule inside it** (start/forEach/value/ForEachValue.java:71-82); forEach Player/Site/Team do include it. So Zombego (`(forEach Value .. (place Random ..))`) is neither Stochastic nor `stochasticStartingRules`: its first start() draws from the RNG, every later start() of the same Game object repeats that same setup without drawing (checked: three starts, identical). Stacking/Count/SiteState/Value/Hidden needed only by the inner rule are lost the same way.

**Flags that Java forgets to collect** (every class below is used by shipped games; the named parameter is absent from its gameFlags(), so flags needed only inside it are not set):
- Equipment: `(regions ...)` region functions contribute nothing (Regions has no gameFlags, Item returns 0). Piece generators (`(piece "X" Each <moves>)`) contribute nothing by themselves: their flags enter only through a `(forEach Piece ...)` WITHOUT its own specific moves, which ORs the generators of ALL components, whatever piece names it lists (foreach/piece/ForEachPiece.java, gameFlags).
- Start: ForEachValue inner rule; SetCost region; SetScore value; `{locs}` lists of SetSite, PlaceItem, PlaceMonotonousStack. SetSite with a single `loc` keeps only the flags of that function: the kind of site it names is lost.
- Moves: all of the `(apply ...)` in the `to` of a Hop; Custodial minimum; whatever a rule does not read from its `(from ...)`, `(between ...)` and `(to ...)`, such as the `(apply ...)` in the `to` of Custodial, Surround, Shoot and Select, or the condition in the `between` of Intervene; Leap forward; Add side-effect condition, and Add `state:` (sets SiteState but drops the flags of the expression); FromTo level of `from` (the same with Stacking); Claim and Promote local state; Remove level; Shoot piece; Promote owner and list of pieces; Slide min; ForEach Direction's `(apply ...)` in the `between` and the condition of the one in the `to`; the container of ForEach Piece.
- Moves, directions argument: Step, Slide, Hop, Shoot, Push, Attract, Enclose, Directional, ForEach Direction/Group (so a random direction there does not make the game Stochastic).
- Functions: CountPieces `if:`; Is Line contiguous; Is Connected/Blocked role and start location; region ForEachLevel startAt; the directions of the group, liberties, loop, connection, between and line-of-sight functions (Ahead, SitesDirection and CountSizeBiggestGroup keep theirs).
- Arguments that a factory method drops never reach the rule, so nothing inside them counts: `(is Within .. specificMoves)`, `(is Pattern .. froms)`, `(is PyramidCorners .. what:/whats:)`, `(is Blocked .. at:)`, `(count ..)` `name`, `who:`, `what:` and `whats:` (only SitesPlatformBelow keeps the last three), `(count Pips)` `name`, `in:` and `if:`, `(count Groups)` throughAny and `isVisible:`, `(count SizeBiggestGroup)` `min:`, `(sites Hand)` moves and name, `(sites Winning)` name, `(set Count .. level:)`.

**`(place ...)` works out numbers while it reports its flags**: state, rotation, value and, except for Random and stacks of several pieces, the count (PlaceItem.java:485, PlaceMonotonousStack, PlaceCustomStack, PlaceRandom). `context.state()` is still null then. A count or state that needs it stops the compiler. A rotation or value that needs it only ends the collecting: the flags of this rule and of all later start, end and play rules are missing, and the game goes on without them.
Reproduce the omissions rather than collecting flags generically. Best check: compare the Rust flag word with Java `game.gameFlags()` for every game and option (the concept-only bits included).

Flags with run-time effect and their sources:

| flag | set by | effect |
|---|---|---|
| Stochastic | dice components; PlaceRandom; Deal dominoes; moves Roll/Random/Deal; Directions random; IsAnyDie, AllDiceEqual/Used; SitesRandom; CardTrumpSuit; CountPips; ValueRandom | `isStochasticGame`: start() and apply() eagerly generate legal moves (consumes RNG) |
| Stacking | PlaceCustomStack, PlaceMonotonousStack, PlaceRandom stack form; Add (onStack, or level given); Hop/Step/Slide/FromTo/ForEachPiece (stack options); WhereLevel, TopLevel, CountStack, SizeStack, Level iterator | `isStacking = Stacking flag || Card flag || board.largeStack` (Game.java:948); stacked container states. `(value Piece)` and `(who)` do NOT set it: they only test the RAW flag (value/piece/ValuePiece.java:72, state/Who.java:94), so with largeStack alone they take their non-stacking branch, while `(what)`,`(state)`,`(rotation)` test isStacking |
| Count | SetCount; PlaceItem (count>1); PlaceMonotonousStack (count>1); Add (not onStack and count not literal 1); Sow; HandSite; CountNumber | `requiresCount = !isStacking && (any hand container (incl. dice/deck) || flag)` |
| SiteState | start rules with state != -1; Add with state; Flip, Roll, SetState; WhereLevel/WhereSite; (state) | `requiresLocalState = flag || hasLargePiece` |
| Rotation | start rules with rotation != -1; FromTo, SetRotation, (rotation), (rotations) | per-site rotation |
| Value | start rules with value != -1; SetValue; ValuePiece | `requiresPieceValue = Value flag || Dominoes flag` (Game.java:710). `hasDominoes()` is a different test: some component NAME contains "Domino" (:1015) |
| HiddenInfo | SetHidden (start/move), IsHidden*, SitesHidden*, Deal Dominoes (start; `Deal Cards` and Split report only Card, start/Deal.java:198-206), PlayCard, Card{Rank,Suit,Trump*} | hidden bits allocated/maintained |
| Score | (score), SetScore, AddScore, ByScore, util Score | `scores[]` exists only if set |
| Payoff | Payoffs, util Payoff | `payoffs[]` exists |
| Bet | SetAmount, Bet, (amount) | `amount[]` |
| Team | SetTeam (start/move) | `requiresTeams`, teams[] |
| Visited | IsVisited only | visited set maintained (section 8) |
| NotAllPass | PassEnd NoEnd; `(move Pass)` **when n==1**; PlayCard; SetTrumpSuit; AllPassed `(all Passed)`; hand dice | disables automatic all-pass draw. `requiresAllPass = !NotAllPass && mode != Simulation` |
| UsesSwapRule | meta swap | swap moves |
| Repeat{Positional,Situational}InGame/InTurn | meta `(no Repeat ..)` and `(is Repeat ..)` | state hash history (section 8) |
| CycleDetection | `(is Cycle)` | stateHash recorded after every move |
| SequenceCapture | Remove (sequence), SitesToClear | captured sites removed at end of sequence (section 7) |
| LargePiece, Dominoes | component/Deal Dominoes/TakeDomino/IsPipsMatch; CountPieces only when its name is exactly "Bag" (CountPieces.java:220) | remainingDominoes, large piece state |
| PendingValues / RememberingValues / MapValue / Vote / Note | SetPending, SitesPending, ValuePending / Remember,Forget,ValuesRemembered / SetVar,Var / Propose,Vote,IsDecided / Note | corresponding state containers |
| Track, InternalLoopInTrack | tracks | track tables; OnTrackIndices only if both |
| Boardless | boardless board | playable-site tracking |
| ThreeDimensions | (layer) | affects row/column computation |
| Step*Distance | (sites Distance)/(count Steps) | precomputed distance tables |
| DeductionPuzzle | Satisfy, (set deduction), puzzle predicates | puzzle mode |
| HashScores | AddScore, SetScore moves | only hashing tables. HashAmounts/HashPhases are never set by any ludeme |

`requiresItemIndices` = n+1 < components.len, or some owner 0..=n owns >1 component.
`maxCount` = 1 if stacking; components.len if dominoes; else max(component.maxCount, Σ start.count*howManyPlace, totalDefaultSites) (Game.java:1100-1120). For `place` with a region, howManyPlace is every site of the board; with `coords` it is 1; with a list of sites their number (PlaceItem.java:447-466).
`maximalLocalStates` = start: m=2, raised by start rule states, die face counts, large piece walk.len*4; if nothing raised it -> max(component.maxState, players.size) else max(component.maxState, m).
`maximalValue` = max(1024, component.maxValue). `maximalRotationStates` = max(#supported directions Cell, Vertex).

## 5. start()

### 5.1 Context/Trial data
Context: state, trial, rng (SplitMix64), models (one per phase: by phase.mode else game.mode), evalContext iterators (from,to,between,player,track,site,value,hint,edge,pipCount all default -1; region,team null), numLossesDecided, numWinsDecided, scores[n+1] (only Score), payoffs[n+1] (only Payoff), active bitmask (bit p-1), winners list, losers list, subcontext (matches).
Nothing clears the iterators between turns: what a rule leaves in `from`, `to`, `site`, `level` and so on is still there for the rules of the next turn. context.reset() does not clear them either.
Trial: move sequence, numInitialPlacementMoves, startingPos (Region per component), status, cached legalMoves, previousStates, previousStatesWithinATurn, ranking[n+1] (f64, 0.0 = unranked; best 1.0).
`moveNumber = numMoves - numInitialPlacementMoves`.
`Context(other)` copy uses a global shared non-reproducible RNG; `TempContext` = same with copy-on-write state (O/context/Context.java:239-330). NoSuicide/Gravity/getMoveWithConsequences run on TempContext. getMoveWithConsequences copies the real RNG state into it first.

### 5.2 State initialise
mover=1, next=2 (1 if n==1), prev=0; Simulation: all 0. teams[i]=i. numTurn=1, numTurnSamePlayer=0, counter=-1, numConsecutivePasses=0, stalemated=0, playerOrder[i]=i, amounts 0, valuesPlayer=-1.
Initial phase of player p = first phase index whose owner is p or Shared (else 0) (O/state/State.java initPhase).
context.reset(): state := copy of stateReference, trial cleared, ranking 0, scores/payoffs 0, all players active, winners/losers empty.

### 5.3 Algorithm (Game.java:2688-2829)
```
if game.startContext is cached: context.resetToContext(startContext)   // copies state, trial, etc.; RNG NOT touched
else:
  context.reset()
  if dominoes: remainingDominoes = [1..components.len)
  for dice in handDice: for i in 1..=dice.numLocs: PlaceItem("Die{i}", dice.name, Cell)
      // QUIRK: i restarts at 1 for every dice container: a 2nd dice hand gets Die1.. again
  for deck in handDeck:
      cards = copy of deck.indexComponent
      repeat nbCards times: j = rng.nextInt(cards.len); idx = cards[j]; cards.remove_ordered(j)
                            PlaceCustomStack("Card{idx}", deck.name, Cell).eval   // appends to deck stack
      // NB the name uses the COMPONENT index idx, while card names are numbered from 1 over cards only
  rules.start?.eval          // each start rule in order
  rules.meta?.eval each      // sets metaRules fields (they live on the Game object)
  push an empty Region per component to startingPos
  if not puzzle: for site in board.defaultSite elements: startingPos[what(site)].add(site)
  else: initConstraintVariables(phase0 Satisfy constraints)
  for hand dice i: for site in that dice container: face = faces[what][state(site)]; currentDice[i][k]=face; sumDice[i]+=face
  if RepeatPositionalInGame && mover != prev: previousStates.push(stateHash)
  if RepeatPositionalInTurn: (if mover != prev: clear) ; previousStatesWithinATurn.push(stateHash)
  // nothing is pushed for the Situational kinds or for cycles
  saveState
  numStartingAction = trial.numMoves          // stored on the Game
  if !stochasticStartingRules: startContext = Context(context)
if !over && isStochasticGame: moves(context)      // result cached; consumes RNG as moves generation does
```
Quirks:
- Dice placed at start are NOT rolled (state unset reads 0, so face index 0), except via PlaceCustomStack die path (below).
- Deck shuffle does not count as a "stochastic starting rule" (flag comes only from start rules; `(deal Cards)` reports only Card). So on a second start() of the same Game, the cached start context (same deal, no RNG use) is returned. A freshly compiled game deals from the RNG.
- No end rules are evaluated during setup.
- `game.numStartingAction` and the cached startContext belong to the Game object. For an app "new game" button this means: non-stochastic start rules -> identical setup, including decks and the Zombego case in section 4.
- Usage in the 1,296 default games: no deck/cards at all, 1 dominoes game (Block), 17 PlaceRandom, 3 start forEach Value (Galatjang, Zombego, Chex), 0 Split, 0 start SetAmount, 0 SetPhase, 0 Payoffs.

## 6. Start rules
Base: every placement applies an Action immediately, appends a one-action Move (mover 0) to the trial and increments numInitialPlacementMoves.
`placePieces(site, what, count, state, rot, value, isStack, type)` -> ActionAdd(type, site, what, isStack?1:count, state, rot, value) (G/rules/start/Start.java:103).
ActionAdd (O/action/move/ActionAdd.java): to<0 no-op; if `to >= #elements(type)` type=Cell; container = containerId[to] for Cell else 0; if stacking push level first; then if current top what==0: set (who = owner of what, count, state, rot, value [value forced 1 for domino games]), add to owned, remove domino from remaining, large piece sites; **else only update count**: `requiresCount ? old+count : 1` plus state/rot/value (what unchanged).

### (place "item" ...) non-stack, PlaceItem (start/place/item/PlaceItem.java:181-382)
Defaults count=1, state=rot=value=-1.
- fill form (locs|region|coords|counts given; `countsFn` is non-null whenever this constructor is used, only counts[0] is used): with container: region locs + sitesFrom, else locs + sitesFrom, else first empty site of container. Without container: coords (missing coord only prints), else region sites in region order, else locs.
- deduction puzzle: ActionSet(Cell, siteId, what).
- else: if item has no digit, container=="Hand", and (component(item) missing or role != Shared): for pid 1..=n: place `item+pid` at the first empty site of `Hand+pid`.
  else component = lookup(item) (error if missing);
  with container: if die: first empty site of the container; else if container name contains "Hand": **QUIRK** `placePieces(site=sitesFrom[c], what = c.index (the CONTAINER index, not the component), count)`; else site siteId+sitesFrom.
  without container: nothing if no loc and no coord; else coord lookup else siteId.

### (place Stack ...)
PlaceMonotonousStack is used when `items:` is absent and any of locs/region/`coord:`/counts given, else PlaceCustomStack (Place.java:180-183). Mis-routed forms crash in Java and are used by no shipped game: single item with `coord:` or `{locs}` goes to Monotonous, whose eval without container reads only `region` (null -> NPE); `coords:` alone goes to Custom with neither coord nor loc (NPE). `items:{..} coord:` works (Gyan Chaupar).
- Monotonous: with container: 1 piece on every site of the container (count ignored). Else locs = region sites; if counts non-empty its length must equal locs length; for loc k: repeat counts[k] (or count) times place 1.
- Custom, single item: container: die -> first empty site: place, then `newState = rng.nextInt(faces)`, apply ActionUpdateDice(site,newState) as a second setup move; else if siteId: place 1 at siteId+sitesFrom; else 1 on every container site. No container: site = coord or siteId; repeat count times place 1 (level order).
- Custom, several items: per item in order: container: siteId+sitesFrom or every site (1 each); else count copies at coord/site.

### (place Random ...) (start/place/random/PlaceRandom.java)
Normal form: type = given or board default. For each item name: sites = region sites (region re-evaluated per item); drop occupied (container containerId[site] if Cell else 0; order kept); eval state, value; repeat count times (count re-evaluated each iteration): if empty break; s = sites[rng.nextInt(len)]; remove s; place(what, 1, state, -1, value).
`randPieceOrder` form (:191-237): `sites = region sites` is evaluated ONCE before the loop and the shrinking list is carried over (occupied sites filtered again per item); `iter=0; while iter < items.len()-1 { i = rng.nextInt(items.len()); it = items.remove(i); filter; state; value; count draws as above; iter++ }` where len shrinks, so RNG order is item index, then its sites, then next item. **QUIRK: only floor(N/2) of N items are placed.** (Occupancy container here is used for Cell and Vertex.)
Stack form: toPlace = for each piece name (matching component, repeated counts[i] times); while nonempty: k = rng.nextInt(len); stack toPlace[k] on `where`; remove_ordered(k).

### (set ...)
- `(set P sites)` SetSite: what = Id(role) (i.e. **component index equal to the player number**, not "the player's piece"); Neutral: first component owned by 0; Shared/All: first component owned by n+1. If what<1 or >= components.len: skip with warning. Places 1 (state/rot/value -1) at coords / region / locs / loc / coord.
- (set Count n at/to): what = LAST component; per site ActionSetCount.
- (set Cost), (set Phase): per site action, value re-evaluated per site. They write to the board topology of the Game object, not to State: never copied, hashed or reset by a new start().
- (set Score role s): role Each/All -> every pid 1..=n gets s (score evaluated once); else the single role, or pairwise over role/score lists up to the shorter length (SetScore.java:71-101). Absolute set.
- (set Amount [role] v): role player or all 1..=n.
- (set Team t roles): for each valid player 1..=n ActionAddPlayerToTeam.
- (set RememberValue [name] v|region [unique]): per value, skip if unique and already present.
- (set Hidden ..): many-ids role (Team*, Ally, Enemy, NonMover, All, Friend): per dataType, per site, per pid of getIdRealPlayers; else only if 1<=who<=n: per dataType per site. dataType order as written; per (site, pid) nesting as stated (site outer).
### forEach / split / deal / puzzle
- ForEach Player: pid 1..=n (context.player=pid); with explicit array: skips pid<0 or > n+1.
- ForEach Site region [if]: sites in region order, context.site, run rule if condition.
- ForEach Value min..=max inclusive (context.value). ForEach Team: tid 1..=n, context.team = members (skip empty).
- Deal Cards (count default 1): hands = containers that are hand but not deck/dice, in order; no-op unless len==n and there is a deck; error if deckSize < count*n; for k in 0..count*n: move top level of deck[0] to hands[k mod n].
- Deal Dominoes: toDeal = [1..components.len); **QUIRK: deals exactly `count*2` dominoes regardless of n**: j = rng.nextInt(len); player = dealt % n; site = hand[player] + dealt / n; place; remove_ordered(j).
- Split: deals the whole deck round robin, always moving level 0.
- Deduction (set {..}): ActionSet(type, var_i, value_i) for i < min len.

## 7. Legal moves: Game.moves(context) (Game.java:2832-2955)
```
if trial.cachedLegalMoves (empty list if over) is None or empty:
  if over: []
  elif mode Alternating:
     phase = phases[state.currentPhase(mover)]
     L = phase.play.moves.eval(context)
     Swap.apply(L); Pin.apply(L); NoStackOn.apply(L)
     if automove or gravity: for m in L: Automove.apply(m); Gravity.apply(m)
  elif Simulation:
     M = phases[0].play.moves.eval; L = [] or one move = copy of M[0] (actions, from, to, mover; then dropped on copy) with all actions of M[1..] appended
  else (Simultaneous):
     L = []
     for p in 1..=n:
        for m in phases[currentPhase(p)].play.moves.eval: if m.mover == p: L.push(m)
        if none added and active(p): L.push(forcedPass(p))
     (top-level `then` of L is null here)
  trial.setLegalMoves(L):
     for i over L: if !NoRepeat(m) || !NoSuicide(m): removeSwap(i)   // last element moved into i; ORDER CHANGES
     if !over && Alternating && L empty: L.push(forcedPass(mover))
     cache L; record L.len in aux data
  if context.active(): state.setStalemated(mover, L.isEmpty())
return cache
```
forcedPass = ActionPass(forced=true, decision=true), mover, from=to=-1.
Consequences:
- In alternating games moves() ALWAYS leaves stalemated(mover)=false (the pass is added before the emptiness test). The flag becomes true only through computeStalemated.
- An explicit `(move Pass)` / `(pass)` creates ActionPass(forced=false).
- A moves() call on a finished trial returns an empty list.
- `(move Swap)`/MoveAgain etc. are ordinary moves.

### computeStalemated(context) (Game.java:3300)
Alternating, only if context.active(): found = (usesSwap && moveNumber == n-1) || phase(mover).play.moves.canMove(context); setStalemated(mover, !found). canMove = exists generated move satisfying NoRepeat && NoSuicide (NOT Pin/NoStackOn filters; no forced pass) (play/moves/Moves.java:320). It regenerates the moves, so in stochastic games it draws from the real RNG, and only as far as the lazy iterators go before the first accepted move (08-move-rules.md section 0.7). When it runs is therefore part of replay: applying a pass whose stalemated flag is false, and every `(no Moves Next)`. Simultaneous: calls moves().
`(no Moves role)` (G/functions/booleans/no/moves/NoMoves.java) reads the flag; only for role Next does it first compute it: (unless recursing -> false) if !over && active: setMoverAndImpliedPrevAndNext(next) then prev=oldMover; computeStalemated; restore prev,mover,next; return isStalemated(Id(role)) — Id(Next) is evaluated after restore. For Mover etc. the flag is whatever was last stored.
setMoverAndImpliedPrevAndNext(m): mover=m; next = next active after m cyclically; prev = previous active before m cyclically.

### Swap (meta/Swap.java:46)
If usesSwap && moveNumber == n-1: last = mover of the most recent trial move whose mover != current mover (UNDEFINED=-1 if none; setup moves have mover 0 and can be found); if last != -1 append SwapPlayers(mover,last): actions [ActionSwap(mover,last) (decision), ActionSetNextPlayer(mover)], Move.mover = mover. ActionSwap swaps playerOrder entries; SetNextPlayer makes the same player move again. moveNumber counts every non-setup move, not turns.

### Pin (SupportMultiple only) (meta/Pin.java:57)
Iterate moves from last to first; for each action: `if (action!=null && type==Remove) || type==Move`: site = Remove? action.to : action.from; if container(site).what(site, Vertex)!=0 and container not hand: count Upward neighbour vertices (board trajectories) that are occupied; if > 1 forbid move (ordered removal).
### NoStackOn (Fallen) (meta/NoStackOn.java:57)
Iterate from last; for each Move-type action: from,to; if container(to).what(from,Vertex)!=0 and not hand: for radial in radials(Vertex, from).distinct(Upward): forbid if `to` among radial.steps[1..]; also among steps[1..] of each radial.opposites(). Ordered removal.
### Automove (meta/Automove.java:47), per legal move m
```
loop:
  isDecided = UNDEFINED; storeCurrentData(); applied = m.apply(context, store=true)   // on the real context, mover NOT switched, no end rules
  N = phase(mover).play.moves.eval(context)
  for j in 0 while j < N.len-1: site=N[j].to; if another k>j has same to: remove ALL moves in N with that to; j--
  again = N non-empty; if again: append BaseMoves(N) to m.then
  applied.undo(context, discard=true)
  if !again break
```
Destinations compare by `toNonDecision()`; the appended list is built with MoveUtilities.chainRuleCrossProduct per kept move. So forced (unique-destination) moves are chained into m as consequents, repeatedly. Used by Trax only.
### Gravity (PyramidalDrop, default) (meta/Gravity.java:67)
t = TempContext(context); applyInternal(t, m, skipEndRules=false); repeat: scan vertices 0.. ; at first occupied vertex with an empty Downward neighbour (first such step) apply ActionMove(Vertex site level0 -> to) to t, record it, restart scan; until no drop. Append one consequent Move containing all drop actions (even if empty) to m.then.
### NoRepeat filter (meta/no/repeat/NoRepeat.java:60)
If repetitionType set and !move.isPass: storeCurrentData; apply move (store=true, no end rules, mover not switched); noRepeat = hash not in history: PositionalInTurn->stateHash vs previousStatesWithinATurn; SituationalInTurn->fullHash vs within-turn; Positional->stateHash vs previousStates; Situational->fullHash vs previousStates; undo. Default type Positional. Pending values are NOT cleared before this trial apply (applyInternal does clear them), so consequents that read pending see the old ones. The undo is not exact. It leaves behind: nobody the move triggered is triggered any more, even if they were before (ActionTrigger.undo); a forgotten value is put first in its list, even if it was not there (ActionForgetValue.undo), and a remembered one takes the first equal value with it; notes stay; a named value that was -1 is removed; the context's variables (from, to, ...) and who is stalemated stay as the move left them. The rest is restored, except the RNG. `Automove` makes and undoes every legal move in the same way. Java re-generates moves inside the undo for stochastic games (Move.java:785), which would recurse for ever. No shipped game combines them: the 13 NoRepeat games and Trax are all non-stochastic. On flat boards ActionAdd.undo clears a site that had no piece when it was added (applyLargePiece sets actionLargePiece for every piece), so a rotation or state that lay on the empty site is gone; `(allCombinations A B)` shares the actions of B among its moves, and each action remembers what it saw when it was applied first, so trying the second move can put back what belongs to the first.
### NoSuicide filter (meta/no/simple/NoSuicide.java:49)
If enabled: t=TempContext; applyInternal(t, move, false) (full end rules); allowed = t.active(mover) || !t.losers.contains(mover). (mover = mover of the original context.) No pass exemption. No shipped game uses it.

## 8. apply()
`apply(ctx,move,skipEndRules=false)`: storeCurrentData (undo snapshot); state.isDecided = UNDEFINED if set; applyInternal.
`getMatchingLegalMove`: first legal m with from()==, to()== and (both `then` empty and action lists equal, or actions-with-consequences equal) (O/model/Model.java movesEqual).

### applyInternal (Game.java:3033-3240), exact order
```
mover = state.mover
if move.isPass && !stalemated(mover): computeStalemated
state.rebootPending()              // pending values cleared BEFORE the move is applied
ret = move.apply(ctx, store=true)
if skipEndRules: return ret
if trial.numMoves > game.numStartingAction:
   if active-any && phases: phases[currentPhase(state.mover)].end?.eval
   if !over: rules.end?.eval
   if active-any && checkMaxTurns: (below)
   if !active-any: state.prev = mover
   else if phases: nextPhase update (below)
   state.counter++
record hashes (below)          // BEFORE the mover switch; also runs for setup-sized trials and after game over
if active-any:
   if Visited: if state.mover != state.next: visited.clear() else visit(ret.fromNonDecision), visit(ret.toNonDecision)
   state.prev = mover
   state.mover = state.next               // may have been changed by SetNextPlayer / losses
   if prev == mover && !ret.isSwap: numTurnSamePlayer++ else {numTurnSamePlayer=0; numTurn++}
   nx = mover % n + 1; while !active(nx): nx = nx%n+1 ; state.next = nx
   numConsecutivePasses = ret.isPass ? +1 : 0
if hand dice: recompute sumDice from current faces (currentDice untouched here)
saveState; push rng state; clear cached legal moves
if ctx not TempContext && !over && stochastic: moves(ctx)   // eager, cached
return ret
```
Visited: `visited` is a BitSet made with board.numSites; visit(site) is ignored for site<0 or site >= numSites rounded up to a multiple of 64 (State.java:471, 1794). So hand sites are remembered or not depending on that rounding (quirk).

Hash recording: `if RepeatPositionalInGame && mover != prev` push stateHash to previousStates, **else** if CycleDetection push stateHash. If RepeatPositionalInTurn: (mover==prev ? push : clear+push) stateHash on within-turn list. If RepeatSituationalInGame && mover!=prev push fullHash to previousStates. If SituationalInTurn: same with fullHash on within-turn list. (mover/prev are pre-switch values: mover = player who just moved, prev = previous mover.)

### Move.apply(ctx, store) (O/move/Move.java:499)
1. apply each action in order (a nested Move's actions are flattened into the result). 2. if store, append the (original) move to trial. 3. for each `then` Moves in order: evaluate it NOW (sees new state, "last move" = this move), apply each resulting move with store=false (recursively including their `then`), flattening actions. 4. if store && SequenceCapture && returned actions contain no replay action: non-stacking: for site in state.sitesToRemove: ActionRemove(site) if an equal one not already present, apply, **insert at front** of the action list (so final order is reversed); stacking: count per site, for sites ascending remove levels k-1..0 (k=min(count, stack size)), each inserted at front; clear sitesToRemove. 5. result = Move(all actions) keeping from,to,between,state,oriented,edge,mover,levelMin/Max (no `then`); if store replace the trial's last move with it.
`isPass`: false if any decision action is not a pass; else true iff some action is a pass. `isSwap` analogous. `isForced`: any action forced. Move(action) takes from/to from the action; default mover 0.

## 9. End rules

### checkMaxTurns and draw by limit
`numTurn >= maxTurns(1250)*n || numMoves - numInitialPlacement >= maxMoves(10000)`.
If true (and some player active): if n>1: score = nextDrawRank; winner=0; for p: if ranking[p]==0: ranking[p]=score, else if ranking[p]==1.0: winner=p. n==1: ranking[1]=0. setAllInactive. endType = TurnLimit if turn condition, else MoveLimit; status=(winner,endType) (overwrites any status already set).

### Ranks
nextWinRank = winners.len+1. nextLossRank = n - losers.len. nextDrawRank = (numActive+1)/2.0 + winners.len.

### End.eval (G/rules/end/End.java:~100)
```
for rule in endRules:          // ALL rules evaluated even after the game ended
   r = rule.eval(ctx); if r==None or r.result()==None: continue
   who = Id(r.result.who)
   if !active(who) && who != n+1: continue      // n+1 = Shared/All/Each
   applyResult(r.result)
if !over && requiresAllPass && allPass: applyResult(All, Draw)
numLossesDecided = numWinsDecided = 0
```
Quirk: a later rule with role All/Shared fires even after the game is over and overwrites the status.
Only All has its own branch. `(result Each|Shared Win)` would index ranking[n+1] and throw; no .lud file does it.
Since rules keep being evaluated after the game ends, a later `(if cond (byScore))` still scores: it rewrites every ranking, adds a winner again and resets the status.

`(if cond [subrules] result)` (If.eval): if cond false -> None. No subrules: result.eval(ctx) (does nothing for plain results; performs scoring for byScore/payoffs), return (result). With subrules: return first non-None sub; else return (own result) **without calling result.eval** (so a default byScore there never scores). `(if cond sub)` with no result returns a rule with result None.
ByScore/Payoffs have who=null -> Id gives -1, which is inactive and != n+1, so End does not apply them further.
`(forEach [role|Track] if: cond result)` (ForEach.eval): returns a result-less rule. Track form: for every board track index while any active: context.track=i; if cond: applyResult. Player form (role default Shared): pid 1..=n, skip mover if role==NonMover (other roles do not restrict), skip inactive; context.player=pid; if cond: applyResult (usually role Player -> pid). Applies immediately (no active(who) test).

### applyResult(result) (role name containing "Team" -> team version)
who = Id(role) (P1..P16 -> k, Mover, Next, Prev, Player -> context.player, Shared/All/Each -> n+1, Neutral 0).
**Win**
- role==All: if n>1: every unranked player: addWinner, ranking=1.0; else ranking[1]=0.0. setAllInactive; status 0.
- else: active(who)=false; rank=nextWinRank; addWinner(who); ranking[who]=rank. If exactly one player o still active: ranking[o]=rank+1; addLoser(o); status = first p with ranking==1.0; active(o)=false. Else if none active: setAllInactive; status = first p with ranking==1.0. numWinsDecided++.
  state.next is NOT adjusted when the winner was `next` (quirk: with ≥3 players an inactive player can become mover).
**Loss**
- role==All: n>1: unranked players get rank n; else ranking[1]=0. setAllInactive; status 0. (no counters)
- else, only if active(who):
  active(who)=false; if state.next==who && n!=1: while !active(x) && any active: x = x%n+1 (from who); next=x.
  if ranking.len > 2 (n>1):
     r = nextLossRank; prevRank = r + 1.0 + 0.5*(numLossesDecided-1); r = prevRank-0.5
     ranking[who]=r; addLoser(who); every player with ranking==prevRank gets r   // simultaneous losers share the mean
     if none active: setAllInactive; status = first p with ranking 1.0 (if any)
     elif exactly one o active: ranking[o]=nextWinRank; min = lowest ranking over ALL players (start value 10000.0; unranked 0.0 would be lowest); first p with ranking==min: status=p, addWinner(p); active(o)=false
  else: setAllInactive; status 0.        // 1 player
  numLossesDecided++ happens for EVERY non-All Loss result, also when `who` was not active (End.java:331, outside the active test). It then shifts the rank of later losers in the same End.eval. Reachable through forEach, or a Loss for role Shared/Each (n+1).
**Draw**: n>1: s=nextDrawRank; unranked get s. n==1: ranking[1]=0. setAllInactive; status 0, then for each i with ranking[i]==1.0: status=i.
**Tie**: setAllInactive; status n+1; ranking untouched.
**Abandon/Crash**: setAllInactive; status -1.

### Team version (End.applyTeamResult), team = Id(role)
- Win: members (teams[p]==team) set inactive and added to winners; rank = smallest integer >=1 not already a ranking value; members get it. If exactly one team remains active: each of its players gets rank+|winning members|, and (inside that loop) status = first p with ranking 1. **They stay active** (status set but active bits remain, so the turn still advances and the max-turns check still runs). Elif none active: setAllInactive; status first rank-1.
- Loss, Draw: **do nothing**. Tie/Abandon/Crash as above.

### allPass (O/context/Context.java) — walks the whole trial backwards (setup moves included)
```
if n==1: return lastMove.isPass
lastMover = state.mover; passMove=false; count=0
for i in 1..=n:
  loop:
    if no more moves: return passMove
    if count > 1: return false
    m = next older move
    if m.mover != lastMover:
        if !passMove: return false
        lastMover=m.mover; count=0; passMove=m.isPass; break
    count++; passMove=m.isPass
return true
```
Quirks: only the oldest move read of each turn is tested. The newest turn returns false from 2 moves up (when anything older exists), because all its moves are counted; an older turn from 3 moves up, because its first-read move resets count to 0. A pass as the very first move of a game with no setup moves returns true (immediate draw). In a match it looks at the current subgame (Context.java:1313). In simultaneous games (n>1) the combined moves have mover n+1, never state.mover, so it is always false: no automatic all-pass draw there. `(all Passed)` = moveNumber >= n && allPass.

### byScore (ByScore.eval)
`misere` is evaluated first, before the scores are set. If explicit (role,score) list: setScore for each. setAllInactive. allScores[1..=n]. Repeatedly take max (misere: min) over remaining (sentinel MIN/MAX_VALUE removes assigned): rank = ((assigned+1)*2 + k - 1)/2 (k tied) for all of them; assigned += k. This overwrites earlier rankings of all players, including eliminated ones. Then winner = last p with ranking==1.0 (a tie for first gives no winner -> status 0); "loser" test is ranking==n+1 which never happens, so no loser is added. addWinner(winner); status(winner).
payoffs: same with payoffs (f64); n==1: ranking[1] = payoff<=0 ? 0.0 : 1.0.

## 10. Phases
After end rules, only if some player active. For pid 1..=n in order: phase = phases[currentPhase(pid)]; for np in phase.nextPhase (in order): who=np.who.eval; if who==n+1 || pid==who: t=np.eval; if t != -1: setPhase(pid,t); break.
context.mover is still the player who just moved; later pids see earlier updates.
who: given role with owner>0 -> constant; other role -> Id(role) (Mover, Next...); player index; default Shared (=n+1, matches all).
np.eval: if cond (default true): no name -> (currentPhase(who==n+1 ? mover : who) + 1) % numPhases; else index of first phase with that name (unknown name throws). Else -1.
**Quirk (NextPhase.java:85-103): with the default who and no name, every pid gets (the MOVER's phase + 1), not its own.** The mover's phase is read live, so pids handled after the mover go one further: 2 players, 3 phases, both in 0, mover 1 -> P1 to 1, then P2 to 2. With mover 2: P1 to 1, P2 to 1. `(nextPhase Mover ...)` and named phases do not have this.
Phase end rules (checked before game end) use the mover's current phase, before any phase transition.

## 11. Forced passes, stalemate, consecutive passes summary
- Alternating: forced pass is synthesised in setLegalMoves whenever the filtered list is empty. No automatic pass application.
- Applying any pass first calls computeStalemated if the flag is false; this makes `(no Moves ...)` end rules see stalemate after a forced pass.
- numConsecutivePasses only feeds fullHash and `(count/no passes)` style queries; the all-pass draw uses allPass above.
- Simultaneous: forced pass per active player with no move (in moves()).

## 12. PlayersIndices (O/PlayersIndices.java), ascending pid order
getIdRealPlayers(role): All=1..n; Enemy = not mover (teams: and not mover's team); Ally = same team, not mover (empty without teams); Friend/TeamMover = team incl. mover, else [mover]; NonMover = 1..n minus mover; Mover/Next/Prev/Player single; Pk -> [k] except **P10 -> [0]** (quirk); Team k -> members, or [k] without teams; others (Neutral, Shared, Each) -> [].
getIdPlayers(role, byId): role null or P*/Neutral/Shared/Each/Player -> [byId]; All -> **0..=n+1**; NonMover -> 0..=n minus mover; Enemy/Ally/Friend/Team*/TeamMover/Mover/Next/Prev as above (without P10 quirk since P* use byId).
context.convertRole: Enemy -> mover.enemies; Shared -> 1..n; else [Id(role)].
Id for other roles (Enemy, Friend, Ally, NonMover) = -1. getTeam returns -1 without teams.
RoleType.owner: Neutral 0, Pk k, Teamk k, others 0. Order: Neutral,P1..P16,Team1..Team16,TeamMover,Each,Shared,All,Mover,Next,Prev,NonMover,Enemy,Friend,Ally,Player.

## 13. Simultaneous stepping (O/model/SimultaneousMove.java)
Each step: legal moves computed once; every active player picks one of the moves with mover==p (or a forced pass). Combine in ascending p (applyCombinedMove, line 593):
```
subs = for each chosen m: Move(m.actions) with m's then entries that are NOT applyAfterAllMoves
top  = all then entries flagged applyAfterAllMoves, in player order
C = Move(actions = subs (nested Moves)); C.mover = n+1; C.then = top
game.apply(C)
```
So each sub-move's immediate consequents run right after its own actions, flagged ones after all. In applyInternal the "mover" is still state.mover, which rotates normally (1,2,..) per combined step, as do prev and numTurn; end rules / nextPhase therefore see that. Before application C.isPass() is true as soon as ANY sub-move is a pass (a nested Move never reports isDecision, BaseAction.java:126), so computeStalemated runs, but it only returns the cached list and stores false again. After application the result is flattened, and ret.isPass is true only if every decision action is a pass: numConsecutivePasses then rises once per step (checked on Morra). Only 3 games: Morra, Rock-Paper-Scissors, Iterated Prisoners Dilemma. Recorded trial move = flattened actions with mover n+1. Replay (Player/test/travis/integrity/TestTrialsIntegrity.java): find any cartesian combination of per-player legal moves whose combined actions-with-consequences equal the recorded ones, then apply the recorded move itself. A recorded sub-pass is legal for a mover with no moves.

## 14. Simulation games (O/model/SimulationMove.java)
No players, state mover 0, no active bits. A step: if !over apply legalMoves[0] (the merged move) — then regenerate; if empty, status 0 (SimulationMove.java:216-218; its playout does the same at :307). Nobody is active, so numTurn stays 1 and only state.counter advances. In applyInternal: phase end skipped (no one active) but game end rules still run when !over; only results whose role has Id == n+1 == 1 pass the filter (Shared/All/Each, or P1); Mover (0) does not. No phase updates, no mover switching; state.prev=mover.
The reference integrity test skips Simulation games. Only one exists: Game of Life.

## 15. Replay procedure (reference test)
new Context, restore recorded RNG state, start(); the first numInitialPlacement recorded moves must equal the generated ones; then while moves remain: entries already present in the trial (auto-appended, e.g. match moves) are compared not applied; trial must not be over; legal count must equal recorded `legalMovesHistorySizes[moveIdx - numInit]`; Alternating: first legal move whose getActionsWithConsequences equals the recorded one's (or a recorded pass when legal is empty); apply the LEGAL move.
The recorded size is that of the last legal-list computation at that move number (recomputation replaces it) (O/trial/AuxilTrialData.updateNewLegalMoves). Lists computed inside NoRepeat/NoSuicide don't go through setLegalMoves of the main trial. A moves() call after the game is over records a trailing 0.
Setup moves are compared with Move.equals. At the end the test compares: status set or not, winner (NOT endType), and the exact f64 ranking array. It skips the folders plex, wip, wishlist, WishlistDLP, test, reconstruction, puzzle/deduction, bad, bad_playout.
Matches: recordings say numInitialPlacementMoves=0 although the first 32 (Bul: 40) moves are setup moves. The size index is moveIdx minus the CURRENT SUBGAME's setup count, which is the same for every subgame of all six matches.
**A match recorded with the pinned Java has no sizes at all**: the list only grows when its length equals numMoves - 0, and it starts at 0 against 32 (AuxilTrialData.java:178-226; checked on Tavli, Bul, Mughrabieh). A generator of extra match endings must collect sizes itself.

## 16. Matches (G/match/Match.java, O/context/Context.java advanceInstance)
`(match name players (games {(subgame name [option] next: result:)}) (end ...))`. Match Game: no equipment/rules, flags 0 (not stochastic), mode Alternating, requiresScore=true, end.match=true. create() compiles only instance 0; others compiled when first reached, by loading "name.lud" with the single option string (GameLoader.java:439).
Match context: own trial, scores, active bits, winners/losers; `state`, containers, board etc. are the subcontext's. Subcontext = new Context(subgame, new Trial, **same rng object**).
- start: instances[0].start(subcontext); append the subtrial's new moves to the match trial **in REVERSE order** (quirk, Match.start/apply loop `get(size-1-i)`); match numInitialPlacementMoves stays 0. Then moves() only if match stochastic (never).
- moves: if subtrial over: [] if match over, else one move ActionNextInstance (decision), mover = sub state.mover. Else the subgame's moves.
- apply: NextInstance move: append to subtrial and match trial, advanceInstance. Else subgame.apply(subcontext) and append new subtrial moves to the match trial reversed (only if >1 matters).
- `(count Moves)` in `end` and `next:` counts the match trial: every move of all rounds so far, each NextInstance and the setup of the first round, since numInitialPlacementMoves is 0. In `result:` it counts the round, with its NextInstance.
- No max-turn check or nextPhase at match level. A NextInstance step adds exactly one move to the match trial.
- Only 6 matches: Tavli, Bul, Mughrabieh, Mahbouseh, Julbahar, Grand Trictrac. Team subgames (Bul): the whole winning team is in `winners`, so each member scores 1.
advanceInstance:
```
for p in 1..=n:
  add = if inst.result && sub.winners.contains(p): inst.result.eval(subcontext)
        elif n>2: sub.winners.contains(p) as 0/1
        elif n==2: 2 - floor(sub.ranking[p])        // draw/limit rank 1.5 => both get 1; unranked 0.0 (Tie, Abandon) => both get 2
        else: (sub.ranking[p]==1.0) as 0/1
  matchScore[p] += add
completedTrials.push(sub.trial)
match.end.eval(matchContext)       // evalMatch
if !over: idx = inst.next ? next.eval(matchContext) : (idx+1) % len
   subcontext = fresh context for instances[idx] (same rng); reset match model; start it
```
(its start moves are NOT appended to the match trial here).
evalMatch: for each rule: eval; same active/n+1 filter; applyResultMatch. No all-pass check.
applyResultMatch (non-team):
- Win: active(who)=false; addWinner; rank = smallest integer >=1 not used; ranking[who]=rank; re-evaluate ALL end rules again and give every Win rule passing the filter the same rank; then all still-active players get rank + (number still active); setAllInactive; status = first p with ranking 1 (none -> not over).
- Loss: nothing. Draw: unranked get (numActive+1)/2+numWinners (n==1: 0); status 0 then 1.0-ranked. Players stay active. Tie: status n+1. Abandon/Crash: -1.

## 17. Models and playouts
Alternating model: step = game.apply of the chosen move. MatchModel delegates to the subcontext's model. Game.playout loops: phase.playout, else mode.playout, else model playout.
`setMaxTurns(k)` on a deduction puzzle also sets the move limit (Game.java:3773); only the UI and experiments call it.
Custom playouts (added at create if no mode/phase playout) are optimisations only, not used when replaying: AddToEmpty (phase is plain `(move Add (to (sites Empty)))` with Mover piece, no then/test/onStack, no large piece, Alternating, no positional repeat), Filter (non-stochastic `do ... ifAfter` shapes), NoRepetition (positional repeat) (Game.java:3334-3430).
undo(): pops last RNG state and restores the previous one, then Move.undo from the UndoData snapshot (ranking, status, winners, losers, active, scores, payoffs, loss/win counters, phases, pending, counter, hash histories, prev/mover/next, numTurn, numTurnSamePlayer, passes, dominoes, visited, sitesToRemove, track indices, owned, isDecided).
