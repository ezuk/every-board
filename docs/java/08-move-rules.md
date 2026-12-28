# 08. Move rules: decision, effect and operator ludemes (Ludii 8ba67089, v1.3.14)

Root of paths: `Core/src/`. `M/` = `game/rules/play/moves/`, `E/` = `M/nonDecision/effect/`, `O/` = `M/nonDecision/operators/`.
Line numbers are real source lines. Constants: `OFF = -1`, `UNDEFINED = -1` (same value), `MAX_DISTANCE = 1000`,
`MAX_NUM_ITERATION = 10000` (Common/src/main/Constants.java:32-89).

## 0. Core model

### 0.1 Moves / Move objects
- A ludeme (`Moves`) has: optional `then`, flag `isDecision`, and `eval(ctx) -> Moves` (normally a fresh `BaseMoves(super.then())`, a list of `Move` carrying the ludeme's `then`).
- `Move` fields (other/move/Move.java:110-133): `from=0, to=0, between=[], state=-1, oriented=true, edge=-1, mover=0, levelMin=0, levelMax=0, actions: List<Action>, then: List<Moves>, movesLudeme`. A `Move` is itself an `Action`, so moves nest inside `actions`.
- Constructors (Move.java:140-250). "non-decision from/to" is the stored field:

| ctor | actions | from/to | between |
|---|---|---|---|
| `Move(list<Action>)` (e.g. `new ArrayList`) | list | **0 / 0** | empty |
| `Move(a)` | [a] | a.from/a.to | empty |
| `Move(a,b)` | [a,b] | from a | empty |
| `Move(a, list<Move>)` | [a, list..] | from a | list[0].between |
| `Move(list<Move>, b)` | [list.., b] | from actions[0] | list[0].between |
| `Move(list<Move>)` | list; only the FIRST element with isDecision stays decision, later ones `setDecision(false)` | from actions[0] | list[0].between |
| copy `Move(m)` | shallow copy of actions | copies from,to,between,mover ONLY (loses then, state, levels, edge, oriented, movesLudeme) | copy |

- `m.from()/to()/levelFrom()/what()...` (as an Action) return the value of the first action with `isDecision()`; with no decision action: from/to **-1**, levelFrom/levelTo **0**, what 0, state 0, rotation 0, count **1**, who 0, isStacking false; `fromType/toType` = first decision's, else first non-null among the actions, else Cell (Move.java:1004-1187, 1516-1550). `setDecision(b)` sets all actions recursively. `isDecision()` = any action is.
- `setLevelFrom/setLevelTo` are **no-ops in BaseAction** (other/action/BaseAction.java:378-387). Only ActionMoveStacking, ActionMoveLevelFrom, ActionMoveLevelFromLevelTo, ActionCopy, ActionSubStackMove and ActionAdd override them. ActionMoveTopPiece, ActionMoveLevelTo, ActionMoveN and `Move` itself ignore the call.
- Consequently the outer Move built from a nested decision-false move reports `from() = -1` in the constructor.

### 0.2 Decision flag
`(move X ...)` = `M/decision/Move.construct(...)`: builds the effect ludeme X and calls `setDecision()` on it (Move.java decision, each `construct`). Effects then do `if isDecision(): action.setDecision(true)` on their main action. Mapping:
`Step, Slide, Hop, Leap, Shoot, Select, FromTo(move (from)(to))`, `Add, Claim` (move Add/Claim), `Remove`, `Pass, PlayCard`, `Propose, Vote`, `Bet`, `Promote`, `SwapPlayers` / `SwapPieces` (move Swap), `SetTrumpSuit`, `SetNextPlayer`, `SetRotation` (move Set ...). Nothing else becomes a decision.
`move Swap Players` requires exactly one of player1/role1 and one of player2/role2.

### 0.3 Chaining helpers (other/move/MoveUtilities.java)
```
chainRuleCrossProduct(ctx, out, rule, current):
  if rule == null: if current != null: out.add(current); return
  gen = rule.eval(ctx)
  if current == null: out.addAll(gen)            // the effect's own Move objects
  else: out.add(current)                          // (never used with gen non-empty)

chainRuleWithAction(ctx, rule, current, prepend, decision):   // every caller: prepend=true, decision=false
  if rule == null: return current
  gen = rule.eval(ctx); if gen empty: return current
  if gen.size > 1:
     for m in gen: m.from = m.actions[0].from(); m.to = m.actions[0].to(); m.setDecision(false)
     return Move(gen, current)                    // actions = [g1..gn, current]
  m = gen[0]; m.setDecision(false)
  if current == null: return m
  return Move(m, current)                         // actions = [m, current]
```
**The side effect is applied BEFORE the main action** (e.g. `(apply (remove (to)))` removes, then moves). Both are generated against the pre-move state. The returned wrapper has no then/levels/movesLudeme/mover/between(single case); callers usually re-set from/to (and between) afterwards. The inner `current` keeps its own `then` (applied when the nested move is applied). Chaining repeatedly nests: later-chained effects execute first.

`setGeneratedMovesData(list, ludeme[, mover])`: for each m: if ludeme.then != null `m.then.add(then.moves)`; `m.movesLudeme = ludeme`; `m.mover = mover` (mover overload).

### 0.4 `then` consequents
- `Then(moves, applyAfterAllMoves=false)` just holds a `Moves` (E/Then.java:39-47).
- "attach then" below = for each generated m: `m.then.push(then.moves)` (a list; inner-most attached first; applied in list order).
- `Move.apply(ctx, store)` (Move.java:499-600):
```
for a in actions: r = a.apply(ctx,false)   // nested Move: applies its actions AND its own thens now
     flatten r into returnActions
if store: trial.addMove(this)              // AFTER own actions, BEFORE own thens
for c in then:
   list = c.eval(ctx).moves                // all generated first
   for m in list: m.apply(ctx,false) (flatten)
if store && game.hasSequenceCapture && returnActions has no ActionSetNextPlayer (:808-815):   // :543-592
   T = board.defaultSite
   if stacking: for site ascending: k = min(#occurrences in sitesToRemove, cs0.sizeStack(site,T))
                   for level = k-1 down to 0: rm=Remove(T,site,level,now); rm.apply; insert at index 0     // BOTTOM k levels
   else: for site in list order: rm=Remove(T,site,-1,now); if returnActions does not contain an equal rm (decision,to,type): apply; insert at 0
   state.reInitCapturedPiece()          // clears the list; NOT reached if a replay action exists, so the list carries on to the next move
result = Move(returnActions) copying from,to,between,state,oriented,edge,mover,levelMin/Max (no then, no movesLudeme)
if store: trial.replaceLastMove(result)
```
  So `(last To)` inside a top-level move's `then` sees that move; inside a then of a NESTED move it sees the previous move in the trial. TempContext applies with store=false likewise see the previous move.
- A nested consequent's own `then` is attached by its own eval (if that ludeme attaches, see 0.5) and applied recursively.
- Simultaneous games: thens with applyAfterAllMoves are moved to the combined move (other/model/SimultaneousMove.java:599-624); the others stay per sub-move. Sub-moves are rebuilt as `new Move(move.actions())` (from/to fall back to 0) and combinedMove.mover = movesPerPlayer.length.
- **The same Move object can occur twice in one list** (Add region path, 2.1). Every outer loop that touches "each m in list" (then of or/and/if/priority/do/forEach.., ForEachDie's UseDie, Do's prepend) then acts on it TWICE: two copies of the outer then, two UseDie, prior actions prepended twice. A consequent list containing it is applied twice. Rust must keep this aliasing (shared handles, or mirror every mutation on both entries).

### 0.5 Which ludemes actually attach their `then` (there is NO general fallback)
A ludeme's then reaches a move only if the ludeme's own eval/iterator pushes it. `Game.moves` has a loop adding `legalMoves.then` (game/Game.java:2922-2927) but it sits in the simultaneous branch where `legalMoves = new BaseMoves(null)`, so it is **dead code**. (other/playout/PlayoutFilter.java re-attaches some thens in optimised playouts only.)
Ludemes that **do NOT attach their own then**, so it is silently lost:
`Surround, Directional, SetNextPlayer, SetCounter, SetPot, SetPending, Trigger, AvoidStoredState, Max Captures, Max Moves, Max Distance, ForEachPlayer (bug), FirstMoveOnTrack (bug), Add large-piece path`. `Random` (both forms) and `Note` take no `then` argument at all (`super(null)`); `Seq` and `Satisfy` neither. Claim's single-site path bakes its then into the move early (2.2).
(Wrappers such as `if/or/priority/do` still attach THEIR own then to such moves.)

### 0.6 Legal move post-processing (order matters)
`Game.moves` result is cached in the trial (recomputed if null or empty). Alternating: `phase.play.moves.eval`, then meta Swap (appends SwapPlayers moves when moveNumber == numPlayers-1 and mover != last turn mover), Pin, NoStackOn, then Automove/Gravity per move. Simulation games: all moves merged into ONE: copy(first) + append actions of the rest. Simultaneous: for p=1..n: eval p's phase, keep moves with `mover==p` (so effects that leave mover=0 vanish), else forced pass if active. Each p's phase is evaluated with state.mover unchanged.
`Trial.setLegalMoves` (other/trial/Trial.java:292): `for i: if !NoRepeat || !NoSuicide: legal.removeSwap(i--)` (**swap with last**, reorders), then if alternating, not over and empty: add forced pass (`ActionPass(forced=true)`, decision, mover, movesLudeme = Pass).

### 0.7 canMove / iterators
Default `Moves.canMove(ctx)`: exists generated m (eval, then attached) with NoRepeat && NoSuicide. Overrides: `If` (delegates to chosen branch), `Priority` (any child canMove), `Apply` (cond && effect.canMove), `Max Moves` (inner.canMove; ignores max), `Deal`/`Note` (false). `Or/And/If/ForEachPiece/Do` have lazy iterators that stop early (affects rng use, evaluation variables and crashes: `If.canMoveConditionally` with false cond and no else would NPE). `Or/And/If.canMoveConditionally` do not attach their own then, so with (no Repeat) the test sees positions without those consequences; `ForEachPiece` and `Do` do attach it. `next()` of `Or/And/ForEachPiece/Do` finds the following move before it returns the current one, so `Do` tests each move of its prior after the next has been generated.

**canMoveTo(ctx, target)** (used by `is Threatened`, 09-value-functions.md). Default: any m from movesIterator with toNonDecision==target (M/Moves.java:118). Overrides:
- If -> chosen branch; Or/And -> any child; Apply -> cond && effect.canMoveTo; Promote -> location==target.
- Do (E/requirement/Do.java:471-492): next != null -> `next.canMoveTo(ctx)` **without applying prior**; else ifAfterwards != null -> autoSucceeds ? prior.canMoveTo : any prior move to target that passes; else false.
- Always false: Pass, Bet, Propose, Deal, Note, Roll, Trigger, MoveAgain, AddScore, SwapPlayers, SwapPieces, Remember*, Forget*, SetPot, SetVar, SetTeam, SetNextPlayer, SetTrumpSuit, SetRotation, SetPending, SetScore.
- NOT overridden, so judged by the stored `to`: Vote (-1), PlayCard, SetCounter/Count/State/Value/ValuePlayer/Hidden, Sow (to=0), Flip (stack form to=0), Priority, Max*, Append, AllCombinations. A Sow can thus "threaten" site 0.

**Preprocess gaps.** Some arguments are never preprocessed: `Remove.level`, `Add.level` and Add's `apply.if`, `Slide` min, `Custodial` min, `Leap.forward`, `Shoot.piece`, `Promote` owner and target list, `ForEachPiece` player/container/top, `Max* withValue`, `SetTrumpSuit.suits`, and `directions` of Hop, Enclose, Push, Attract, Shoot, Directional, ForEachDirection, ForEachGroup. Almost every function gives the same answer without it, but functions that build their name list there do not: `(where Level "X" ..)`/`(where "X" ..)` return -1 (name list filled only in preprocess, WhereLevel.java:177-190, 363; WhereSite.java:312) and by-name `(sites Occupied .. component:"X")` finds nothing (SitesOccupied.java:269-279). Functions that read a site without a type (`(what at:..)`, `(is Occupied ..)`) read cells there, `(sites Occupied ..)` finds pieces on every kind of site, and `(is Empty ..)` and `(topLevel ..)` crash. Among the games only Ishighan.lud:153 (`remove .. level:(where Level "Stick" Neutral ..)`) puts one there, and it has no neutral Stick, so it is -1 -> level 0 either way.

### 0.8 RoleType -> players
`RoleType.toIntFunction(r)`: `IntConstant(r.owner)` if owner>0 else `Id(null,r)`. `manyIds(r)` = team roles, Ally, Enemy, NonMover, All, Friend.
`PlayersIndices.getIdRealPlayers(ctx, role)` (other/PlayersIndices.java:20+), ascending pid 1..n: All = everyone; Enemy = != mover (and not in mover's team if teams); Ally = teammates except mover (none without teams); Friend = team incl. mover, else [mover]; NonMover; Mover/Next/Prev/Player(ctx.player); TeamMover = members of the mover's team, or [mover] without teams (:290-300); Pk=[k] **except P10 -> [0]**; Teamk = members, or [k] without teams; anything else empty.
`Id.eval` (functions/ints/board/Id.java): role only: Neutral 0, Pk/Teamk k, TeamMover = mover's team, Shared/All/Each = n+1, Mover/Next/Prev, Player = ctx.player, others (Enemy, Ally, Friend, NonMover) **-1**. Name + role: first component e>=1 with `name.contains(n) && owner==player` (only Neutral, P1-P8, Shared, Mover, Next, Prev; else -1). Name only: first CONTAINER with the exact name, then first component with the exact name, else -1.

### 0.9 Argument objects (game/util/moves)
- `From(region, loc, level, if, type)`: `loc = region!=null ? null : loc ?? (from)`.
- `To(region, loc, level, if, rotations, type, apply)`: `loc = region!=null ? null : loc ?? (to)`.
- `Between(trail, if, before, range, after, apply)`: all optional. `Piece`: exactly one of name / component / names / components; name also sets `component = Id(name)`; names -> components=[Id].
- `IntArrayFromRegion(int?, region?)`: int fn -> `[v]` if v>=0 else `[]`; region -> sites.
- Region = bitset: `sites()` is **ascending, deduplicated**.
- `apply` (`E/Apply.eval`): `cond==null||cond ? effect.eval : empty`.
- `LastTo` = lastMove.toNonDecision (default, not after-consequences); `LastFrom` = fromNonDecision; -1 if none.
- Evaluation context fields all start at OFF(-1): from, level, to, between, pipCount, player, track, site, value, hint, edge; region/team null. A game keeps one context, so what a rule leaves in them (Add at one site: `to`; Step whose `if:` fails: `from`) is still there in the next turn. Working out the consequences of a move for display uses a copy.

### 0.10 Who sets `mover`
State mover (or given): Step, Slide(non-track), Hop, Shoot, FromTo, Select (these via setGeneratedMovesData), Add, Remove, Leap, Pass, PlayCard, Promote, Bet, Propose, Vote, SetTrumpSuit, SetNextPlayer, SetValuePlayer, SetTeam, SwapPlayers, SwapPieces, Append, Claim(region path), Satisfy(=1), ForEachPiece. All other effects leave mover=0 (incl. Sow, Flip, evalRegion of Step, slide-by-track).

---
## 1. Board movement effects

### 1.1 Step (E/Step.java)
Defaults: from: loc=(from), no region/level/cond; directions = Adjacent; to.cond = true; side effect = the whole `to.apply` (with its condition); stack=false; type = from.type, preprocess -> default site.
```
if from.region != null -> evalRegion          // but From with region has loc=null:
from = loc.eval; if from==-1 return empty
if from >= #elements(type) return empty
dirs = directions.convertToAbsolute(type, elem(from))     // BEFORE ctx.from is set
levelFrom = levelFn? : -1;  if levelFrom < -1 && levelFn: return empty
ctx.from = from; if fromCond false: return empty (ctx.from NOT restored)
for d in dirs: for step in trajectories.steps(type, from, type, d):
   to = step.to; ctx.to = to; if !rule: continue
   if exists m in out with m.from==from && m.to==to: continue      // dedupe
   if levelFrom==-1 || stack:
       level = stacking ? (stack ? -1 : sizeStack(from)-1) : -1
       a = ActionMove(type,from,level, type,to, OFF, -1, OFF, OFF, stack); m=Move(a); if stack: levelMin=0, levelMax=size-1
   else: a = ActionMove(type,from,levelFrom,type,to,-1,-1,-1,OFF,stack); levelMin=levelMax=levelFrom
   m = chainRuleWithAction(sideEffect, m)      // levels lost if effect produced anything
   out.add(m); m.from=from; m.to=to
restore to, from; setGeneratedMovesData(mover)
```
(`ActionMove` argument order: typeFrom, from, levelFrom, typeTo, to, levelTo, state, rotation, value, onStacking.)
**evalRegion (E/Step.java:256-345) quirk:** `From(region..)` has `loc()==null`, so `startLocationFn==null` and it returns **no moves at all** (line 260). Effectively `(from (sites ...))` Step generates nothing. (The rest of that path is unreachable from the grammar's From.)

### 1.2 Slide (E/Slide.java)
Parameters: `min = between.range.min` else -1; `max = range.max` else 1000; goRule = between.if else "(between) is in (sites Empty)"; stopRule = to.if (may be null); toRule = to.apply.if (gates the move); sideEffect = to.apply.effect (**without** its condition); trail = between.trail; betweenEffect = between.apply; dirs default Adjacent; stack=false; type default site. from = from.loc (null -> NPE if region given).
```
from=loc.eval; min=eval; if from==-1: return
if trackName != null: slideByTrack
ctx.from=from; dirs = convert(type, elem(from))   // AFTER ctx.from
levelFrom...; if <-1: return; max=eval; if fromCond false: return (from not restored)
for d in dirs: for radial in radials(type, from, d):
  betweens=[]; ctx.between = origBetween
  for i in 1..radial.len-1 while i <= max:
    to = radial[i]; ctx.to = to
    if stopRule && stopRule(): if min <= i: emit(STOP); break        // if min>i fall through
    ctx.between = to; if !goRule(): break
    if min <= i: emit(GO)
    betweens.push(to)
restore to, from, between; setGeneratedMovesData(mover)
```
emit:
- action: if levelFrom==-1 && !stack: `ActionMove(.., levelFrom=-1, to, OFF,-1,OFF,OFF,false)`, decision = isDecision; elif levelFrom==-1 || stack: level = stacking ? (stack? -1 : size-1) : -1, decision **always true**, levelMin/Max=0..size-1 if stack; else piece-at-level (levelTo=-1,state=-1,rot=-1), decision always true.
- chain sideEffect: in STOP emits for all three forms; in GO emits **only for the first (plain) form**.
- trail: if let: piece=let.eval; `for k in 0..i-1: move.actions.append(ActionAdd(type, radial[k], piece, 1))` (includes k=0 = from; appended after the move action).
- betweenEffect: for b in betweens (in order): ctx.between=b; move=chainRuleWithAction(betweenEffect, move) (so later between's effect runs first).
- if toRule==null || toRule(): add; set from, between=copy(betweens), to.
ctx.to at toRule time is `to`; ctx.between is left as last between set.

**slideByTrack** (E/Slide.java:389-491). Tracks precomputed: all with name == trackName, or all if "AllTracks". If none: empty.
```
from=loc; ctx.from=from; if fromCond false return
for track: for i with elems[i].site==from:
  idx=i; bump=elems[i].bump; n=1
  while elems[idx].next != -1 && n < track.len && n <= max:
     to = elems[idx].next; ctx.to=to
     if bump>0 || trackName != "AllTracks":
        if stopRule && stopRule(): if min<=n: m = move(from->to); chain sideEffect; add; break
        else: if min<=n && (toRule==null||toRule()): add plain move(from->to)    // ELSE of stopRule test
     n++; ctx.between=to; if !goRule(): break
     idx = elems[idx].nextIndex; bump += elems[idx].bump
restore; attach then to each; movesLudeme=this        // mover stays 0; no between recorded
```
`ActionMove(type,from,-1,type,to,OFF,-1,OFF,OFF,false)`, decision=isDecision. Note with "AllTracks" and bump<=0 nothing is generated (the whole if/else is skipped).

### 1.3 Hop (E/Hop.java)
Parameters: from.loc or (from) (region ignored); fromCond; hurdle = between==null ? true : between.if (**between given without if -> null -> never hurdles**); before = between.before ?? 0; minLen/maxLen = between.range ?? 1..1; after = between.after ?? 0; sideEffect = between.apply (with condition); goRule = to.if; stopRule = to.apply.if; stopEffect = to.apply.effect; dirs Adjacent; stack=false. `to` is mandatory.
```
from=..; if -1 return; dirs = convert(type, elem(from)) (before ctx.from=from)
evaluate before,minLen,maxLen (if same fn object, not re-evaluated),after; ctx.from=from
if minLen==0:
  for d: for step in steps(type,from,type,d): to
     if fromCond false: continue; ctx.to=to; if !goRule: continue; dedupe(from,to)
     m = Move(ActionMove(type,from,-1,type,to,OFF,-1,OFF,OFF,stack)) ; if stack levels 0..size-1
     chain sideEffect; add; from,to
if maxLen > 0:
  for d: for radial in radials(type,from,d):
    for i in 1..len-1:
      hurdle0 = radial[i]; if fromCond false: continue
      ctx.between=hurdle0
      if hurdle && hurdle():
         locs=[hurdle0]; L=1; h=i+1; wrong=false
         while h<len && L<maxLen: ctx.between=radial[h]; if !hurdle(): wrong=true; break; locs.push; L++; h++
         if L<minLen || (wrong && L==maxLen): break
         for k = L-minLen down to 0:
           for a = h-k; a < len; a++:
             to=radial[a]; ctx.to=to
             if !goRule():
                 if stopRule && stopRule(): m=Move(move); chain stopEffect; add; from, between=all locs, to     // no sideEffect
                 break
             if stopRule == null:
                 m=Move(move); chain stopEffect (if any)
                 for j in 0 .. locs.len-k-1: ctx.between=locs[j]; chain sideEffect
                 add; from, between=all locs, to; if stack: levelMin=0, levelMax=size-1
             if (a - h + 1) > (after - k): break
         break            // only the first hurdle on a radial
      ctx.to = hurdle0
      if i > before || !goRule(): break
restore to,from,between; setGeneratedMovesData(mover)
```
`h` is the first index after the hurdle run; k>0 lands inside the hurdle run. With a stopRule, a landing satisfying goRule generates nothing (only the `!goRule && stopRule` landing). The plain action in this part is `ActionMove(type,from,-1,type,to,OFF,-1,OFF,OFF,stack)`; no dedupe here.

### 1.4 Leap (E/Leap.java:107-180)
walk = `(sites Walk from steps rotations)`; forward default false; goRule = to.if (mandatory, else NPE); side effect = whole to.apply.
```
from; graph = topology of container(from)
facing = forward ? component(what(from)).dirn : null (null if empty)
if from==-1 return; ctx.from=from; if fromCond false return (not restored)
for to in walk (ascending unique):
   if facing==null || checkForward(facing, from, to): ctx.to=to; if !goRule continue
      m = Move(ActionMove(type,from,-1,type,to,OFF,-1,OFF,OFF,false)); chain; add; from,to
restore; set mover; attach then; movesLudeme
```
checkForward compares TopologyElement row/col strictly: N row>from; NE row> && col>; E col>; SE row< && col>; S row<; SW row< && col<; W col<; NW row> && col<; any 16-wind direction -> false.
**SitesWalk** (game/functions/region/sites/walk/SitesWalk.java:75-160): rotations default true. Start headings = all supported orthogonal directions (only the first if rotations false). For heading x path: F = trajectories.steps(type,cur,heading): take the LAST step with same siteType (none -> path fails); R/L = turn repeatedly until a supported orthogonal direction. Surviving end sites collected (then bitset).

### 1.5 Shoot (E/Shoot.java:117-177)
from default (last To); between.if (goRule) is built **but never used**; toRule = to==null ? "(to) in (sites Empty Cell)" : to.if (NPE if `to` without if); dirs = Adjacent or given; piece = what.component.
```
if from==-1 return; piece=eval; if piece<0 return
for d: for radial in radials(type,from,d): betweens=[]; ctx.between=orig
   for i in 1..: to; ctx.to=to; if !toRule: break
       ctx.between=to; m=Move(ActionAdd(type,to,piece,1)); add; m.from=to; m.between=copy(betweens); m.to=to; betweens.push(to)
restore to,between; setGeneratedMovesData(mover)
```
No dedupe.

### 1.6 FromTo (E/FromTo.java:161-436)
`copy` default false; `mover` default state mover (else `Id(role)`); typeFrom/To default site at preprocess, but `typeToDefined = to.type != null` recorded at construction. captureRule/Effect = to.apply.if / .effect. moveRule = to.if ?? true.
```
sitesFrom = from.region ? region.sites : [locFrom]
for from in sitesFrom where from > -1:
  cidFrom = from >= containerId.len ? 0 : containerId[from]; rtF = cidFrom>0 ? Cell : typeFrom
  what = cs.what(from,rtF); if what<=0 continue
  ctx.from=from; copyTo=copy.eval; if fromCond false: continue
  sitesTo = to.region ? sites : [locTo]; count = count?.eval ?? 1; ctx.from=origFrom
  if component[what] is large: append evalLargePiece(from, sitesTo); continue
  for to in sitesTo where to > -1:
    if typeToDefined: cidTo = typeTo!=Cell ? 0 : containerId[to]; rtT=typeTo
    else: cidTo = bounds-checked containerId[to]; rtT = cidTo>0 ? Cell : typeTo
    build action (table); if isDecision: a.decision
    ctx.from=from; ctx.to=to
    if moveRule():
      ctx.from = origFrom                       // !
      m=Move(a); m.from=from; m.to=to
      if game.isStacking:
          lv = levelFrom==null ? size(from)-1 : levelFrom.eval ; levelMin=levelMax=lv
          if stack: levelMin=0; levelMax=size-1; m.setLevelFrom(0)
      if to.rotations != null: for r in rotations.eval: m2=copy(m) + ActionSetRotation(typeTo,to,r); add m2   // apply effect skipped (own then still attached below); levels lost; all m2 share the one move action object
      elif captureRule==null || captureRule():   // evaluated with from = origFrom, to = to
          ctx.from=from; ctx.to=to; m=chainRuleWithAction(captureEffect, m); m.from=from; m.to=to; add
      else: add m
restore; setGeneratedMovesData(all, moverToSet)     // attaches then
```
Action table (`size(x)` = sizeStack(x)):

| condition | action |
|---|---|
| levelTo, !stack, no levelFrom | ActionMove(rtF,from,-1,rtT,to,levelTo,-1,-1,OFF,false); setLevelFrom(size(from)-1) |
| levelTo, !stack, levelFrom | ActionMove(.., levelFrom, .., levelTo, -1,-1,OFF,false) |
| levelTo, stack | ActionMove(..,-1,..,levelTo,-1,-1,OFF,true); setLevelFrom(0) |
| no levelTo, no levelFrom, no count | copyTo ? ActionCopy(rtF,from,-1,rtT,to,OFF,-1,OFF,OFF,false) : ActionMove(..OFF,-1,OFF,OFF,stack); setLevelFrom(stack?0:size(from)-1) |
| levelFrom (no levelTo) | ActionMove(..levelFrom,..,-1,-1,-1,OFF,false) |
| count present | !stackingGame && !stack: ActionMoveN(rtF,from,rtT,to,count), setLevelFrom(size(from)-1); else ActionSubStackMove(..count), setLevelFrom(size(from)-count), setLevelTo(size(to)) |

- The setLevelFrom/To calls in the table and `m.setLevelFrom(0)` only matter for the action classes listed in 0.1; on the plain top-piece move they do nothing. ActionCopy.apply rebuilds its move with `ActionMove.construct(levelFrom..)`, so there the level counts (Minesweeper: `copy:True stack:True`).
- levelTo/levelFrom functions run while the action is built, BEFORE ctx.from/ctx.to are set for this pair: they see ctx.from=origFrom and ctx.to = the `to` of the PREVIOUS iteration (or the caller's). levelFrom is evaluated again for levelMin and levelMax, with ctx.from=origFrom and ctx.to=to (FromTo.java:233-392).

**evalLargePiece**: localState=state(from); nStates=4*walk.length; locs0=piece.locs(from,localState); T = sitesTo ++ locs0[1..] (dups allowed).
for to in T, s in 0..nStates: locs=piece.locs(to,s); skip if empty; valid: non-domino -> every loc in T or == from; domino -> every loc isPlayable or moveNumber<=0. If valid && (from!=to || localState!=s): ActionMove(typeFrom,from,-1,typeTo,to,OFF,s,OFF,OFF,false); chain captureEffect (**no moveRule, no captureRule**; ctx.from/ctx.to are NOT set for it, FromTo.java:440-523); from,to,state=s. movesLudeme set.

### 1.7 Select (E/Select.java:120-229)
region = from.loc|region; regionTo = to.region, else to.loc (note To always has loc if no region), else null (only if to==null). conds default true. mover default state mover.
```
for site in region:
  if typeFrom==Cell: skip if >= containerId.len; cid=containerId[site]  else skip if >= #elements; cid=0
  levelFrom = !stacking ? -1 : (levelFn?.eval ?? size(site)-1)      // evaluated before ctx.from is set
  ctx.from=ctx.to=site; if !cond continue
  if regionTo==null: ActionSelect(typeFrom,site,levelFrom,null,-1,levelFrom); from=to=site
  else for siteTo (skip <0 / out of range): levelTo = levelToFn?.eval ?? size(siteTo)-1 (before ctx.to set); ctx.to=siteTo
        if conditionTo: ActionSelect(typeFrom,site,levelFrom,typeTo,siteTo,levelTo); from=site,to=siteTo
restore; setGeneratedMovesData(moverToSet)
```

---
## 2. Placement / removal / simple decisions

### 2.1 Add (E/Add.java:152-459)
components = what? (components ?? [component ?? mover]) : [mover]; state = what.state; count default 1; `stack:` flag unused in eval. type default site. `site = to.loc` (always set unless to.region).
```
if count<1: empty
for compFn: id=eval; if id==-1 continue
  if component large: append largePiece(); continue
  if site != null:                               // single-site
     s=site.eval; ctx.to=s                      // stacking: s=-1 crashes (Add.java:198), otherwise a move at -1
     if to.if==null || to.if():
        state = localState?.eval ?? -1
        a = level==null ? ActionAdd(type,s,id,1,state,-1,-1) : ActionInsert(type,s,level,id,state)
        if stacking: a.levelTo = size(s); decision if isDecision   // containerId[s] whatever the type: a vertex can get the height of a hand
        m=Move(a); append (count-1) further identical actions (not decision, no levelTo)
        if apply!=null && (apply.if==null || apply.if): ctx.from=ctx.to=s; m=chainRuleWithAction(apply, m)
        from=to=s; if type==Edge: m.edge=s, oriented=false
        out.add(m); restore from,to
        for m in out: m.mover=mover; attach then
        movesLudeme; RETURN                       // later components ignored
  // fall-through (site failed or no site)
  if region==null: return out                    // Add.java:262-263: ctx.to stays = s (NOT restored)
  for s in region (ascending): ctx.to=s; if to.if passes:
        state = localState?.eval ?? -1; build a (decision=isDecision), levelTo, count copies as above
        if apply && cond: ctx.from=ctx.to=s; m=chain(apply,m); out.add(m)    // ADD #1
        from=to=s (edge fields); attach then; m.mover=mover
        out.add(m)                                                            // ADD #2
restore to,from; movesLudeme
```
**Quirk:** region path with a passing apply-effect lists the same move twice (E/Add.java:309 and :338), both sharing one object; the `then` attached between the two adds is on it once, but outer loops double up (0.4). Real games hit this: Affinage, N-Mesh, Throngs, Garrisons, Compart, Scaffold, Defector Y, 00'Y', Stargazers, Hordes Realm. (The move cache is never used: allowCacheUse stays false.)
**apply.if runs twice**: first in Add with ctx.from=orig, ctx.to=s; if true, again inside Apply.eval with ctx.from=ctx.to=s (Add.java:220-225, 303-308). The effect applies only if both hold.
Large piece: nStates=4*walk.length; for site (single) or each region site, for state s (only the given localState if set): locs=piece.locs(site,s); non-empty and all empty in the site's container -> Move(ActionAdd(type,site,id,1,s,..)), from=to=site, mover, state=s. No to.if, no count, no apply, no then. Single-site: returns directly.

### 2.2 Claim (E/Claim.java:108-250)
Like Add without count/level/apply. Single-site path: if test passes: ActionAdd(type,s,id,1,state); from=to=s (edge fields); **if then != null: evaluate then NOW (ctx.from=ctx.to=s, pre-claim state) and append all actions of its moves into the claim move** (their own thens are dropped; no then is attached to the move); add; return (mover NOT set). If the test FAILS it falls through to `region.eval` with region==null: NullPointerException, where Add returns empty (Claim.java:186-187). Treat as an error, not as "no moves".
A single site of -1 gives a claim at -1 that changes nothing, and only the first component is tried.
Region path: per passing site ActionAdd; from=to; attach then; mover. `(from)` and `(to)` go back only after the last component, so a later component is worked out with those of the last site. No componentId==-1 check. (Edge type region path indexes a cache sized by player count; component ids > players would crash.)

### 2.3 Remove (E/Remove.java:102-163)
Args: exactly one of loc/region; level; `at:` when (default now; EndOfTurn -> applied=false); count default 1.
```
for loc: cid; rt = cid>0?Cell:(type??default); skip loc<0; skip what(loc)<=0
  level = levelFn ?? size-1; if <0: 0; if !stacking || size==level+1: level=-1
                                                 // a level fn returning -1 therefore means BOTTOM (0), not top; see preprocess gaps 0.7
  m = Move(ActionRemove(rt,loc,level,applyNow)) (+decision); append count-1 more identical; mover; attach then
```
movesLudeme.

### 2.4 Pass / PlayCard / Propose / Vote / Bet / SetTrumpSuit / Promote
- Pass: one `ActionPass(forced=false)`; from=to=-1; mover; attach then. movesLudeme not set.
- PlayCard: for containers cid>=1 owned by mover, sites ascending, level 0..size-1: ActionMove(Cell,site,level, Cell, **mover-1**, -1,-1,-1,OFF,false); from=site, levels=level, to=mover-1; then.
- Propose: per proposition string (order): ActionPropose(string, registeredIndex); from=to=-1; mover; then. Vote: same with ActionVote; movesLudeme not set.
- Bet: who|role exactly one. `for i in range.min..=range.max`: ActionBet(player,i); all actions decision=true; from=to=-1; mover = player in simultaneous mode else state mover; then.
- SetTrumpSuit: per suit of suits (or [suit]): ActionSetTrumpSuit; from=to=-1; mover; then.
- Promote (E/Promote.java): location default (to); <0 -> empty. Target: `components` -> each eval; else names (name / names); else `component` eval (id<1 -> empty, use its name). With names: owner(who|role) null -> getComponent(name).index (error if missing); else first component j>=1 with `name().contains(name) && owner==ownerId` (0 if none). One ActionPromote(type,loc,what) per target in order; from=to=loc; mover; then.

### 2.5 Swap
- SwapPlayers: ActionSwap(p1,p2) (decision **always**) + ActionSetNextPlayer(mover); mover; then.
- SwapPieces: locA default (last From), locB default (last To). whatB=whatCell(locB). actions: ActionMove(Cell,locA,-1,Cell,locB,OFF,-1,OFF,OFF,false), ActionAdd(null type, locA, whatB, 1). from=locA,to=locB; mover; then.

---
## 3. Capture-like effects (usually consequents)

`(from Cell)` without a site means `(from)`, not the default below: only a missing `(from ...)` gives the default. Enclose alone falls back to `(last To)` when `(from ...)` names a region; the others crash with one.
The default conditions compare the **number of the site** with players: `new IsEnemy(Between.instance(), null)` is `(is Enemy (between))`, not `(is Enemy (who at:(between)))`.

### 3.1 Custodial (E/Custodial.java)
Defaults: from=(last To); direction Adjacent; range min=0, max=1000; target = `(is Enemy (between))`; friend = `(is Friend (to))`; effect = `(remove (between))`.
```
if from==-1: return empty (no then)
radials = radials(type, from, dirn)
if max==1 && min<2: short   elif max>1 && min<=max: long   else nothing
short: for r: b=r[1]; if r.len<3 || !target(b) || !friend(r[2]): continue
       ctx.between=b; out.addAll(effect.eval); out.last.between=[b]        // crashes if effect empty and out empty
long:  for r: p=1; while p<r.len && p<=max && target(r[p]): p++
       if p==1 || min >= p: continue
       fp = p<r.len ? r[p] : -1; if friend(fp):
           for i in 1..p: ctx.between=r[i]; out.addAll(effect.eval)
           if out nonEmpty: out.last.between = [r[1..p]]
attach then; restore between,to,from; movesLudeme
```
target(x) sets ctx.between=x then evaluates; friend(x) sets ctx.to=x. ctx.from is unchanged (not set to `from`). friend(-1) IS evaluated at the board end. During effect ctx.to = friend site.

### 3.2 Surround (E/Surround.java:119-199)
Defaults: from=(from); relation Adjacent; target/friend/effect as Custodial; except=0; with=none.
```
if from==-1 return
for r in radials(type, from, dirn): if r.len<2 continue; u=r[1]; if !target(u) continue
  except=0; ok=false
  for r2 in radials(type,u,dirn): f=r2[1]; threat = r2.len<2 || f==from || friend(f)
       if !threat: except++
       if with==-1 || what(f)==with: ok=true
       if except>nb: break
  if except<=nb && ok: ctx.between=u; out.addAll(effect); out.last.between=[u]
restore; movesLudeme       // then NOT attached
```

### 3.3 Intervene (E/Intervene.java)
Defaults: from=(last To); min=max=1; dirn Adjacent; target = `(is Enemy (to))` (to.if); effect = `(remove (to))` (to.apply). Radials = `radials(type,from).distinctInDirection(dirn)`.
```
if from==-1 return
if max==1 && min==1:
  for r: if r.len<2 || !target(r[1]) continue
     found=false; for o in r.opposites (if any): if o.len>=2 && target(o[1]): ctx.to=o[1]; out+=effect; found=true
     if found: ctx.to=r[1]; out+=effect
else:
  for r: S = maximal target run r[1..] (cut at max); if |S|<min || |S|>max continue
     if r.opposites: found=false; acc=[]           // acc NOT cleared between opposites
        for o: acc += target run of o (cut at max); if |acc|<min || |acc|>max continue
               for s in acc: ctx.to=s; out+=effect (may repeat earlier sites); found=true
        if found: for s in S: ctx.to=s; out+=effect
attach then; restore to,from; movesLudeme
```

### 3.4 Directional (E/Directional.java:97-146)
from=(last To); target default `(is Enemy (to))`; dirs: given, else all directions from `(last From)` to `(last To)` (every supported direction whose radial from lastFrom contains lastTo).
```
for d: for r in radials(type,from,d): for i in 1..: if !target(r[i]) break
        ctx.from=-1; ctx.to=r[i]; out.addAll(effect); restore
restore; movesLudeme      // then NOT attached
```
No guard for from==-1 (would crash, Directional.java:101-108).
**Quirk:** the default effect is `(remove (from))` and ctx.from is set to OFF, so the default removes nothing.

### 3.5 Enclose (E/Enclose.java:111-320)
from=(last To); dirs Adjacent; target default `(is Enemy (between))`; effect `(remove (between))`; numException=0.
```
if from<0 or >=#elements or what(from)<=0 (container 0): return
ex = numException; emptyMode = targetRule.concepts(game).get(IsEmpty)   // static, Enclose.java:140; see below
around=[]: for d in dirs(from): for step: b; if b∉around: if target(b) push; elif ex>0 && what(b)==0 push
checked[]=false
outer: for t in around: if checked[t] continue
   left=ex; if left>0 && what(t)==0: left--
   group=[t]; BFS in list order: for site: for d in dirs(site): for step: b ∉ group:
          if target(b) push; elif what(b)==0: if left>0 {push; left--} else continue outer
        checked[site]=true  (after site fully processed)
   wall=[]: for g in group: dirs/steps: to ∉ group and ∉ wall:
          if (emptyMode ? target(to) : what(to)==0) continue outer   // liberty
          else wall.push(to)
   if emptyMode: cur=wall[0]; while wall.len != 1: take first step in steps(cur, All) whose to ∈ wall: wall.remove(cur); cur=to
                 if none: continue outer
   for b in group: ctx.between=b; out.addAll(effect.eval)
   out.last.between = group           // crash if out empty
restore to,between; attach then; movesLudeme
```
(`sitesChecked` only skips later seeds; empty `wall` in emptyMode would crash.)
**emptyMode** is a syntactic property of the target rule: concepts are OR-ed up the tree. `(is Empty ..)` sets IsEmpty (IsEmpty.java:90). `not` rewrites its child's set by an else-if chain (Not.java:93-110): `(not (is Friend ..))` -> adds IsEmpty+IsEnemy; `(not (is Enemy ..))` -> adds IsEmpty+IsFriend; `(not (is Empty ..))` -> CLEARS IsEmpty. So a target of `(not (is Friend ..))` also turns emptyMode on. Games with an "enemy or empty" target: Guettal, Mig Mang.

### 3.6 Flip (E/Flip.java:69-146)
loc default (to); -1 -> empty. container/type as usual. s=size.
- s>1: one Move([]) : for level 0..s-1: ActionRemove(type,loc,level,true) (records what,state,rot,value per level first); then for k in 0..s-1: element e=old[s-1-k] (stack reversed): state = flips? flip(e.state) : e.state; ActionAdd(type,loc,e.what,1,state,e.rot,e.value,onStack=true). (from=to=0.)
- s==1: what==0 or component has no flips -> empty; else ActionSetState(type,loc,-1,flip(state)).
- flip(x) = x==A?B : x==B?A : x.  Attach then; movesLudeme.

### 3.7 Push (E/Push.java:72-136)
from=(last To); -1 -> empty. dirs = given; uses **only the first**. For each radial: cur=what(r[0]) (container 0); emit Move(ActionRemove(type,from,-1,true)); for i in 1..: to; w=what(to); if w!=0: emit Move(Remove(to)); emit Move(Add(to,cur)); cur=w; else emit Move(Add(to,cur)); break. Each is a separate Move (mover 0, from/to from action). A full line loses the last piece. then+movesLudeme.

### 3.8 Attract (E/Attract.java:74-136)
from=(last To); dirs Adjacent/given. For d, radial: P=[]; for i in 1..len-1: what!=0 -> P.push, emit Move(Remove(defaultSite, r[i], -1, true)). Then for j in 1..=|P|: emit Move(Add(type, r[j], P[j-1], 1)). Separate moves; only what preserved. then+movesLudeme.

### 3.9 TakeControl (E/take/control/TakeControl.java:101-176)
newOwner = by|By; owner = of|Of; ownedSites = owned.sites(owner) (role All: concat pid 0..=players().size()); ownerRole is dereferenced, so integer `Of:` NPEs. If at/to given: filter to those sites. For each site: comp = first index>=1 with owner==newOwner and same name-without-number; none -> skip. The piece is read from `containerState(containerId[site])`, where a hand ignores the type. A list of pieces that is out of date can lead to a site without one: component 0 is a neutral "Disc", so this adds a Disc of the new owner with count 0. Move[ActionRemove(type,site,-1,true), ActionAdd(type,site,new,count,state,rotation,value)]; from=to=site. then+movesLudeme.

---
## 4. Sow (E/Sow.java:165-367)
Defaults: start=(last To); count = `(count at:start)`; numPerHole=1; includeSelf=true; if (captureRule)=true; apply = captureEffect (may be null); origin=false; skipIf, sowEffect, backtracking, forward, owner optional. Preprocessed tracks: all, or those whose name **contains** trackName.
```
start,count,numPerHole eval; move=Move([]); seeded=0; owner = ownerFn?.eval ?? -1
track = first t with: trackName==null || (owner==-1 && t.name==trackName) || (owner!=-1 && t.owner==owner && t.name contains trackName)
if none: return empty
i = index of first elem with site==start (len if absent)
ctx.from=start
if origin():
    append actions of sowEffect.eval (if any)
    n=0; while n != numPerHole: if seeded<count: append ActionMove(type,start,-1,type,start,OFF,-1,OFF,OFF,false); n++; seeded++
    ctx.to=start
ctx.from=origFrom                               // restored before the main loop
if seeded < count:
  skipped=0
  for index in 0..count-1:                      // runs count times even if origin used seeds; exits via break
     ctx.value = count - index
     if i >= track.len: RETURN empty (start not on the track; ctx.to and ctx.value stay changed, Sow.java:229-233)
     to = elems[i].next; ctx.to=to
     if skipIf && skipIf() && skipped < 10000: index--; skipped++; i = elems[i].nextIndex; continue
     skipped=0
     if !includeSelf && to==start: i=elems[i].nextIndex; to=elems[i].next      // ctx.to stays start; skipIf not rechecked
     read state/rotation/value of start and of to (container 0, pre-move state)
     numPerHole = re-eval
     append sowEffect.eval actions
     n=0; while n != numPerHole:
        if seeded<count: append ActionMove(type,start,-1,type,to,OFF, sS!=tS?tS:-1, sR!=tR?tR:-1, sV!=tV?tV:-1, false)
        n++; seeded++
     i = elems[i].nextIndex
     if seeded >= count: break
out=[move]                                        // even if it has no actions
if captureEffect != null:
  nc = TempContext(ctx); move.apply(nc,false)     // nc inherits to = last hole, value
  k=0
  while captureRule(nc):
     nc.from=start
     for m in captureEffect.eval(nc): move.actions.addAll(m.getActionsWithConsequences(nc))   // nc is NOT updated
     if backtracking==null && forward==null: break
     if backtracking: if !backtracking(nc) break; to=elems[i].prev; i=elems[i].prevIndex; nc.to=to; if !backtracking(nc) break; if to==start break
     if forward: if !forward(nc) break; if !track.looped && elems[i].next==-1 break; to=elems[i].next; i=elems[i].nextIndex; nc.to=to; if !forward(nc) break
     if ++k >= track.len: break
restore to,from,value; attach then; movesLudeme            // from=to=0, mover=0
```
On a non-looped track the last elem has next=-1. With numPerHole 0 there, or no seeds left to drop, the sowing just ends [ran]. Seeds that are dropped at -1 stop Java, some while making the actions and some while carrying them out [ran], unless the start is not on the track: then the move with the seeds of `origin` is thrown away [ran]. Going on past -1 also stops Java (elems[-1]).
Without `apply`, `if`, `backtracking` and `forward` are never asked [ran].
After the sow loop `elems[i].site` is the last sown hole, so backtracking's `prev` is the hole before it.

---
## 5. State-setting effects (one Move each unless noted; "T" = attach then)

| ludeme | behaviour |
|---|---|
| MoveAgain | ActionSetNextPlayer(state.mover); T |
| SetNextPlayer(who/nextPlayers) | per id (skip <1 or >n, prints warning): ActionSetNextPlayer; from=to=-1; mover; **no T** |
| SetScore(player/role, score) | role != null: one per getIdRealPlayers(role) (player fn ignored), else player; ActionSetScore(pid,score,add=false); T |
| AddScore | same but add=true; len=min(players,scores); role form: score eval once per role, one move per real pid; T |
| SetValuePlayer | pid,value; pid<0 or >n -> empty; ActionSetValueOfPlayer; from=to=-1; mover; T |
| SetVar(name,value=-1) | name==null: ActionSetTemp else ActionSetVar; T |
| SetCounter(v=-1), SetPot(v=-1) | ActionSetCounter/SetPot; **no T** |
| SetPending(value,region) | region==null: ActionSetPending(value ?? -1). Else one move with one ActionSetPending per site; empty region -> nothing. **no T** |
| SetState(type,at,level,value) | value<0 or level<-1 -> empty; site<0 or out of container range -> empty; ActionSetState(realType,site,level??-1,value), realType = Cell in a hand. Evaluated in the order value, level, site; T |
| SetValue (site) | value<0 or level<-1 -> empty; ActionSetValue(type,site,level??-1,value) (no range check, and type stays as given or the default of the board, also in a hand). Evaluated in the order level, value, site; T |
| SetCount | what=what(at); ActionSetCount(type,at,what,count); T |
| SetRotation(to,directions/direction,previous=**true**,next=**true**) | site = to.loc ?? (from); -1 -> empty. Moves in order: one per listed direction; then if previous: rot>0?rot-1:max; then if next: rot<max?rot+1:0 (max = maximalRotationStates-1). from=to=site; mover; decision if isDecision; T. So listed directions come WITH previous/next unless disabled |
| SetTeam(team, roles) | one Move([]) with ActionAddPlayerToTeam(team,pid) for valid 1..n (from=to=-1, mover set if any); always added; T |
| SetHidden(dataTypes?,at/region,level=0,value=true,to/To) | one Move([]). If `To` role is manyIds: players = getIdRealPlayers; else the single who, only if 1<=who<=n. Loop order: dataType -> site -> player. dataTypes null: ActionSetHidden; else ActionSetHidden{What,Who,State,Count,Rotation,Value}(pid,type,site,level,value). Added even if empty; T |
| RememberValue(name,value,unique=false) | if unique and value already in (named or unnamed) list -> no move; else ActionRememberValue; T |
| RememberState | ActionStoreStateInContext; T |
| ForgetValue | ActionForgetValue(name, value); T |
| ForgetValueAll(name) | one Move: named: forget each value of that list. Unnamed: each unnamed value, then each value of every named list, in **java.util.HashMap<String,..> bucket order** (State.java:140, 505): bucket = (h ^ h>>>16) & (cap-1) with h=String.hashCode, cap 16 doubling when size > 0.75*cap; insertion order only within a bucket. Omitted if no actions; T |
| Trigger(event, player/role) | ActionTrigger(event,victim). **no T**, no movesLudeme |
| Note | msg (stringified value; messageDirection uses first centre site), prefixed "P<id> " if `Player:` given; formats: int array prints Java's identity string `[I@hash` (not reproducible, Note.java:214), region `{a, b}` (TIntArrayList), range `[min;max]`, float Java float text; To==All or (to,To both null): one ActionNote per player 1..n; else to that pid if valid. Never counts for canMove |
| Roll | for each hand-dice container, for each die loc in order: v = component.roll(ctx) (rng); ActionUpdateDice(loc,v). Then ActionSetDiceAllEqual(all v equal). One Move; T |
| TakeDomino | if remaining empty -> none; first hand container owned by mover, first empty site (else none); i=rng.nextInt(n); ActionAdd(Cell,site,remaining[i],1,state 0); T |

Deal Cards (E/Deal.java:94-145): no deck -> empty. hands = sitesFrom of hand containers that are not deck/dice; must number numPlayers. count default 1; size=sizeStack(deck site); size < count*hands -> error. h = beginWith-1 (else 0); for c in 0..count*hands-1: separate Move ActionMove(Cell,deck,size-1-c, Cell,hands[h], OFF,OFF,OFF,OFF,false); h cycles. T.
Deal Dominoes (:153-214): hands as above; toDeal=[1..components.len-1]; while dealt < **count*2** (not *players): i=rng.nextInt(|toDeal|); ActionAdd(Cell, hands[dealt % n] + dealt / n, comp, **count**, state OFF, rot OFF, value -1) as its own Move; toDeal.removeAt(i) (order preserving). T.

Satisfy (E/Satisfy.java:79-177; deduction puzzles; own then forced null): type=default; min,max = board range; sites = game constraint variables minus those set by the start `set` rule (only start `rules()[0]` is inspected, Satisfy.java:95-103). For site, for v in min..=max: (1) moveSet=ActionSet(type,site,v) decision, from=to=site; apply with game.apply on a TempContext; keep if all constraints hold. (2) moveToggle=ActionToggle(type,site,v) decision, from=to=site; keep unless (site resolved && bit(site,v)). Order set then toggle per v. All movers = 1.

---
## 6. Logical operators

- **If(cond, list, else)** (O/logical/If.java:118-146): chosen = list | else | empty; append own then to every move; returns the child's Moves object. canMove delegates.
- **Or** and **And** are identical (O/logical/{Or,And}.java): concatenate all children's eval in order, attach then. No dedupe, no short-circuit.
- **Append(list)**: ev = list.eval; `setDecision(true)` on every m; empty -> empty; newMove = Move(ev) (only first stays decision); mover; attach then; movesLudeme.
- **AllCombinations(A,B)**: a=A.eval, b=B.eval (both before combining); for m1 in a: for m2 in b: Move(m1, m2) (nested, shared objects keeping their decisions and own thens; stored from/to = `m1.from()/to()` in the Action sense, so **-1 unless m1 has a decision action**; no mover/between/movesLudeme, AllCombinations.java:73); attach then.
- **Seq(moves[])** (no then): tmp=TempContext; for each rule: list=rule.eval(tmp); for m in list: r=m.apply(tmp,store=true); out.push(r). Outputs are applied/flattened moves (no then).
- **Apply**: see 0.9.

## 7. forEach

### 7.1 forEach Piece (O/foreach/piece/ForEachPiece.java)
Args: on (type, **not** defaulted: may stay null), item/items (names; none = all), container, specificMoves, player|role (default Mover), top (default false).
Preprocess: `compIndicesPerPlayer[p]` for p in 0..=players().size(): component indices e>=1 ascending with owner==p (or all comps at p==players().size() when role is All/Each), filtered by name-without-number ∈ items. Component generators preprocessed here. Container omitted -> index 0 (other/ContainerId.java:56-63).
Generation (eval = drain iterator):
```
if trial over: none
sp = player.eval; owned positions; cont = container.eval; cs
[minIdx,maxIdx) = [sitesFrom[cont], + (cont!=0 ? numSites : #elements(type??default)))
top = topFn.eval once
for compId in compIndicesPerPlayer[sp] in order:
   positions = owned list for (sp, compId); for role All/Each use the component's owner
   if type != null && positions nonEmpty: positions = those with siteType==type, **REVERSED order**
   else positions in owned-list order
   for pos in positions (live list, by index):
       if pos.site outside [min,max): skip
       if top && sizeStack(site) != pos.level+1: skip
       ctx.from=site; ctx.level=level
       if sp==mover || sp>numPlayers || sp==0: pm = specificMoves?.eval ?? component.generator.eval (empty if none)
       else: save prev,mover,next; prev=mover; mover=sp; next=oldMover; pm=...; restore
       restore from, level
       yield all pm in order
```
On yield: attach ForEachPiece.then, set m.mover = state.mover (the real mover, even for other players' pieces). (The lazy canMove variant sets mover=sp instead.) ctx.to is not touched.
Owned-list order is history dependent (other/state/owned): Flat* variants `add` appends and `remove` swaps with last; CellOnlyOwned/FullOwned `add` appends and `remove` preserves order. `owned.sites(p)` concatenates per-component lists (FullOwned dedupes).

### 7.2 forEach Die (O/foreach/die/ForEachDie.java:84-244)
handDiceIndex=0, combined=false, replayDouble=false, if=true.
```
if currentDice==null: empty
dv = currentDice(idx); cont = handDice[idx].index
rd = replayDouble && all dv equal
for i, pip in dv: ctx.pipCount=pip; if rule():
     L=moves.eval; append ActionUseDie(idx,i,sitesFrom[cont]+i) to every m
     if rd && temp==-1: append ActionSetTemp(pip)
     elif rd: append ActionSetTemp(-1)
     elif temp != -1: for dice in handDice: if (temp-1) < numFaces: for loc: append ActionUpdateDice(loc, temp-1)
     out += L
if combined:
   len==2 and both !=0: pip=d0+d1; if rule: L; append UseDie(0,site0), UseDie(1,site0+1)
   len==3: if all !=0: sum of 3, append UseDie 0,1,2; then pairs (0,1),(0,2),(1,2) with both !=0, append UseDie i, j (site0+i)
restore pipCount; attach then
```
Zero pips are not skipped in the single-die loop (rule decides). Combined moves do no temp handling.

### 7.3 forEach Direction (O/foreach/direction/ForEachDirection.java:118-229)
from=(from).loc; dirs Adjacent; range min=max=1; between.if, to.if optional; applied = to.apply.effect (**its own `if` is ignored**, ForEachDirection.java:112) ?? moves.
```
from<=-1 or >=size: empty
comp = component at ctx.from (context's from, NOT `from`; crashes if -1). An empty site has the empty piece components[0], never null
newDir: if ctx.to != -1: for dir in supportedDirections: if a step(ctx.from,dir) reaches ctx.to: newDir=dir (last wins)
dirs = convert(type, elem(from), comp, newDir)
for d, radial, i in 1..len-1 while i<=max: to
    if between.if && min>1 && i<min: ctx.between=to; if false break; ctx.between=orig
    ctx.to=to
    if to.if==null||to.if(): if i>=min: for m in applied.eval(ctx): out.push(m)
    else break
restore; attach then
```
ctx.from is not set to `from` during evaluation. movesLudeme/mover not set.

### 7.4 Others
- **Site(region, generator, noMoveYet?)**: for s in region ascending: ctx.to=s, ctx.site=s; out+=generator.eval. If out empty and noMoveYet: **return noMoveYet.eval immediately** (to/site left at last value; own then not attached). Else attach then, restore to, site.
- **Value(values array | min..=max)**: ctx.value=v; out+=generator.eval (array order); attach then; restore value.
- **Player(moves)**: ctx.player = 1..=n. **Player(array, moves)**: each pid in order, skipping <0 or > players().size() (n+1 allowed). Then-attach loop is bounded by the child ludeme's (empty) internal list, so **then is not attached**. Restore player.
- **Team**: for tid in 1..=n: members = pids in team tid; if non-empty: ctx.team=members; out+=generator. then; restore.
- **Level(type, at, stackDirection=FromTop, moves)**: size=sizeStack(at); for level in size-1 down to 0 (or 0.. FromBottom): ctx.level=level; out+=eval. then. Restores to/site but **not level**.
- **Group(type, directions=Adjacent, if?, moves)** (O/foreach/group/ForEachGroup.java:87-202):
```
seeds = if==null ? owned.sites(mover) : concat owned.sites(p) for p 0..=players().size(); keep < #elements(type)
checked=[]
for from in seeds: if from∈checked continue
   ctx.from=ctx.to=from; g=[]; if (cond==null ? who(from)==mover : cond()): g=[from]
   if g: BFS in list order over dirs: to∉g: ctx.to=to; if (cond==null? who(to)==mover : cond()) g.push
         ctx.region=Region(g); L=moves.eval; for m in L: out.push(m); checked += g
restore to,from,region; attach then
```
(cond sees ctx.from = group seed; during moves.eval ctx.to is the last tested site.)

## 8. Requirement wrappers

### 8.1 Do(prior, next?, ifAfterwards?) (E/requirement/Do.java)
```
result=[]
if next != null:
   nc=TempContext(ctx)
   pre=[]; for m in prior.eval(ctx): pre.push(m.apply(nc,false))   // all applied sequentially; flattened incl. consequents
   result = next.eval(nc)
   // prepend
   ins=0; for p in pre: for m in result: m.actions.insertAll(ins, p.actions); ins = p.actions.len   // NOT cumulative
   if result empty && game.hasHandDice: pass=forced pass; for p in pre: pass.actions.insertAll(0,p.actions)  (order reversed); result=[pass]
if ifAfterwards != null:
   check = next==null ? prior.eval(ctx) : result
   kept = autoSucceeds ? all : [m for m in check if passes(m)]
   attach Do.then; return kept
attach then; return result
```
With neither next nor ifAfterwards the result is empty. `passes(m)`: nc=TempContext(ctx); m.apply(nc,true); if nc.mover==nc.next: nc.next=nc.prev; return ifAfterwards(nc). (No repetition test here.)
**autoSucceeds** = `ifAfterwards.autoSucceeds()`: false by default; `Not.autoSucceeds = child.autoFails` (Not.java:160-168); autoFails is the thread-local "already evaluating" flag of `is Threatened` (:360) and `no Moves` (:169). Only a DIRECT `not` passes it on (no and/or override). So `(do X ifAfterwards:(not (is Threatened ..)))` keeps ALL moves while an outer threat test is running (09-value-functions.md has the flag's set/reset). Omitting this gives wrong check/pin results.

### 8.2 Priority(lists)
First child whose eval is non-empty: attach Priority.then, set movesLudeme=child, return it; else empty. canMove = any child canMove (not just the first non-empty).

### 8.3 While(cond, moves)
nc=TempContext; while cond(nc): for m in moves.eval(nc): m.apply(nc,false); out.push(m) (original move objects, with their thens). >10000 iterations: error. attach then.

### 8.4 AvoidStoredState(moves)
Keep m where stateHash after m.apply(TempContext,true) != state.storedState. movesLudeme=this. No then.

### 8.5 Max Moves(withValue=false, moves) (E/requirement/max/moves/MaxMoves.java)
```
L=moves.eval; for m: nc=Temp; applied[i]=game.apply(nc,m)     // full apply incl. end rules
   v = withValue ? sum over Remove actions r of m.getActionsWithConsequences(ctx) of value(r.to, r.levelTo, r.toType) in ctx : 1
   count[i]=rec(nc, v)
rec(c, n): if c.prev != c.mover || over: return n
           return max over game.moves(c) of rec(apply, n + (withValue ? captured value (value(to,type) in c) : 1)), 0 if none
keep applied[i] with count[i]==max (order preserved); movesLudeme = result list
```
**Returned moves are the applied (flattened, then-less) versions**, so consequents are baked into the actions. Max's own then is lost.

### 8.6 Max Captures(withValue, moves)
n = number of actions of type Remove in m.getActionsWithConsequences(ctx) (or sum of value(action.to) in ctx). Keep original moves with n==max (0 allowed, so all kept when no captures). Own then not attached (loop bound is the inner ludeme's empty internal list), so it is lost.

### 8.7 Max Distance(track?, owner?, moves) (E/requirement/max/distance/MaxDistance.java:67-190)
Track: who=owner?Id:-1; first track with (trackName==null || (who==-1 && name==trackName) || (who!=-1 && owner==who && name contains trackName)); none -> returns **the rule object `moves` itself** (:91-92), whose own list is empty at first. Game.moves then adds the forced pass to that list, where it stays: later turns, and later plays of the same Game, find it there as a legal move, so the player no longer counts as stalemated [ran]. Computes per-move distances (recursive search over continuations) and a filtered list, **then discards it and returns a second fresh `moves.eval(ctx)` unfiltered** (lines 126-132). Behaviourally: a pass-through (double evaluation; the recursion applies moves on TempContexts only). Its then is lost.

### 8.8 FirstMoveOnTrack(track?, owner?, moves)
Same track choice, and the same mistake without a track; for elems with site>=0 in order: ctx.site=site; L=moves.eval; first non-empty L is the result (else empty). restore site. then not attached; movesLudeme=this.

## 9. Random(Moves)
- Weighted: probs eval'd, normalised by sum; r=rng.nextDouble(); i=0; loop: r-=p[i]; if r<=0 break; i++; return moves[i].eval. Floats are widened to double before summing; if rounding leaves r>0 after the last entry, i==len and Java crashes, as it does for a zero sum (Random.java:99-121).
- `(random moves num:n)`: L=eval; k=clamp(n,0,|L|); k times: add L[rng.nextInt(|L|)]. **Duplicates possible** (the "already chosen" list is never filled, E/Random.java:129-138): the same Move object may then occur twice (0.4).

## 10. Randomness / context notes
- TempContext copies state (copy-on-write) and trial, but uses the shared global RNG (Context.java:260-264). `getMoveWithConsequences` restores the real RNG state into it first, so it affects the shared RNG not the game's.
- Sow capture, Seq, While, Do, Max*, AvoidStoredState evaluate on TempContext; any dice/random inside is not drawn from the game's RNG.
- That holds for `next` of (do ... next:...) too (Do.java:90): a (sites Random ...) after (do (roll) ...) draws from `Context.sharedRNG`, one generator for the whole program (Context.java, copy constructor). No seed of the game repeats it, so the random games leave it out.

## 11. Not determined here
- Order of `trajectories.steps/radials`, `supportedDirections`, `distinctInDirection` (topology).
- Action apply semantics (ActionMove variants, ActionRemove with levels, delayed remove).
- Component generator wiring, meta-rules Pin/NoStackOn/Automove/Gravity, end rules.
- Directions conversion: absolute lists are returned as given (in order). Relative: facing = newFacing ?? component.dirn ?? N, rotated FR `rotation` times; for each relative direction in order append its mapped directions (no dedupe); SameDirection/OppositeDirection = first supported direction whose radial from lastFrom (resp. lastTo) hits lastTo (resp. lastFrom). The per-ludeme cache is keyed by the rotated FACING only (Directions.java:480-490), so its first answer for a facing is reused whatever the element or graph type; off when bySite, SameDirection or OppositeDirection is used.
