# 07 - Moves and Actions (pinned Ludii 8ba67089)

Paths relative to the checkout. `C/` = `Core/src/`. Behaviour below is what the Java does, including apparent bugs.

Constants (`Common/src/main/Constants.java`): `UNDEFINED = -1`, `OFF = -1`, `NOBODY = 0`, `NO_PIECE = 0`, `DEFAULT_STATE = DEFAULT_ROTATION = DEFAULT_VALUE = 0`, `GROUND_LEVEL = 0`, `LUDEME_VERSION = "1.3.14"`. `SiteType` = `Cell | Vertex | Edge`.

`ContainerState.setSite(state, site, who, what, count, stateVal, rotation, value, type)`: every arg equal to -1 means "leave unchanged" (`C/other/state/container/ContainerFlatState.java:547-594`). count<0 other than -1 clamps to 0. Flat containers without a count/state/rotation/value array throw if asked to store count>1 / non-zero. Flat `remove(site)` returns the old `what` and zeroes who, what, count, state, rotation, value (`:740-747`); it does **not** touch hidden flags. Flat `remove(site, level)` = `remove(site)`.
Boardless `playable` (`:600-650`): the empty<->occupied updates run only when the `value` arg is -1; a separate branch (`what==0 && was occupied`) recomputes site + neighbours whatever `value` is. So `remove` updates it, but an ActionAdd carrying an explicit value does not mark its neighbours playable. Details in 05-state.

**Order of `owned` lists is observable** (generators iterate them). All `owned.add/remove` below use the implementation picked by the game (`OwnedFactory`; 05-state section 6): flat-cell/flat-vertex/single-comp lists: add = push, remove = first match then **swap-remove** (last entry moves into the hole). CellOnly (cells + stacking) and Full (everything else): remove = delete all matches, order kept. The remove **with a level** also decrements the level of every entry (all players, all components) at that site above it (`CellOnlyOwned.java:212-244`); `removeNoUpdate` does not. Checked by running: Tic-Tac-Toe add 0,1,2,3, remove 0 -> [3,1,2]; then move 1->5 -> [3,2,5].

## 1. Move (`C/other/move/Move.java`)

`Move extends BaseAction implements Action` (moves can nest inside moves).

| field | default | notes |
|---|---|---|
| `from`, `to` | **0** (Java int default) unless a ctor sets them | "non-decision" from/to |
| `between: list<int>` | empty | |
| `state` | -1 | |
| `oriented` | true | |
| `edge` | -1 | |
| `mover` | 0 | |
| `levelMin`, `levelMax` | 0, 0 | set only by stacking generators |
| `actions: list<Action>` | - | |
| `then: list<Moves>` | empty | consequent generators (lazy) |
| `movesLudeme` | null | generating ludeme (concepts only) |

### Constructors (what they set)
| ctor | from / to | between | other |
|---|---|---|---|
| `Move(List<Action>)` | 0 / 0 | empty | keeps the list by reference |
| `Move(Action a)` (a is not a Move) | a.from()/a.to() | empty | |
| `Move(Action a, Action b)` | a.from()/a.to() | empty | actions [a,b] |
| `Move(Move other)` | copied | copied | copies actions (shallow), mover. **Drops** then, state, oriented, edge, levelMin/Max, movesLudeme |
| `Move(Action a, FastArrayList<Move> list)` | a.from()/a.to() (a Move -> first decision action's, else -1) | copy of list[0].between | actions [a, ...list] |
| `Move(FastArrayList<Move> list, Action b)` | actions[0].from()/to() | copy of list[0].between | [...list, b]; panics on empty list |
| `Move(FastArrayList<Move> list)` | actions[0].from()/to() if non-empty | list[0].between | **only the first decision element stays decision**; later decision elements get `setDecision(false)` (mutates them) |

`Game.createPassMove(player, forced)` (`C/game/Game.java:2441`): `ActionPass(forced)`, decision=true, `Move(a)` so from=to=-1, mover=player.
`Pass` ludeme (`.../effect/Pass.java`): `ActionPass(false)`, decision if ludeme is a decision, move from=to=OFF, mover=state.mover.
Start-rule placements (`C/game/rules/start/Start.java:95-124`): `a.apply(ctx)`; `trial.addMove(Move(a))`; `trial.addInitPlacement()` -> mover 0, from=to=a.to(). Never go through Move.apply, no consequents. Rules that record actions without a site (SetTeam, SetScore, ...) give from=to=-1, printed `[Move:mover=0,actions=[AddPlayerToTeam:...]]`.

### Accessors delegate to the FIRST DECISION action
| accessor | value if no decision action |
|---|---|
| `from()`, `to()` | -1 |
| `levelFrom()`, `levelTo()`, `state()`, `rotation()`, `who()` | 0 |
| `what()` | 0 |
| `count()` | 1 |
| `actionType()`, `hidden()` | null |
| `isStacking()` | false |
| `playerSelected()` | -1 |
| `fromType()/toType()` | first action with non-null type, else Cell |

Because ActionMove* variants do not override `what()`/`who()`, `move.what()` and `who()` are 0 for piece movements.

`from()/to()` (decision action) differ from `fromNonDecision()/toNonDecision()` (the fields).

`isDecision()` / `isForced()` = any action. `setDecision(d)` sets every action. `withDecision` is a no-op returning self.
`isPass()` (same pattern for isForfeit, isSwap, isVote, isPropose, isOtherMove):
```
found=false
for a in actions:
    if a.isDecision && !a.isPass: return false
    else found |= a.isPass
return found
```
So a move with no decision action containing a pass is a pass; a non-decision pass mixed with a decision non-pass is not.
`isAlwaysGUILegal` = some decision action is always legal (only ActionReset returns true). `containsNextInstance` = any action.

`fromAfterSubsequents()/toAfterSubsequents()/levelFrom.../levelTo...`: scan actions from the last backwards while `from()/to() == -1`, return that action's from/to (or levelFrom/levelTo); returns OFF (-1) if every action is -1; empty list -> -1.

`matchesUserMove(a,la,ta,b,lb,tb)`: `fromNonDecision==a && levelFrom()==la && fromType()==ta && toNonDecision==b && levelTo()==lb && toType()==tb`.

### equals
```
actions == other.actions (element-wise Action.equals)
&& then list equals   (Moves have identity equality)
&& if oriented || other.oriented: from,to,levelMax,levelMin,state equal
   else: (from==o.from || from==o.to) && (to==o.from || to==o.to) && levelMin, levelMax, state equal
```
mover, edge, between are NOT compared.

## 2. Move.apply (`Move.java:494-599`)

```
fn apply(ctx, store) -> Move:
  ret = []
  for a in actions:                       // in order
      r = a.apply(ctx, false)
      if r is Move: ret.extend(r.actions) // nested moves are flattened (and their `then` ran inside)
      else ret.push(r)                    // same object as `a`
  if store: trial.addMove(self)           // BEFORE consequents: "last move" seen by `then` is this move
  for c in then:                          // in order
      post = c.eval(ctx).moves()          // generated on the state left by all previous steps
      for m in post:                      // generated once per `c`, then applied sequentially
          r = m.apply(ctx, false)         // recursive: m's own `then` runs right after m
          flatten r into ret
  if store && game.hasSequenceCapture() && !ret.any(is ActionSetNextPlayer):
      sites = state.sitesToRemove()       // ordered list with duplicates
      if game.isStacking():
          n[site] = multiplicity of site in sites        // array sized = #board elements of defaultSite
          for site ascending, n[site]>0:
              k = min(n[site], cs0.sizeStack(site, defaultSite))
              for level = k-1 down to 0:                 // removes the BOTTOM-numbered levels, highest first
                  rm = ActionRemove(defaultSite, site, level, applied=true)
                  rm.apply(ctx); ret.insert(0, rm)       // prepended
      else:
          for site in sites (list order):
              rm = ActionRemove(defaultSite, site, -1, true)
              if !ret.contains(rm):                      // equality: decision=false, to, type
                  rm.apply(ctx); ret.insert(0, rm)       // prepended, so final order is reversed
      state.reInitCapturedPiece()         // clears sitesToRemove (only here)
  out = Move(ret)   // then copy from, between, to, state, oriented, edge, mover, levelMin, levelMax from self
  if store: trial.replaceLastMove(out)
  return out        // out.then is empty
```
Quirks:
- If the move contains `SetNextPlayer` (move again), sequence-capture sites are kept and accumulate for a later move.
- `store=false` (inner moves): no trial change, no sequence-capture flush.
- `SequenceCapture` game flag is set by the `Remove` effect with a `when` argument (`.../effect/Remove.java:178`) and by `SitesToClear`. Deferred removals are `ActionRemoveNonApplied` (only records `to`). `sitesToRemove` exists only if the flag is set (`C/other/state/State.java:473`).
- Actions are shared objects between the legal move and the applied move, and some mutate themselves in apply (null `type` -> default site; `ActionAdd.level` set on stacking games; `alreadyApplied` undo caches).

### getMoveWithConsequences(ctx) / getActionsWithConsequences (`:453-477`)
`c = TempContext(ctx)` (copy-on-write state, copy of trial); copy RNG state from ctx.rng into c.rng (c.rng is the process-wide `Context.sharedRNG`, see section 11); `return c.game.apply(c, self, skipEndRules=true)` (`.actions` for the second). Includes consequents and sequence-capture removals; does not advance the real RNG; runs no end rules/turn change. It DOES run `storeCurrentData`, reset `isDecided`, stalemate fix for pass, `rebootPending`.

### Game.apply (`C/game/Game.java:2964-3260`) - frame around Move.apply
```
context.storeCurrentData()                  // undo snapshot
if state.isDecided != -1: state.isDecided = -1
mover = state.mover
if move.isPass && !state.isStalemated(mover): computeStalemated(ctx)
state.rebootPending()                       // un-hash and clear pending values
ret = move.apply(ctx, true)
if skipEndRules: return ret
if trial.numMoves > game.numStartingAction:
    if ctx.active(): phase(currentPhase(state.mover)).end?.eval
    if !trial.over: rules.end?.eval
    if ctx.active() && checkMaxTurns:       // draw by limit
        winner=0
        if players>1:
            score = (numActive+1)/2.0 + numWinners      // Context.java:660
            for p in 1..: if ranking[p]==0: ranking[p]=score
                          else if ranking[p]==1.0: winner=p
        else ranking[1]=0.0
        setAllInactive()
        endType = TurnLimit if numTurn >= maxTurnLimit*players
                  else MoveLimit if numMoves-numInitPlacement >= maxMoveLimit else NaturalEnd
        status = (winner, endType)
    if !ctx.active(): state.prev = mover
    else if phases: for pid 1..N: for np in phase(currentPhase(pid)).nextPhase:
                      who = np.who.eval; if who==N+1 || who==pid:
                         v = np.eval; if v != -1: setPhase(pid,v); break
    state.incrCounter()
// repetition history (hashes) - note state.mover still the player who moved, prev still old prev
if NoRepeatPositionalInGame && state.mover != state.prev: previousStates.push(stateHash)
else if hasCycleDetection: previousStates.push(stateHash)
if NoRepeatPositionalInTurn: if mover==prev push stateHash to withinTurn else {clear; push}
if NoRepeatSituationalInGame && mover!=prev: previousStates.push(fullHash)
if NoRepeatSituationalInTurn: (same pattern with fullHash)
if ctx.active():
    if requiresVisited: if state.mover != state.next: reInitVisited
                        else visit(ret.fromNonDecision), visit(ret.toNonDecision)
    state.prev = mover; state.mover = state.next
    if prev==mover_new && !ret.isSwap: numTurnSamePlayer++ else reset
    next = mover % N + 1; while !active(next): next = next%N+1 (wrap); state.next = next
    state.numConsecutivePasses = ret.isPass ? +1 : 0
if hasHandDice: sumDice[i] = Σ over hand i sites of component[what].faces[state]
trial.saveState(state); trial.addRNGState(rng); trial.clearLegalMoves()
if ctx is not TempContext && !trial.over && game.isStochasticGame: game.moves(ctx)   // consumes RNG!
```
`Game.start` ends with the same `if !over && stochastic: moves(ctx)` (`:2821`). Replay must reproduce these extra generations exactly. Start order (`:2697-2777`): reset; remaining dominoes (ids 1..n); place dice "Die{i}" for i in 1..numLocs; for each deck, for i in 0..nbCards: `j = rng.nextInt(remaining.size)`, place "Card{index}" of the removed element; start rules; meta rules; starting positions; dice sums/currentDice; repetition hashes.

### Legal move list: stalemate and pass (`Game.moves :2832`, `Trial.setLegalMoves`)
- Cached if non-empty; empty BaseMoves if over.
- Alternating: phase.play.moves.eval, then Swap, Pin, NoStackOn meta rules, then per move Automove, Gravity.
- `setLegalMoves`: filter `!NoRepeat || !NoSuicide` using **swap-remove** (`removeSwap(i--)`: last element moves into slot i and is re-tested), so order changes. Then if `!trial.over`, alternating and empty, append `createPassMove(mover, forced=true)` (`Trial.java:292-321`). Finally `auxilTrialData.updateNewLegalMoves` (section 9).
- Then `if ctx.active(): stalemated[mover] = legal.isEmpty()` - evaluated AFTER the forced pass was appended, so in alternating games it is **false** here. It becomes true only when the pass is applied: `applyInternal` calls `computeStalemated` (because `!isStalemated`), which uses `phase.play.moves.canMove(ctx)` (first move satisfying NoRepeat && NoSuicide; many ludemes override the iterator).
- `computeStalemated` (`:3300`): alternating & active: found=true if swap meta rule and `trial.moveNumber == numPlayers-1`, else canMove; set flag = !found. Simultaneous: calls `game.moves`.
- Simultaneous: for p in 1..N: eval phase(p) moves, keep those with mover==p; if none and active(p) add forced pass for p. Afterwards moves with empty `then` get the list-level `legalMoves.then` (which is null for a BaseMoves(null), so nothing).
- Simulation games: one move = copy of moves[0] with all other moves' actions appended.

### Simultaneous combined move (`SimultaneousMove.java:575-625`, also the integrity test)
For p in 1..N with a chosen move: `sub = Move(m.actions)` (from=to=0, mover 0); for c in m.then: if c.applyAfterAllMoves -> combined.then, else sub.then. `combined = Move(subs)` (from=to=0), mover = N+1. Apply once.

## 3. Moves / Then / MoveUtilities
- `Moves`: `moves: FastArrayList<Move>` (initial cap 10), optional `then: Then`, `isDecision=false`, `applyAfterAllMoves=false`; abstract `eval(ctx)->Moves`; `canMoveTo(ctx,t)` = any generated move with `toNonDecision==t`; `canMove` = any generated satisfying NoRepeat && NoSuicide. `BaseMoves(then).eval` returns self.
- `Then(moves, applyAfterAllMoves=false)` just holds a generator and sets its flag. Attached to each generated move by pushing the *Moves generator* into `move.then`.
- `MoveUtilities.setGeneratedMovesData(list, ludeme [,mover])`: for each: if ludeme.then: `m.then.push(then.moves)`; set movesLudeme; optionally mover.
- `chainRuleCrossProduct(ctx, out, next, cur, prepend)`: next==null -> push cur if non-null. Else gen=next.eval (always evaluated); cur==null -> push all gen; else push cur only (gen ignored; Java asserts it is empty).
- `chainRuleWithAction(ctx, next, cur, prepend, decision)`:
  - next==null or gen empty -> cur.
  - gen.len>1: if !decision: for each m: from/to(non-decision)=m.actions[0].from()/to(); m.setDecision(false). Return prepend ? `Move(gen, cur)` : `Move(cur, gen)` (nested moves; each nested move keeps and runs its own `then`).
  - gen.len==1: m=gen[0]; if !decision setDecision(false); cur==null -> m; else prepend ? `Move(m,cur)` : `Move(cur,m)`. (from/to come from the first argument's decision from()/to().)
- `MoveSequence`: append-only list with a parent chain (a sequence that has become a parent is never appended to; `add` returns a new child). `size`, `getMove(i)`, `lastMove()`, `lastMove(pid)` (by mover) walk the chain. `replaceLastMove/removeLastMove` act only on the local segment. Semantically a Vec<Move>.
- `trial.moveNumber = numMoves - numInitialPlacement`. `lastTurnMover(p)` = mover of latest move with mover != p, else -1. `numTurns` = count of mover changes starting from mover 0.

## 4. Actions: common

`BaseAction` defaults: decision=false; from=to=-1; levelFrom=levelTo=0; fromType=toType=Cell; what=0; state=0; rotation=0; value=0; count=**0**; who=0; isForced=false; playerSelected=-1; all is* flags false. `toString() = toTrialFormat(null)`.

Text rules (all actions): `[Name:k=v,k=v]`, no spaces/escaping. `decision=true` is appended last and only when true. "typed" below means: `if type != null { "type=T,to=N" } else { "to=N" }` (with a null context the `||` clause is irrelevant; with a context, a null type prints `type=null`). Actions that resolve null type to the default site mutate themselves in apply, so applied actions print the type and unapplied ones may not. Booleans print `true/false`.

`isOtherMove()==true`: Propose, Vote, Swap, Bet, SetPot, SetNextPlayer, SetTrumpSuit.

## 5. ActionMove family (piece movement; printed as `[Move:...]`)

`ActionMove.construct(typeFrom, from, levelFrom, typeTo, to, levelTo, state, rotation, value, onStacking)`:
onStacking -> **Stacking**; else levelFrom>=0&&levelTo>=0 -> **FromTo**; levelFrom>=0 -> **LevelFrom**; levelTo>=0 -> **LevelTo**; else **TopPiece**. `ActionMove` itself only constructs.

Format (order): `[Move:` `typeFrom=T,from=F` [`,levelFrom=L` (LevelFrom, FromTo always; Stacking if != -1)] `,typeTo=T,to=D` [`,levelTo=L` (LevelTo, FromTo always; Stacking if != -1)] [`,state=` if !=-1][`,rotation=` if !=-1][`,value=` if !=-1][`,stack=true` Stacking only][`,decision=true`]`]`. (typeFrom/typeTo omitted if null.)

Equality: same variant class AND decision, from, to, typeFrom, typeTo, state, rotation, value, plus levelFrom (LevelFrom, FromTo, Stacking), levelTo (LevelTo, FromTo, Stacking).
Getters: from/to/types/state/rotation/value raw (may be -1); levelFrom/levelTo = stored level or 0 (Stacking maps -1->0); count()=1; isStacking only true for Stacking variant; actionType=Move.

Container ids: `cid = type==Cell ? containerId[site] : 0`. `requiresStack = currentInstanceContext.game.isStacking()`; `isStacking()` = Stacking flag || hasCard || board.largeStack (`Game.java:946`). `requiresCount()` = !stacking && (any hand container || Count flag) (`:893`).

### 5.1 Non-stacking branch (TopPiece, LevelFrom, LevelTo, FromTo share it)
Pre-read (before mutation): `curState = what(from)==0 ? -1 : state(from)`, `curRot = rotation(from)`, `curVal = value(from)`. LevelFrom/FromTo read these three with `(from, levelFrom)`; TopPiece/LevelTo without level. levels are otherwise ignored here.
TopPiece only: first, if `what=what(from)!=0` and component is a large piece -> 5.6 instead.
```
if what(from)==0 && count(from)==0: return
what=what(from); count=count(from)
if count==1: cs_from.remove(from); if what!=0: owned.remove(owner(what), what, from, typeFrom)
else: setSite(from, count=count-1, value = lineOfPlay?1:-1)
// local state on destination (written before the piece)
s = (state!=-1) ? state : curState;      if s!=-1: setSite(to, state=s)
r = (rotation!=-1) ? rotation : curRot;  if r!=-1: setSite(to, rotation=r)
v = (value!=-1) ? value : curVal;        if v!=-1: setSite(to, value = lineOfPlay?1:v)
who = what<1 ? 0 : owner(what)
if what(to)!=0 && (!requiresCount || what(to)!=what): owned.remove(owner(what(to)), what(to), to)   // replacement capture
vs = lineOfPlay?1:-1
if what(to)==what && count(to)>0: setSite(to, count = requiresCount? count(to)+1 : 1, value=vs)
else: setSite(to, who, what, count=1, value=vs)     // state/rotation/value written above survive
if what!=0 && count(to)==1: owned.add(owner(what), what, to)
updateTrackIndices(what)
if hiddenInfo: for pid 1..N:
    copy 7 flags (hidden, what, who, count, rotation, state, value) from (from, level 0) to (to, level 0)   // read after removal
    if what(from)==0: clear the 7 flags at from
if to is empty afterwards: throw RuntimeException
```
`from==to` is not special-cased here (piece is removed and re-added; the value/state come from the pre-read). If value==-1 and curVal is 0, value 0 is still written (curVal is never -1 in practice).

### 5.2 updateTrackIndices (all single-piece variants)
If what!=0 and `onTrackIndices != null`, for each board track:
```
idxs = locToIndex(t, from)
for i in idxs: if whats(t,what,i) > 0:
      remove(t,what,1,i)
      n = locToIndexFrom(t,to,i); if n nonempty add(t,what,1,n[0])
      else m = locToIndex(t,to); if m nonempty add(t,what,1,m[0])
      break
if idxs empty: m=locToIndex(t,to); if m nonempty add(t,what,1,m[0])
```

### 5.3 Stacking-game branch of the single-piece variants
All: `if from==to: return` (nothing at all happens). No hidden-info or large-piece handling; only `owned` and track indices besides the stacks. `addToEmpty(from)` if from stack becomes empty; `removeFromEmpty(to)` if to stack non-empty. `who = what<1?0:owner(what)`.

| variant | what / removal | insertion at destination | owned |
|---|---|---|---|
| TopPiece | what=top; remove top | if !hasCard: `addItemGeneric(to, what, who)` (**state/rotation/value args ignored and source state lost**; those three chunks keep what the slot holds: 0, or a stale value after an earlier remove-with-level, 05-state section 4) | if what!=0: add(to, level=size(to)-1); remove(from, level=size(from) after removal) |
| LevelFrom | what=at levelFrom; st/rot/val = arg if !=-1 else source level's; remove(levelFrom) | `addItemGeneric(to, what, who, st, rot, val)` always (no hasCard guard) | add(to, size(to)-1); remove(from, levelFrom) |
| LevelTo | what=top; remove top | if !hasCard: `insert(to, levelTo, what, who, state, rotation, value)` with raw args (may be -1) | add(to, size(to)-1) (**top, not levelTo**); remove(from, size(from)) |
| FromTo | what=at levelFrom; remove(levelFrom) | first: for i = size(to)-1 down to levelTo: `owned.remove(who(to,i), what(to,i), to, i)` **with the level decrement**, then `owned.add(.., to, i+1)` (**not a clean shift**, see below). Then `insertCell(to, levelTo, what, who, state, rotation, value)` raw, -1 stored as 0 (no hasCard guard), `owned.add(owner(what), what, to, levelTo)` | if what!=0 && owner!=0: remove(from, levelFrom) |

(FromTo calls components[what].owner() unguarded in the middle: what=0 would crash.)
FromTo quirk (`ActionMoveLevelFromLevelTo.java`, stacking branch; reproduced by running on Lasca): each `remove(level i)` decrements the entries the loop has just put above i, so owned levels go wrong when more than one piece is shifted. Own stack [0,1,2] at `to`, levelTo=0 -> entries become 0/1, 0/1, 0/1 plus the new piece at 0, while the real stack is 4 high. ActionInsert uses `removeNoUpdate` and gives the correct 3,2,1 + 0 (entries re-appended top first). Reproduce both.
No variant except FromTo guards an **empty source**: TopPiece from an empty site pushes a what=0 item on `to` (size 1, `to` no longer empty, owned unchanged; checked by running).

### 5.4 Stacking variant (whole stack; `ActionMoveStacking`)
```
if from==to: return
n = size(from)
for l in 0..size(from):
    if levelTo==-1: addItemGeneric(to, what_l, who_l, state_l, rot_l, val_l)
    else: insert(to, levelTo, what_l, who_l, state, rotation, value)   // each at same levelTo => order REVERSED; action's (not piece's) state/rot/val
for l in 0..size(from): if what_l!=0 && owner!=0: owned.remove(owner, what_l, from)   // no level
removeStack(from); addToEmpty(from); removeFromEmpty(to)
for l in size(to)-n .. size(to)-1 (skip l<0): if what!=0 && owner!=0: owned.add(owner, what, to, l)
```
No track index update. (Note the loop bound re-reads size(from); if from and to were the same container-site it'd differ, excluded by the early return.)

### 5.5 ActionMoveN (`[Move:typeFrom=..,from=..,typeTo=..,to=..,count=N[,decision=true]]`)
`cid = containerId[from]` / `[to]` regardless of type. what=what(from), who=owner or 0.
```
if count(from)-n <= 0: remove(from) else setSite(from, count=count(from)-n)
if count(to)==0: setSite(to, who, what, count=n)
elif what(to)==what: if count(to)+n <= game.maxCount(): setSite(to, count=count(to)+n)   // else pieces vanish
// different piece at to: pieces vanish
if what!=0 && who!=0: if count(from)==0: owned.remove(who,what,from); owned.add(who,what,to)   // added every time, even if already there
tracks: as 5.2 but remove/add amounts are n (entering from off-track adds only 1)
```
equals: count, decision, from, to, typeFrom, typeTo. count()=n. No state/rotation/value/hidden. `owned` is written with typeFrom and typeTo as the action names them, even for a hand, where every other list says Cell. In a stacking hand `setSite` with a type other than Cell does nothing (ContainerStateStacks.java:506), while `remove` ignores the type.
`maxCount` = stacking?1 : dominoes? components.length (counts the null slot 0) : max(max component.maxCount, Σ start rule count*howManyPlace, equipment.totalDefaultSites) (`Game.java:1100-1122`).

### 5.6 Large pieces (dominoes, tiles; TopPiece.applyLargePiece)
Same as 5.1 with these differences: no early large check; if count==1 after removing+owned.remove, for every `loc` in `piece.locs(ctx, from, curState, topology)`: addToEmpty(loc, Cell), setCount(loc,0); if domino and containerId[from]==0, set value of locs[0..4] = piece.value, locs[4..8] = value2. (This source loop runs only if count(from)==1 && what!=0; count(from)>1 leaves the source footprint alone.) `piece` is assigned again at the owned.add step (what!=0 && count(to)==1), so the destination loop runs either way (`ActionMoveTopPiece.java:1327-1414`), unless pieces stay behind and the piece joins others of its kind: then there is no owned.add, `piece` stays null and the move is an ordinary one. After placing at `to` and owned.add: `locs = piece.locs(ctx, to, state /*the action arg, may be -1*/, topology)`; for each: removeFromEmpty, setCount(loc, lineOfPlay ? piece.index : 1). If lineOfPlay && containerId[to]==0: locs[0..4] value=value, [4..8]=value2; then `setPlayable(i,false)` for all i < containers[0].numSites; then for each i ascending with what(i)!=0: `l = largePiece.locs(ctx, i, state(i))` (uses the MOVED piece's shape), `lineOfPlay(l0,l1, dir(0,st), double=false,left=true)`, `lineOfPlay(l7,l6, dir(2,st), false,false)`, and if that component is double: `lineOfPlay(l2,l5,dir(1,st),true,true)`, `lineOfPlay(l3,l4,dir(3,st),true,true)`. Then tracks and hidden as 5.1.

`dir(side, state)` for state 0..3: side0: W,N,E,S; side1: N,E,S,W; side2: E,S,W,N; side3: S,W,N,E (else null).
`lineOfPlayDominoes(s1,s2,dirn,double,leftOrient)` (`BaseAction.java:214-340`), Cell radials in direction dirn, first radial each (steps[0] = origin):
```
if both radials exist, len>2 each, and steps[1] of both empty:
  for i in 1..min(len1,len2, 5):
     if cell1[i] and cell2[i] empty:
        setPlayable both true
        if !double && i<3:
           L = dirn.left().left(), R = dirn.right().right()
           (a,b) = leftOrient ? (L from c1, R from c2) : (R from c1, L from c2)
           mark steps[1] of each such radial playable if exists and empty    // origin is c1/c2, not cell[i]
     else return
```

## 6. Remove
`ActionRemove.construct(type, to, level, applied)`: !applied -> NonApplied(type,to) (level dropped); level!=-1 -> Level; else TopPiece.
| variant | format | equals |
|---|---|---|
| TopPiece | `[Remove:` typed `[,decision=true]]` | decision,to,type |
| Level | `[Remove:` typed `,level=L[,decision=true]]` | decision,to,type (**not level**) |
| NonApplied | `[Remove:` typed `,applied=false[,decision=true]]` | decision,to (**not type**) |

from()=to()=site. levelFrom/To: Level->level, others 0. actionType=Remove.
apply (TopPiece/Level): resolve null type; `cid = to >= containerId.len ? 0 : containerId[to]` (type ignored); `piece = cs.remove(to[,level])`. Stacking game: if piece>0: owned.remove(owner,piece,to, level, type) where TopPiece uses level = new stack size; if size==0 addToEmpty. Non-stacking: owned.remove(owner,piece,to,type) (whole site cleared incl. count). Then if piece>0 and onTrackIndices: for each track, for i in locToIndex(t,to): remove(t,piece,1,i) - unconditional, so a count can go **negative**; lookups test `!= 0` or `> 0` as written in 05-state section 7. (`onTrackIndices` is non-null only if the game has a track AND the InternalLoopInTrack flag, `State.java:495`; every track step in this file is skipped otherwise.)
NonApplied apply: `state.addSitesToRemove(to)`.

## 7. Add, Insert, Copy, Promote, Select, SubStackMove

### ActionAdd(type,to,what,count,state,rotation,value,onStacking)
Fields also `level=-1` (settable via setLevelFrom/To).
Format: `[Add:` typed [`,level=` if !=-1] `,what=W` [`,count=` if >1] [`,state=`][`,rotation=`][`,value=` if !=-1] [`,stack=true`][`,decision=true`]`]`.
Parse defaults: count=1, level/state/rotation/value=-1.
equals: count,decision,to,onStack,state,rotation,value,what,type (not level).
Getters: from=to=site; level or 0; what; state/rotation/value map -1->0; count; isStacking=onStack. who()=0.
```
if to<0: return
type ??= default; if to >= board.elements(type).len: type = Cell
cid = type==Cell ? containerId[to] : 0;  who = what<1?0:owner
if game.isStacking():            // applyStack
    level = sizeStack(to)        // stored in the action itself: printed, and what (last LevelTo) tells in the consequences
    if state|rotation|value != -1: addItemGeneric(to, what, who, each -1 -> 0)  else addItemGeneric(to,what,who)
    removeFromEmpty(to); if what!=0: owned.add(owner,what,to,size-1)
    updateTracks
// then ALWAYS, also after stacking add:
if what(to)==0:
    setSite(to, who, what, count, state, rotation, value = dominoes?1:value)
    if what!=0: owned.add(owner,what,to); if domino: remainingDominoes.remove(piece.index)
    large piece && to < containers[0].numSites: for loc in locs(to,state): removeFromEmpty, setCount(loc,1);
        if domino: values of locs 0..4=value, 4..8=value2, and setPlayable(loc,false)
else:
    setSite(to, count = requiresCount ? oldCount+count : 1, state, rotation, value)   // who/what unchanged
updateTracks        // i.e. TWICE for stacking games
```
updateTracks: each track with locToIndex(t,to) non-empty: add(t, what, count, idx[0]).
Stacking + what!=0 therefore takes the else branch (setSite with count=1; no second owned.add).

### ActionInsert(type,to,level,what,state)
Format `[Insert:` typed `,level=L,what=W[,state=][,decision=true]]`. equals: decision,to,level,state,what,type. from=to=site; levelFrom=levelTo=level. actionType=Insert.
apply: resolve type (as Add). `size=sizeStack(to)`. If level==size: insert(to,level,what,who,state,-1,-1); removeFromEmpty; if what!=0 owned.add(owner,what,to,newSize-1). Else: for l=size-1 down to level: owned.removeNoUpdate(who(to,l),what(to,l),to,l); owned.add(.., l+1). insert; owned.add(owner(what), what, to, level) (no removeFromEmpty, unguarded what). Tracks: add(t,what,1,idx[0]) if to on track.

### ActionCopy(typeFrom,from,levelFrom,typeTo,to,levelTo,state,rotation,value,onStacking)
Format `[Copy:typeFrom=..,from=..[,levelFrom=],typeTo=..,to=..[,levelTo=][,state=][,rotation=][,value=][,stack=true][,decision=true]]`. equals: all of these + decision. levels getters -1->0; count 1; isStacking=onStacking; actionType=Copy.
```
originalCount = count(from)
ActionMove.construct(same args).apply(ctx)     // a full move (section 5)
if !stacking:
    setSite(from, who(to), what(to), originalCount, state(to), rotation(to), value(to)); owned.add(who(to), what(to), from)
else:
    what,who = top at to; size = sizeStack(to)
    if levelFrom==-1 || size==levelFrom:     // compares the DESTINATION size with levelFrom
        addItemGeneric(from, what, who); owned.add(who,what,from,size(from)-1)
    else insert(from, levelFrom, what, who, state, rotation, value); owned.add(who,what,from,levelFrom)
```
(from's empty-set membership is not updated here.)

### ActionPromote(type,to,what) [+level from parse/setter]
Format `[Promote:` typed [`,level=`] `,what=W[,decision=true]]`. equals: decision,level,to,what,type. what()=new piece; from=to=site; count 1.
apply: type ??= default; cid by type; `old = level==-1 ? what(to) : what(to,level)`.
- Non-stacking: if old!=0 and owner!=0 owned.remove. remove(to). `who = old<1 ? 0 : owner(new)` (**depends on old**). setSite(to, who, new, count=1) -> state, rotation, value all reset to 0, count 1. if new!=0 && owner!=0 owned.add.
- Stacking: previousOwner=owner(old), 0 for no piece (components[0] is an empty piece); remove(to) top or remove(to,level) (Cell overload whatever the type); size=sizeStack; if size==0 addToEmptyCell. if size!=0 && previousOwner!=0: owned.remove(.., level==-1?size:level). `addItemGeneric(to,new,who)` - **always pushed on top**, even when level given; removeFromEmptyCell; owned.add at (level==-1? size : level) if the new owner != 0. **If the promoted piece stood alone (size==0 after removal) its old owned entry is never removed**: a stale (oldOwner, old, to, 0) entry stays beside the new one (checked by running on Lasca).
- Neither branch updates track indices or hidden flags.

### ActionSelect(typeFrom,from,levelFrom,typeTo,to,levelTo) - apply does nothing
`typeTo = typeTo ?? typeFrom`. Format `[Select:typeFrom=..,from=..[,levelFrom=]` then only if to!=-1: `[,typeTo=],to=..[,levelTo=]` then `[,decision=true]]`. Parse: missing from/to = -1; missing typeTo = typeFrom. to() returns **from when to==-1**. levels -1->0. equals: decision,from,to,typeFrom,typeTo (**not levels**).

### ActionSubStackMove(typeFrom,from,typeTo,to,numLevel)
Format `[StackMove:typeFrom=..,from=..,typeTo=..,to=..,numLevel=N[,decision=true]]`. equals: numLevel,decision,from,to,types. levelFrom/levelTo: whatever FromTo set, raw, so -1 when the stack is lower than N (every other single-piece action turns -1 into 0). actionType=StackMove. isStacking() = false (BaseAction).
apply: cid=containerId[site]. if what(from)==0 || size(from)<N: nothing. Pop N times from top (record what,who,state,rotation,value; owned.remove(who,what,from,topLevel)); addToEmpty(from) if empty; push back onto `to` in original bottom-to-top order; owned.add at each new level; removeFromEmpty(to) if it was empty. from==to is allowed. No tracks.

## 8. State/meta actions
"alreadyApplied/previous*" fields exist only for undo. All formats end with `[,decision=true]`. Keys listed in print order.

| Name (format tag) | fields/format | apply | equals (in addition to class) | getters / notes |
|---|---|---|---|---|
| Pass | `[Pass:` [`decision=true`][`,forced=true`]`]` | nothing | decision, forced | isPass, isForced=forced. Forced non-decision prints `[Pass:,forced=true]`; plain `[Pass:]` |
| Forfeit | `[Forfeit:player=Role[,decision=true]]` | evaluates End(if true -> result(role, Loss)) | **player only** | isForfeit; parse forces decision=true |
| NextInstance | `[NextInstance:[decision=true]]` | nothing | decision | containsNextInstance |
| Note | `[Note:message=M,to=P]` | state.addNote(trial.moveNumber, P, M) | decision,message,player | who=P |
| Propose | `[Propose:proposition=S,propositionInt=I]` | state.propositions.push(I) | decision,both | isPropose, isOtherMove |
| Vote | `[Vote:vote=S,voteInt=I]` | see below | decision,both | isVote, isOtherMove |
| SetValueOfPlayer | `player=P,value=V` | state.setValueForPlayer | decision,player,value | (value() stays 0) |
| Swap | `player1=a,player2=b` | state.swapPlayerOrder(a,b): swap the two entries (searched in playerOrder[1..]; index 0 if not found) | decision,a,b | isSwap |
| SetScore | `player=P,score=S[,add=true]` | score = add? score+S : S (via state so hash updates) | decision,score,player (**not add**) | who=P |
| SetCounter | `counter=C` | state.counter=C (Game.apply then does incrCounter) | decision,counter | |
| SetNextPlayer | `player=P` | state.next=P | decision,player | who=what=playerSelected=P, isOtherMove |
| SetPending | `[SetPending:` [`value=V` if !=-1][`,decision=true`]`]` | state.setPending(V); **V==-1 is stored as 1** (`State.java:1551`); pending is a set, but the hash is XORed even if V is already in it | decision,value | value() stays 0 |
| SetPot | `pot=V` | state.pot=V | decision,pot | count=pot, isOtherMove |
| SetAmount | `player=P,amount=A` | state.setAmount: ignored unless 0 < P < amount.length (`State.java:1334`) | decision,both | who=P |
| Bet | `player=P,bet=B` | state.setAmount(P,B) (same guard) | decision,both | who=P, count=B, isOtherMove |
| SetTemp | `temp=T` | state.temp=T | decision,temp | |
| SetVar | `name=N,value=V` | state.setValue(N,V) | decision,value,name | |
| RememberValue | `name=N,value=V` (N null prints `null`) | N null: rememberingValues.add(V); else map[N] (create).add(V) | decision,value; name only if both non-null | actionType Remember |
| ForgetValue | `name=N,value=V` | N null: rememberingValues.remove(V); else list.remove(V), drop map key if empty | same | actionType Forget |
| StoreStateInContext | `[StoreStateInContext:[decision=true]]` | state.storeCurrentState(state) | **always equal** | actionType StoreState |
| Trigger | `event=E,player=P` | state.triggers(P,true) | decision,player,event | who=what=P |
| AddPlayerToTeam | `team=T,player=P` | state.setPlayerToTeam(P,T) | team,player (no decision) | |
| SetTrumpSuit | `trumpSuit=S` | state.trumpSuit=S | decision,suit | what=S, isOtherMove |
| SetDiceAllEqual | `value=true|false` | state.diceAllEqual=v; for hand i: sumDice[i]=Σ currentDice[i][*] | decision,value | |
| SetStateAndUpdateDice (class ActionUpdateDice) | `site=S,state=N` | if N<0 nothing. cid=containerId[S]; setSite(S,state=N,Cell). if container is dice: h = index of hand with that container; currentDice[h][S-sitesFrom[cid]] = component[whatCell(S)].faces[N] | decision,site,state | from=to=site, state=N, **who()=N** |
| UseDie | `indexHandDice=h,indexDie=d,site=s` | state.updateCurrentDice(0, d, h) (value 0 = used) | all + decision | from=to=site |
| SetState | typed [`,level=`] `,state=N` | see below | to,level,state,type (**no decision**) | state=N, levels -1->0 |
| SetValue | typed [`,level=`] `,value=V` | see below | to,level,value,type (**no decision**) | value=V |
| SetCount | typed `,what=W,count=N` | see below | decision,to,count,type (**not what**) | from=to, what, count |
| SetRotation | typed `,rotation=R` | type??=default; cid = to>=containerId.len?0:containerId[to]; setSite(rotation=R) | decision,to,rotation,type | rotation=state()=**who()**=R |
| SetCost | typed `,cost=C` | topology element(type,to).cost = C (mutates the board) | decision,to,cost,type | |
| SetPhase | typed `,phase=P` | topology element.phase = P | decision,to,phase (**not type**) | |
| SetHidden, SetHiddenWhat/Who/State/Count/Rotation/Value | `[SetHiddenX:` typed [`,level=` if !=-1] `,who=P,value=bool]` | cs[containerId[to]].setHiddenX(state,P,to,level,type,bool) | decision,to,value,who,type | **parse default level = 0**; level getters -1->0; who() stays 0 |
| Set (puzzle) | `[Set:type=T,var=S,value=V]` (null type prints `[Set:varS,...` - bug, no `=`) | puzzle cs = state of containerId[0]; setVert/Edge/Cell(S,V) | var,value,type (**no decision**) | what=V, count 1, actionType SetValuePuzzle |
| Toggle | typed with `var=` `,value=V` | toggleVerts/Edges/Cells(var,V) | decision,var,value,type | count 1 |
| Reset | typed with `var=` `,max=M` | resetVariable(type,var,M) | decision,var,max,type | count 1, isAlwaysGUILegal |

Vote apply: votes.push(I); if votes.len == numPlayers: pick the value with the greatest multiplicity, ties -> the one appearing first; if count > numPlayers/2 (integer division) then state.isDecided = that; then clear propositions and votes (both, whether or not decided).

SetState apply: type??=default; cid = type==Cell?containerId[to]:0. Stacking game and level!=-1: only if level<sizeStack: read what,who,rotation,value; remove(to,level); insert(to,level,what,who,newState,rotation,value). Otherwise: guard `cid==0 ? to < containers[0].topology.elements(type).len : (to - sitesFrom[cid]) < containers[cid].topology.elements(type).len`, then setSite(state=N).
SetValue apply: if to<0 nothing; type??=default; cid = to>=containerId.len?0:containerId[to]. Stacking with level: if level<size: remove(to,level) (3-arg overload, Cell) then insert(.., value=V). Else setSite(value=V) (no range guard). (V=-1 means unchanged.) The type is often not Cell for a hand: ContainerGraphState then sets the cell all the same, but ContainerStateStacks and its Large version ignore setSite for any type but Cell.
SetCount apply: type??=default; if to>=board.elements(type).len: type=Cell; cid = type==Cell?containerId[to]:0. **First** if what!=0 && count(to)==0 && count>0: owned.add(owner(what),what,to). If count>0: setSite(what=W, count=N) (who NOT set). Else: p = remove(to); if p>0: owned.remove; remove from track indices (1 per index).

ActionType enum values: Add, Pass, NextInstance, Noop, Forfeit, Note, Propose, Vote, SetValueOfPlayer, SetTrumpSuit, UseDie, SetDiceAllEqual, SetStateAndUpdateDice, SetCost, SetPhase, SetVisible, SetMasked, SetInvisible, Remove, Select, Insert, Promote, AddPlayerToTeam, Bet, SetPot, SetAmount, SetCount, Move, MoveN, StackMove, Copy, SetHidden(+Count/Rotation/State/Value/What/Who), SetCounter, SetNextPlayer, SetPending, Swap, Reset, SetValuePuzzle, Toggle, Forget, Remember, SetRotation, SetValue, SetState, SetScore, SetTemp, SetVar, StoreState, Trigger.

## 9. Text format of moves and parsing

### Move.toTrialFormat (`Move.java:1469-1520`)
`[Move:mover=M` [`,from=` if !=-1] [`,to=` if !=-1] [`,state=` if !=-1] [`,oriented=false`] [`,edge=` if !=-1] [`,levelMin=a,levelMax=b` **only if BOTH != 0**] `,actions=` actions joined by `,` `]`.
So levelMin=0,levelMax=3 is not printed and parses back as 0,0. With a context argument, `actions` are replaced by getActionsWithConsequences; trial saving passes null. from/to 0 is printed. Nested Move actions print as nested `[Move:...actions=...]`.

### extractData(s, key) (`Action.java:276-311`)
```
i = s.indexOf(key+"=") ; <0 -> ""          // plain substring, case sensitive
b = s[i..]; j = b.indexOf(",") ; if j<0: j = b.indexOf("]"); if j<0: ""
return b[b.indexOf("=")+1 .. j]
```
(Keys do not collide thanks to casing: from/levelFrom, to/typeTo/levelTo, level/numLevel, vote/voteInt.) Values containing `,` are truncated (Note message, names). The `,` search is preferred over `]`. (Unused special cases exist for keys masked/invisible.)

### Move parser (`Move(String)`)
Header = substring before "actions=": from,to,state,edge default -1; oriented true; mover required; levelMin/Max default 0. Body after first ",actions=": repeatedly take the bracket-balanced prefix (count `[`/`]`; stop if unbalanced), dispatch, then skip 1 char (comma). Dispatch order:
`[Move:` containing `actions=` -> nested Move; `[Add:`; `[Insert:`; `[SetStateAndUpdateDice:`; `[Move:` containing `count=` -> MoveN; other `[Move:` -> ActionMove.construct(string); then by tag for all others (`[Remove:` -> ActionRemove.construct with applied default true, level default -1). Unknown -> printed warning, skipped.
ActionMove parse: from,to required; levelFrom/To, state, rotation, value default -1; stack default false; types default null; decision false. **Variant is chosen from stack/levelFrom/levelTo presence.**
Other parse defaults: all optional numeric -> -1 (except Add count=1, Hidden level=0); booleans false.
`name=null` parses to the **string "null"**, not null. It still compares equal (name ignored if one side is null), but applying a parsed action would write to a map key "null". Apply generated moves, not parsed ones.

### Trial text file (`Trial.convertTrialToString` / `saveTrialToTextFile`, `C/other/trial/Trial.java:745-900`)
```
game=<path or name>
START GAME OPTIONS
<option lines, e.g. Board Size/5x5>
END GAME OPTIONS
RNG internal state=b0,b1,...,b7            // signed Java bytes -128..127
Move=[Move:...]                            // all moves incl. initial placements
LEGAL MOVES LIST SIZE = n                  // optional, one per decision
NEW LEGAL MOVES LIST / <[Move..] lines> / END LEGAL MOVES LIST   // optional
numInitialPlacementMoves=k
winner=w                                   // only if over
endtype=NaturalEnd|MoveLimit|TurnLimit|...
rankings=0.0,1.0,2.0                       // N+1 doubles, Java Double.toString
SANDBOX=false
LUDII_VERSION=1.3.x
```
Corpus `Player/res/random_trials` (scanned): 2558 `.txt` + 19 `*Sol.trl` (puzzle solutions, same text format). Of the `.txt`, 1052 use CRLF (strip `\r`) and 392 lack `numInitialPlacementMoves` (default 0). No file has `NEW LEGAL MOVES LIST`. endtype: NaturalEnd 2279, TurnLimit 253, MoveLimit 24; 2 (Kriegsspiel) have no winner/endtype. Moves appear with `mover,from,to`, `mover` only, `levelMin,levelMax`, `oriented,edge` and `state` headers; typeless actions such as `[Remove:to=34,applied=false]` occur.
Sizes: one per move number, moves - initial moves = #sizes in every file with a count except the 12 match files below. If the legal list is computed again at the same move number (a Next/stalemate end rule does this) the last size is **replaced**: `if len == numMoves-numInit+1: pop; if len == numMoves-numInit: push` (`AuxilTrialData.java:209-222`).

**Match games** (Bul, Mughrabieh, Grand Trictrac, Tavli, Julbahar, Mahbouseh; 2 files each; all six replay in Java):
- The file says `numInitialPlacementMoves=0` although 32 or 40 placement moves lead the list (`Match.java:371` leaves the setter commented out). Use the first instance's own trial count.
- Those moves are in **reverse** order: `Match.start` appends `sub[size-1-i]` (`:368`), e.g. Tavli starts with to=25 level=1, then to=25 level=0. `Match.apply` appends the same way (`:139`); this shows only if one apply adds more than one sub move.
- `advanceInstance` starts the next instance (consuming the same RNG) but does **not** append its placements to the match trial (`Context.java:1482-1556`), so after `[Move:..[NextInstance:..]]` the next line is an ordinary move.
- Each instance's sizes are concatenated, plus one size of 1 for the NextInstance move (`MatchModel.java:268-276`).

Loader (`Manager/src/manager/utils/game_logs/MatchRecord.java`): line 1 = "game=" (stripped); skip until a line starting `RNG internal state=` (stops also at NEW LEGAL.../winner=/rankings=, then error -> null); parse bytes; `Move=` lines consecutively; then collect `LEGAL MOVES LIST SIZE = ` lines until NEW LEGAL/winner/rankings/numInitialPlacementMoves; then legal lists; then, in this exact order, optional `numInitialPlacementMoves=`, `winner=`, `endtype=`, `rankings=`. status set only if winner present (> -99). Options are NOT applied by the loader.

## 10. Matching recorded moves

### Model.movesEqual (`C/other/model/Model.java:387-425`)
```
if m1.from()!=m2.from() || m1.to()!=m2.to(): false      // decision from/to
if m1.then empty && m2.then empty && m1.actions == m2.actions: true
return consequences(m1) == consequences(m2)             // list of Action.equals
```
`Game.getMatchingLegalMove` returns the first legal move that matches.

### TestTrialsIntegrity (`Player/test/travis/integrity/TestTrialsIntegrity.java`)
- Walks `Common/res/lud` except plex, wip, wishlist, WishlistDLP, test, reconstruction, puzzle/deduction, bad, bad_playout; skips simulation games; picks ONE random trial file per game.
- Restore RNG state from the file into the context, `game.start`.
- numInit = `context.currentInstanceContext().trial().numInitialPlacementMoves()` throughout (for a match: the **current sub-trial's** count, never the file's), while `trial` below is the match-wide trial.
- Moves [0, numInit): `loaded[i].equals(generated trial move i)` (full Move.equals: actions, from, to, levels, state).
- Loop while moveIdx < loaded.len: while moveIdx < trial.numMoves (auto-added moves): compare `consequences(loaded)` with `consequences(trial move)`; moveIdx++. Then: trial must not be over; `legal = game.moves`; `legal.len == sizes[moveIdx - numInit]`; `L = consequences(loaded)`.
  - Alternating: first legal move with `consequences(move) == L` (no from/to check; mover not compared); fallback: loaded is pass and legal empty. **Apply the matched legal move.**
  - Simultaneous: group legal by mover p=1..N; enumerate all tuples in lexicographic order (player 1 index is the most significant/outer loop); build the combined move as in section 2; if consequences == L, matched. Then **apply the loaded move** itself. (A player with no moves yields zero tuples, i.e. failure.)
- End: winner equal and `ranking[]` arrays exactly equal; if generated trial not over, loaded must not be over. (These use Java `assert`.)

Matching thus depends on exact Action equality: decision flags, forced flag on Pass, state/rotation/value presence (-1 vs explicit), action order, and prepended sequence-capture removes. It ignores the fields marked "not" in the tables. Note loaded sequence-capture moves re-run the flush when re-applied: the non-stacking path dedups with contains(); the stacking path has no dedup.

## 11. RNG: SplitMix64 (Apache commons-rng, `Common/lib/Trove4j_ApacheCommonsRNG.jar`; verified by javap and by running)
State: one u64. `next()`:
```
state = state + 0x9E3779B97F4A7C15 (wrapping)
z = state
z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9
z = (z ^ (z >>> 27)) * 0x94D049BB133111EB
return z ^ (z >>> 31)
```
- `nextLong()` = next().
- `nextInt()` = `(z >>> 32) as i32 ^ (z as i32)` (hi XOR lo, not just the high half).
- `nextInt(n)` (n<=0 throws):
  - power of two (`n & -n == n`): `((n as i64 * ((nextInt() as u32 >> 1) as i64)) >> 31) as i32`
  - else loop: `bits = nextInt() >>> 1; v = bits % n; while bits - v + (n-1) overflows i32 negative (retry); return v`.
  - n==1 still consumes one draw.
- `nextInt(n)`, `nextInt()` and `nextDouble()` were compared with this formula for 200,000 mixed n: identical.
- `nextDouble()` = `f64::from_bits(0x3ff0000000000000 | (z >> 12)) - 1.0`.
- `nextBoolean()` = top bit of one `next()` (`z >>> 63 != 0`); one draw per call, no caching.
- Saved state: 8 bytes **little-endian** (byte0 = low 8 bits); restore requires exactly 8. Trial file prints them as signed bytes.
- Default construction seeds randomly; subgames of a match share one instance.
- **Context copies do not get their own RNG**: `Context(other)` and `TempContext` use one static `Context.sharedRNG`, randomly seeded, by reference (`Context.java:60,260-264`), sub-contexts included. Only `copyWithSeed` (`:247`) makes a new instance with the source's state. `getMoveWithConsequences` restores the real state **into sharedRNG** (`Move.java:471-472`), so (a) temp contexts nested inside it (Do, While, Seq, Satisfy, ...) advance the same stream as the copy they came from, whereas in the real apply they draw from sharedRNG and leave the game's RNG alone; (b) sharedRNG then keeps that state for later temp contexts. Model it as a second RNG owned by the session.

Test vectors (state bytes `1,0,0,0,0,0,0,0`): first nextLong = `0x910a2dec89025cc1`. Fresh restore: nextInt() = 403206445; then nextInt(6) x8 = 3,4,5,2,3,4,1,3; nextInt(8) x4 = 5,3,4,1; then nextDouble = 0.5300789975015889; state bytes now = `39,-55,18,-10,36,-88,8,-89`; one nextInt(1) = 0 moves them to `60,69,93,117,-34,33,64,69`.

## 12. Not covered
- Undo (`Action.undo`, `UndoData`): (no Repeat) and (automove) try moves on the live context and undo them, and each action's undo leaves its own traces (05-state.md); `Move.undo` restores snapshot fields and re-runs `game.moves` for stochastic games.
- ContainerState stack operations (`insert`, `insertCell`, `addItemGeneric`, `remove(level)`), Owned, OnTrackIndices and State internals/hashing belong to the state notes.
- Meta rules (Swap, Pin, NoStackOn, Automove, Gravity, NoRepeat, NoSuicide) and end-rule evaluation belong to their own notes.
