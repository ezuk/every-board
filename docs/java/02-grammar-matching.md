# Ludii 1.3.14 (8ba67089): symbol resolution and constructor matching

Paths are relative to the Java checkout. `L/` = `Language/src/`, `G/` = `Core/src/game/`, `MD/` = `Core/src/metadata/`.
"Observed" means run against the reference jar on JDK 25.

## 1. Pipeline

`Compiler.compile` -> `compileActual` (L/compiler/Compiler.java:124):

1. `Parser.expandAndParse`; report error -> `CompilerErrorWithMessageException`.
2. `game = compileTask(description.expanded(), "game", "game.Game")`.
3. `game.setDescription`, `game.create()` (an Error such as StackOverflow -> `CreationErrorWithMessageException`).
4. If `description.metadata()` is non-null and non-empty: `compileTask(metadata, "metadata", "metadata.Metadata")`, else `new Metadata()`.
5. `game.setMetadata`, `game.setOptions(selectedOptionStrings)`.

`compileTask(str, symbolName, className, report)` (Compiler.java:455):

```
tokenTree = new Token(str)
if tokenTree.type() == null: symbolName == "game" ? throw CantDecompose : return null   // :511
root = (ArgClass) Arg.createFromToken(grammar, tokenTree)       // non-class root: ClassCastException
if !root.matchSymbols(..): throw CompilerErrorWithMessage("Failed to match symbols when compiling.")
result = root.compile(Class.forName(className))
if result == null: throw NullGameException
```

- The root symbol's name is never checked against "game"; only assignability to `className` matters.
- "Could not compile X" report warnings do not affect the result.
- `compileObject(str, symbolName, className, report)` just calls `compileTask`.

`Arg.createFromToken` (L/compiler/Arg.java:84): Terminal token -> `ArgTerminal(symbolName, label)`; Class -> `ArgClass` with child args in order; Array -> `ArgArray`; anything else -> null.
A label is the `name:` prefix (`parameterName`).

Compilation has two phases: `matchSymbols` (attach candidate symbols to every node, whole tree) then `compile(expectedType)` (top-down, backtracking).

## 2. Grammar: the symbol table (L/grammar/Grammar.java)

### 2.1 Creation order (`createSymbols`, :354; the list order is significant)

1. Primitives `int`, `boolean`, `float`.
2. Predefined: `java.lang.Integer` (token `int`), `java.lang.Boolean` (`boolean`), `java.lang.Float` (`float`), `java.lang.String` (`string`); symbol names `Integer`, `Boolean`, `Float`, `String`.
3. Application constants (:114, added at :400).
4. `findSymbolsFromClasses("game.Game")`, then `("metadata.Metadata")` (:416-417): every class in packages `game` and `metadata`, recursively; names containing `$` and `package-info` skipped.
5. `checkHiddenClasses` (:838), abstract check, `handleEnums` (:881: appends enum type symbols and one symbol per constant, for enum classes and public inner enums via `getClasses()`, after all classes), return-type overrides (adds an `int[]` nesting symbol).

### 2.2 Application constants

| Token (exact, case-sensitive) | Value |
|---|---|
| `Off` | -1 |
| `End` | -2 |
| `Undefined` | -1 |
| `Infinity` | 1000000000 |

(Values: Common/src/main/Constants.java:83-92.) `LUDEME_VERSION` = "1.3.14".

### 2.3 Class enumeration order

`ClassEnumerator`: from a jar, jar entry order filtered by package prefix; from a directory, `File.list()` order, recursive.
In the reference jar the resulting class order equals plain case-sensitive lexicographic order of the path (verified): `game/Game` before `game/equipment/...`; uppercase sorts before lowercase.
A port should use that order. As section 6 shows, class order does not change any outcome.

Totals (dump of the built grammar): 870 Constant, 328 Ludeme, 4 Predefined, 7 Primitive, 351 Structural, 297 SubLudeme, 48 SuperLudeme.
Ludeme type has no effect on matching except `Constant`, which `ArgClass` skips and `ArgTerminal` requires. Only the per-value enum symbols are `Constant`; the enum **class** symbols end up `Structural` (235) or `Ludeme` (1), so `ArgClass` does get an Instance for them, but an enum has no `construct` and no usable constructor and always fails. Application constants end up `Primitive` (class `int`); classes whose LHS is unused in descriptions are `Structural`.

### 2.4 Symbol names, tokens, aliases

- `Symbol` name = last dotted segment of the class path, after stripping `[]` (nesting count) and turning `$` into `.` (Common/src/main/grammar/Symbol.java). Enum constant symbols are named by their `toString()`.
- Token = the name with the first letter lower-cased, unless the class has `@Alias(alias=X)`, then `X` (after its last `.`). Disambiguation between same-named symbols only changes the grammar label, never matching.
- `symbolsByName` (`createSymbolMap`, :558): name -> list of symbols, in `symbols` list order.

`symbolListFromClassName(Name)` (:634):

```
if symbolsByName[Name] exists: return it
for s in symbols (in order): if s.token() == Name: return symbolsByName[s.name()]
return null
```

The query is always upper-cased on its first letter, so the fallback effectively only finds non-letter aliases.

Complete alias list (all are `@Alias`; no enum constant has one):

| Alias | Class name | Packages with that name |
|---|---|---|
| `=` `>=` `>` `<=` `<` `!=` | Equals Ge Gt Le Lt NotEqual | booleans.math |
| `+` | Add | dim.math, floats.math, ints.math |
| `/` `*` `^` `-` | Div Mul Pow Sub | dim.math, floats.math, ints.math |
| `%` | Mod | ints.math |
| `dim` | BaseDimFunction | dim |

Quirk: the alias resolves to the **name**, so `+` yields every class called `Add` (including `graph.operators.Add` and the moves effect `Add`). The aliased class is also reachable by its class name (`(add 1 2)`).

Quirk (observed): `String`, `Integer`, `Boolean`, `Float` are in the name map, so JDK constructors are tried when the expected type is assignable: `(string "a")` -> "a", `(string)` -> "", `(integer 5)` and `(integer "5")` -> 5, `(boolean True)` and `(boolean "true")` -> true, `(float 1)` -> 1.0. No game or define file uses this.

### 2.5 Enum constants

Constant symbol `token()` = the constant's `toString()`. Across the enums reachable for one parameter type there are no duplicate constants (the only duplicates are inside `metadata.graphics.GraphicsItem`, which does not matter). The same word can be a constant of several enums (e.g. `Cell`, `Edge` in both `SiteType` and `SitesIndexType`); the expected parameter type selects.

## 3. matchSymbols

### 3.1 ArgClass (L/compiler/ArgClass.java:78)

```
if symbol's first char is an uppercase letter: throw BadKeywordException("Class names should be lowercase")
for child in args: child.matchSymbols()          // return value ignored
list = grammar.symbolListFromClassName(upperCaseInitial(symbolName))
if list == null: throw BadKeywordException
instances = [ Instance(s) for s in list if s.ludemeType != Constant ]   // may be empty
return true
```

### 3.2 ArgTerminal (L/compiler/ArgTerminal.java:49)

```
Name = upperCaseInitial(text)
syms = grammar.symbolsByName(Name)                       // NO alias lookup
if syms == null or text is an application constant (exact case):
    if len>=2 and starts and ends with '"':   [String]   // ALL '"' characters removed
    else if Integer.parseInt(text) ok or app constant:  [IntConstant, DimConstant, Integer, int]
    else if equalsIgnoreCase "true"/"false":             [BooleanConstant, Boolean, boolean]
    // independent `if`, appended after the above:
    if Float.parseFloat(text) ok or parseInt ok:         + [FloatConstant, Float, float]   // :205
else:
    for s in syms where s is Constant: for every enum constant c of s's class with c.toString()==s.token(): add c
return instances non-empty                               // parent ignores a false
```

Quirks:

- Integer literals also match float parameters (after the int forms).
- `Float.parseFloat` accepts `NaN`, `Infinity`, `1f`, `1d`, hex floats. `Infinity` therefore gets the four int instances and then the float ones (float value infinity).
- `Off`, `End`, `Undefined`, `Infinity` spelled exactly like that are **always** integers. So enum constants `CountSiteType.Off`, `TrackStepType.Off`/`End` cannot be written capitalised. Lower-case `off`/`end` are not application constants and resolve to the enum constants. Lower-case `infinity` matches nothing. Observed: `(sites Off)` -> NullGameException.
- A lower-case first letter works for any enum constant (`mover` -> `Mover`), since the lookup upper-cases it. The rest is case-sensitive.
- `true`/`TRUE`/`True` are booleans.
- An unknown word yields no instances and simply fails to compile later; it is not an error at this stage.

`ArgTerminal.compile(expected)`: return the object of the first instance (in the order above) whose class (`int`, `Integer`, `IntConstant`, ...; the enum class for constants) is assignable to `expected`; else null. No widening beyond Java assignability (`Integer` is not assignable to `int` here only because an `int` instance also exists). The same object instance is reused across backtracking.

### 3.3 ArgArray (L/compiler/ArgArray.java)

```
matchSymbols: match all elements (false if any fails; ignored by the parent)
compile(expected):
    T = expected.getComponentType(); if T == null: return null   // never matches a non-array param
    a = Array.newInstance(T, n)
    for i: o = elem[i].compile(T); if o == null: return null
    CompilerException rethrown; other Exception -> UnknownArrayErrorException (propagates, aborts compile)
    then casts to Object[] (:152): primitive arrays would throw ClassCastException
          (unreachable: int[] parameters exist only on hidden classes or hidden executables)
```

`{}` matches every array type, including 2-D. Nested arrays recurse.

## 4. ArgClass.compile(expectedType) (ArgClass.java:171): the core algorithm

**Read this first: within one class, the LAST successful executable wins, not the first.** The `break` after a successful invocation leaves only the combo loop (:610-617), not the loop over executables; the only check that stops is after that loop (:621, between the `construct` pass and the constructor pass).

```
if expected.getName() contains "[L": return null            // a class never fills an array param
for inst in instances (symbol list order):
    cls = inst.symbol.cls
    if !expected.isAssignableFrom(cls): continue            // the CLASS, not construct()'s return type
    if cls is annotated @Hide: continue                     // not inherited
    object = null                                           // per class
    for pass in [construct, constructors]:                  // :255
        execs = pass == construct ? cls.getDeclaredMethods() filtered (static && name=="construct")
                                  : cls.getDeclaredConstructors()          // any visibility  (:262-276)
        for exec in execs (reflection order, section 7):    // :278
            if exec is @Hide: continue
            n = exec parameter count
            if n < args.size: continue
            if n == 0:                                      // :316-346
                try object = invoke(exec)                   // exception leaves object unchanged
                if object != null: break the EXEC loop      // also breaks if this invoke threw but
                                                            // an earlier exec had succeeded
                // else fall into the general path (invokes it again)
            name[a]     = @Name ? paramName with first letter lower-cased : none
            optional[a] = @Opt or @Or or @Or2
                          (java.util.List param -> ListNotSupportedException; no reachable exec has one)
            numOptional = count of annotations among @Opt,@Or,@Or2      // @Opt @Or counts 2 (162 params);
                                                            // only weakens the pre-check, never the outcome
            if args.size < n - numOptional: continue
            for combo in argCombos(args, n):
                if a null sits in a non-optional slot: continue
                for slot in 0..n:
                    arg = combo[slot]; if arg is null: objects[slot] = null; continue
                    if name[slot] exists and arg.parameterName != name[slot]: fail combo   // case-sensitive
                    if arg.parameterName exists and name[slot] != arg.parameterName: fail combo
                    objects[slot] = arg.compile(paramType[slot]); if null: fail combo
                try object = construct ? exec.invoke(null, objects) : exec.newInstance(objects)   // :573-575
                catch Exception: (object keeps its previous value)
                if object != null: break the COMBO loop only                                     // :610
        if object != null: break                            // :621, pass loop
    if object != null: return object                        // first CLASS with a success wins
if symbolName == "game" or "match": throw BadSyntaxException (:651-656)
return null
```

Consequences of the shared `object` variable:

- While `object` is null an exec tries combos until one succeeds.
- Once an earlier exec has succeeded, each later exec gets only its **first fully-matching combo**: success replaces the object; an exception keeps the old object and stops that exec; a `construct` returning null **erases** the object (and combos continue).
- Later execs still compile their children (side effects; an escaping exception there aborts).
- Each success also appends to the `Call` tree (several entries possible).

`argCombos(args, n)` (:669): all ways to place the args, **in their original order**, into n slots with nulls between.

```
rec(slot, used):
    if slot == n: if used == args.size: emit; return
    if used < args.size: current[slot] = args[used]; rec(slot+1, used+1)   // place first
    current[slot] = null; rec(slot+1, used)                                // then skip
```

So combos come out leftmost-placement first. (`used <= args.size` guard only; incomplete ones are not emitted.)

Labels: 12 parameter names are written with a capital only to dodge a Java name clash or keyword (`By Cells Component Container Edges Else From If Of Player To Vertices`) and are lower-cased to form the label. In these executables two slots therefore carry the **same** label, and the type decides after leftmost placement: `to` in Is, Set (moves), Note, Results, Sites; `from` in Results, Sites; `by` in Sites, Take; `of` in Take; `player` in Note; `component`, `container` in Sites; `cells`, `edges` in graph Add and Remove; `vertices` in graph Remove.

### 4.1 What makes a candidate fail (and what escapes)

Silently rejected (next combo / exec / class):

- not assignable; class or exec `@Hide`; too many or too few args;
- null in a mandatory slot; label mismatch either way; a child compiles to null;
- **any** exception from invocation, including `InvocationTargetException` wrapping any Throwable thrown in the body (IAE, NPE, AIOOBE, compiler exceptions such as `LimitPlayerException`, even Errors), `IllegalArgumentException` for an argument of the wrong runtime type (a construct() result that does not fit the parent's slot would fail in the parent's invoke; this never happens: the 10 classes whose construct() is declared wider than a slot type, `Rule` for `StartRule` and `Moves` for `NonDecision`, return only subclasses of the slot type), and `IllegalAccessException` for private executables (so a private `construct`/ctor never succeeds, e.g. the super-ludeme's `private Sites()`);
- construct() returning null.

Not caught here (propagate and abort): `BadKeywordException` (thrown in matchSymbols), `ListNotSupportedException`, `UnknownArrayErrorException`, `CompilerException` / `ClassCastException` raised while compiling a child outside `invoke`.

No memoisation: children are recompiled for every combo, so constructor side effects repeat.

Consequence: a constructor check that throws is part of overload resolution. Another overload or a different slot assignment can then supply the result.

`Call` (Common/src/main/grammar/Call.java) only records the compiled tree (Null/Class/Array/Terminal) and `Instance` holds (symbol, object, constant); neither affects matching.

## 5. Annotations (L/annotations/, Common annotations package)

All runtime-retained: `Alias{alias}`, `Hide`, `Name`, `Opt`, `Or`, `Or2`, `And`, `And2`, `Anon`. The compiler uses the first six; `And`, `And2`, `Anon` only affect grammar documentation.
The compiler does **not** enforce "exactly one of @Or": each `@Or` is just optional; the constructor body checks (section 8). Parameter names come from `-parameters` compilation.

`@Hide` on classes: 364 classes (metadata.ai included), mostly the targets of super-ludemes (the `Is*`/`No*`/`All*` booleans, `Count*`/`Size*`/`Value*`/`Sites*` subclasses, `Set*`/`ForEach*` moves, graph basis subclasses such as `RectangleOnSquare`, `CustomOnX`, `TrackStep` helpers, `Base*Function`, `BooleanConstant`, `IntConstant`, `DimConstant`, `FloatConstant`, `RegionConstant`, ...). Hidden executables include `Game(String, Description)`, the `Component` ctor with `maxState...`, `Region(int[])`/`Region(List)`, `Graph(List,List)`.

## 6. Candidate class order

Class order = the symbol list for the name (section 2.3 order). Names with several non-hidden classes, in try order (metadata.ai omitted; `f.`=game.functions, `mv.`=game.rules.play.moves.nonDecision, `g.`=game, `md.`=metadata):

| Name | Packages in order |
|---|---|
| Card | g.equipment.component, f.ints.card, g.util.equipment |
| Piece | g.equipment.component, g.util.moves, md.graphics.piece |
| Board | g.equipment.container.board, md.graphics.board |
| Track | g.equipment.container.board, f.ints.iterator |
| Hand | g.equipment.container.other, md.graphics.hand |
| All | f.booleans.all, f.booleans.deductionPuzzle.all |
| Is | f.booleans.deductionPuzzle.is, f.booleans.is |
| And, Or | f.booleans.math, mv.operators.logical |
| If | f.booleans.math, f.directions, f.intArray.math, f.ints.math, f.region.math, g.rules.end, mv.operators.logical |
| No | f.booleans.no, g.rules.meta.no, md.graphics.no |
| Abs | f.dim.math, f.floats.math, f.ints.math |
| Add | f.dim.math, f.floats.math, f.graph.operators, f.ints.math, mv.effect |
| Div, Mul, Pow, Sub | f.dim.math, f.floats.math, f.ints.math |
| Max | f.dim.math, f.floats.math, f.ints.math, f.range.math, mv.effect.requirement.max |
| Min | f.dim.math, f.floats.math, f.ints.math, f.range.math |
| Difference | f.directions, f.intArray.math, f.region.math |
| Union | f.directions, f.graph.operators, f.intArray.math, f.region.math |
| Remove | f.graph.operators, mv.effect |
| Intersection | f.intArray.math, f.region.math |
| Players | f.intArray.players, g.players |
| Values | f.intArray.values, g.util.equipment |
| Id | f.ints.board, md.info.database |
| Phase | f.ints.board, g.rules.phase |
| Count | f.ints.count, g.util.math |
| Face | f.ints.dice, g.util.graph |
| Between, From, To | f.ints.iterator, g.util.moves |
| Edge | f.ints.iterator, g.util.graph |
| Hint | f.ints.iterator, g.util.equipment |
| Player | f.ints.iterator, g.players, g.util.moves, md.graphics.player |
| Last | f.ints.last, f.region.last |
| Score | f.ints.state, g.util.end |
| ForEach | f.region.foreach, g.rules.end, mv.operators.foreach, g.rules.start.forEach |
| ForEachLevelType | f.region.foreach, mv.operators.foreach |
| Rules | g.rules, md.info.database |
| Swap | g.rules.meta, mv.effect.state.swap |
| Deal | mv.effect, g.rules.start |
| Step | mv.effect, g.util.graph |
| Set | mv.effect.set, g.rules.start.deductionPuzzle, g.rules.start.set |
| Region | g.util.equipment, md.graphics.region |
| PieceColourType | md.graphics.piece, md.graphics.util |

(Also `dummy` in g.types, g.util.) Only three name groups have two classes assignable to one parameter type, and their argument lists never overlap, so **class order does not change outcomes**:

- `All` (both BooleanFunction). `Different` is a constant of both AllSitesType and AllPuzzleType; they stay apart only because booleans.all needs the mandatory `if:` (All.java:104), which the puzzle form does not have. Observed: `(all Different)` -> puzzle AllDifferent; `(all Different (sites Board) if:true)` -> booleans.all AllDifferent.
- `Is` (both BooleanFunction): disjoint first-argument enums.
- `Set` (both StartRule): the puzzle form takes `Integer[][]` pairs, `(set {{0 1}})` or `(set Cell {{0 1}})`.

## 7. Executable order

Order tried per class: all `construct` methods first, then all constructors; within each group, HotSpot reflection order.

**Reflection order is not source order and is not stable.** Many classes with several overloads come back reordered (68 in my dump, often reversed), and the order differed between runs depending on what had been loaded first (grammar built first or not, `-Xshare:off`). It is repeatable for an identical setup. So where two executables accept the same args the winner (the later one, section 4) is formally JVM-dependent; a port only has to reproduce the winner for the cases below.

Non-hidden public overload pairs with overlapping argument lists (script analysis, metadata.ai excluded), with observed winners:

| # | Class | Overlapping pair | Witness | Observed / does it matter |
|---|---|---|---|---|
| 1 | functions.directions.Directions (ctors) | (RelativeDirection, RelativeDirection[], of, bySite) / (AbsoluteDirection, AbsoluteDirection[]) | `(directions)`, `(directions {})` | Absolute form: `(directions)` gives absoluteDirections = `[null]` (one-element array holding null), relativeDirectionType=Adjacent; `{}` gives `[]` |
| 2 | region.sites.Sites | (player, role, siteType, name) / (SitesIndexType, elementType, index) | `(sites Cell)`, `(sites Edge)` | SitesIndexType form -> SitesCell / SitesEdge |
| 3-5 | Sites | among 4-optional (player, role, siteType, name), (sites[], array), `()` | `(sites)` | `()` -> `SitesContext` in **any** reflection order: a successful zero-arg exec ends the exec loop, and before it the others only set `object`. The (sites[], array) form throws at Sites.java:672 |
| 6 | Sites | **three** forms: (elementType, index, StepType[][] possibleSteps, rotations), (sites[], array), (elementType, String[] coords) | `(sites {})`, `(sites Cell {})` (the latter: first and third only) | Unstable: SitesCustom, SitesWalk and SitesCoords were each the winner in some run. All three evaluate to an empty region (SitesWalk evaluates its start, default `(from)`, and loops over no steps), so a port can return an empty SitesCustom. They are not identical otherwise: isStatic() is false for SitesWalk, true for the other two; SitesWalk and SitesCoords add `SiteType.gameFlags(type)`, SitesCustom does not. Used by Mini Wars, Sibling, Pyrga, OffShore and (through a define) There and Back |
| 7 | rules.start.place.Place | (Random, Count[] items, where, type) / (Random, String[] pieces, ..., where, type) | empty `{}` items | degenerate only |
| 8 | Place | item form (container, type, loc, coord...) / locs form (type, locs, region, coords, counts...) | `(place "P")` | locs form (PlaceItem with countsFn = `[]`, not null, so eval takes the region branch, PlaceItem.java:184; the item form leaves countsFn null, :123). With an int (`(place "P" 3)`), `coord:` or a string container the item form is the result |
| 9 | rules.start.set.Set | (role, type, locs, region, coords) / (role, type, loc, coord) | `(set P1)`, `(set P1 Vertex)` | both build identical `SetSite` state |
| 10 | util.graph.Poly (ctors) | (DimFunction[][], rotns) / (Float[][], rotns) | all-integer points | either; same coordinates |
| 11 | metadata.graphics.piece.Piece | PieceGroundType form / PieceNameType form | script witness with 5 args | the two enums share no constant used here; not seen in the sweep |

The "observed" column is the last successful exec in that JVM's reflection order. A port should hard-wire these outcomes.

**Sweep over the real games** (instrumented ArgClass): all 1,296 games with default options, game and metadata compiled in full, plus each single option and each ruleset (4,919 distinct expansions; only calls under 1,500 characters were recompiled there, nested ones included). Rows 3-6 and 10 are the **only** places where more than one executable succeeded for the same call, and the only exception caught in the default games was row 3-5's Sites.java:672. Rows 1, 2, 7, 8, 9 and 11 had no double success. So reflection order changes no region or coordinate that a finished game computes; the one remaining difference is the static status and site-type flag noted in row 6, whose effect on play was not traced.
Observed: `(sites P1)` and `(sites P1 Cell)` -> SitesEquipmentRegion(index=1, name=""); `(sites Vertex)` -> SitesEquipmentRegion(index=null, name=""), because SitesIndexType (Row Column Phase Cell Edge State Empty Layer Support) has no `Vertex`.

More observed results: `(sites Board)` -> SitesBoard; `(sites Cell 1)` -> SitesCell; `(sites {0 1})` -> SitesCustom; `(sites "A1")`, `(sites {"A1"})` -> SitesCoords; `(sites "Red")`, `(sites P1 "Red")` -> SitesEquipmentRegion, but `(sites "Red" P1)` and `(sites P1 "A1")` fail; `(+ 1 2)` -> ints.math.Add.

`(sites {})` shows that an empty array can reach other one-array-parameter overloads of a super-ludeme.

## 8. Construction-time failures (Core/src/game and Core/src/metadata, excluding metadata/ai)

Every condition below makes the candidate fail (section 4.1). Line numbers are approximate method ranges as `:start`. "C" = constructor, "M" = construct(). `ex1{..}` = throws unless exactly one is non-null; `max1{..}` = throws if more than one is non-null.

### 8.1 Exactly one non-null

| Class (file under G/) | Sig / line | Group |
|---|---|---|
| util/moves/Piece | C:46 | ex1{component, components, nameComponent, nameComponents} |
| util/equipment/TrackStep | C:45 | ex1{dim, dirn, step} |
| functions/trackStep/TrackStep | C:32 | ex1{dim, dirn, step} |
| match/Games | C:35 | ex1{game, games}; also throws if games.length < 1 |
| rules/start/Start | C:41 | ex1{rules, rule} |
| rules/meta/Meta | C:32 | ex1{rules, rule} |
| rules/end/End | C:45 | ex1{endRule, endRules} |
| rules/start/set/Set | M:51 | ex1{value, regionValue} |
| Set (start) | M:101 | ex1{at, region} (plus max1{dataType, dataTypes}) |
| Set (start) | M:211 | ex1{to, at} |
| rules/start/place/Place (stack) | M:125 | ex1{item, items} |
| moves foreach/ForEach | M:191 | ex1{to, moves} |
| effect/Bet | C:50 | ex1{who, role} |
| effect/Note | C:100 | ex1{message, messageInt, messageIntArray, messageFloat, messageBoolean, messageRegion, messageRange, messageDirection, messageGraph} |
| effect/Remove | C:69 | ex1{locationFunction, regionFunction} |
| effect/Satisfy | C:48 | ex1{constraint, constraints} |
| effect/Trigger | C:44 | ex1{indexPlayer, role} |
| effect/state/AddScore | C:54; C:100 | ex1{player, role}; ex1{players, roles} |
| effect/state/swap/Swap | M:73 | ex1{player1, role1} and ex1{player2, role2} |
| effect/take/Take | M:74 | ex1{of, Of}, ex1{by, By} |
| effect/set/Set (moves) | M:91 | ex1{at, region}, ex1{to, To} |
| effect/set/Set | M:161; M:297 | ex1{suit, suits}; ex1{player, role} |
| effect/set/suit/SetTrumpSuit | C:50 | ex1{suit, suits} |
| decision/Move | M:79 | ex1{player1, role1}, ex1{player2, role2} |
| decision/Move | M:230 | ex1{suit, suits} |
| functions/floats/ToFloat | C:37 | ex1{boolFn, intFn} |
| functions/ints/ToInt | C:37 | ex1{boolFn, floatFn} |
| functions/booleans/ToBool | C:38 | ex1{intFn, floatFn} |
| booleans/is/Is | M:147 | ex1{to, To} |
| booleans/is/Is | M:326; M:383; M:434 | ex1{who, role}; ex1{index, role}; ex1{index, role} |
| booleans/is/Is | M:690; M:798 | ex1{siteB, region}; ex1{regions, role, regionType} |
| booleans/is/Is | M:999; M:1080 | ex1{who, role}; ex1{region, array} |
| is IsTriggered | C:39 | ex1{indexPlayer, role} |
| is IsConnected | C:89 | ex1{regions, role, regionType} |
| is IsActive, IsEnemy, IsFriend, IsMover, IsNext | C:34 :36 :36 :34 :34 | ex1{who or index, role} |
| booleans/math/Equals, NotEqual | C:62, C:56 | ex1{valueB, roleB} |
| intArray/state/Rotations | C:43 | ex1{directionOfRotation, directionsOfRotation} |
| intArray/math/Difference | C:46 | ex1{subtraction, intToRemove} |
| intArray/math/Results | C:49 | ex1{from, From}, ex1{to, To} |
| region/math/Difference | C:46 | ex1{subtraction, siteToRemove} |
| region/math/Expand | C:61 | ex1{region, origin} (plus max1{containerIdFn, containerName}) |
| region/sites/Sites | M:246; M:453; M:659 | ex1{to, To}; ex1{at, From}; ex1{sites, array} |
| Sites | M:1035; M:1161; M:1217 | ex1{by, By}; ex1{where, regionWhere}; ex1{from, From} |
| ints/board/HandSite | C:49 | ex1{indexPlayer, role} |
| ints/board/MapEntry | C:49 | ex1{key, keyRole} |
| ints/board/where/Where | M:40 | ex1{indexPlayer, role} |
| where WhereLevel, WhereSite | C:74, C:67 | ex1{indexPlayer, role} |
| ints/count/Count | M:109 | ex1{at, to} |
| ints/size/Size | M:115; M:193 | ex1{in, at}; ex1{role, player} |
| ints/value/Value | M:100 | ex1{indexPlayer, role} |
| value ValuePlayer; state/Score | C:35; C:37 | ex1{indexPlayer, role}; ex1{player, role} |
| ints/state/Amount | C:38 | ex1{role, player} |
| ints/math/Add, Mul | C:61, C:61 | ex1{list, array} |
| equipment/other/Regions | C:70 | ex1{sites, regionFn, regionsFn, staticRegion, staticRegions} |
| container/board/Track | C:148 | ex1{track, trackDirection, trackSteps} (plus max1{owner, role}) |

### 8.2 At most one non-null

| Class | Sig / line | Group(s) |
|---|---|---|
| rules/phase/NextPhase | C:54 | {role, indexPlayer} |
| rules/phase/Phase | C:61 | {nextPhase, nextPhases} |
| rules/end/ForEach | C:47 | {type, trackType} |
| rules/end/If | C:41 | {sub, subs} |
| start/place/Place (stack) | M:125 | {count, counts}; {coord, coords, loc, locs, region} |
| moves foreach/ForEach | M:353 | {item, items}, {container, containerName}, {player, role} |
| effect/Note | C:100 | {Player, player}, {to, To} |
| effect/Promote; effect/Propose; effect/Vote | C:64; C:45; C:47 | {who, role}; {proposition, propositions}; {vote, votes} |
| effect/set/Set | M:91; M:203; M:249 | {dataType, dataTypes}; {who, nextPlayers}; {directions, direction} |
| set/nextPlayer/SetNextPlayer | C:43 | {who, nextPlayers} |
| set/direction/SetRotation | C:65 | {directions, direction} |
| effect/take/Take | M:74 | {at, to} |
| decision/Move | M:282; M:338 | {who, nextPlayers}; {directions, direction} |
| directions/Directions | C:106; C:148 | {absoluteDirection, absoluteDirections}; {relativeDirection, relativeDirections} |
| graph/operators/Add | C:75 | {edges, Edges}; {cells, Cells} |
| graph/operators/Remove | C:81 | {cells, Cells}; {edges, Edges}; {vertices, Vertices} |
| graph shape/concentric/Concentric | M:57 | {sides, cells} |
| basis Tri / Hex / Square | M:85 / M:124 / M:98 | {poly, sides} |
| basis Square | M:54 | {diagonals, pyramidal} |
| basis Celtic | C:81 | {poly, sides} |
| basis Tiling | M:108 | {poly, sides} (the construct() methods of Tiling33344 and Tiling3464 are never reached: both classes are `@Hide`) |
| deductionPuzzle/all/All | M:37 | {except, excepts} |
| booleans/is/Is | M:239; M:326 | {what, whats}; {k, odd, even} |
| Is | M:643; M:736 | {at, in}; {containerIdFn, containerName}, {specificSite, specificSites} |
| Is | M:865 | {what, whats, who}, {through, throughAny} |
| Is | M:939 | {surround, surroundList}, {start, regionStart} |
| Is | M:1080 | {site, sites} |
| is IsLoop | C:98 | {surround, surroundList}, {start, regionStart} |
| intArray/sizes/Sizes | M:44 | {role, of, If} |
| region/math/Expand | C:61 | {containerIdFn, containerName} |
| region/sites/Sites | M:139; M:200; M:407 | {surround, surroundList}, {start, regionStart}; {what, whats}; {who, role} |
| Sites | M:768; M:906; M:953 | {player, role, direction}; {pid, role}; {pid, role} |
| Sites | M:853 | if `name` is a coordinate, player and role must both be null; else {player, role} |
| Sites | M:1035; M:1109 | {container, Container}, {Component, component, components}; {owner, roleOwner} |
| region/sites/loop/SitesLoop | C:83 | {surround, surroundList}, {start, regionStart} |
| ints/count/Count | M:215; M:285 | {in, at, name}; {role, of} |
| ints/size/Size | M:73 | {in, at} |
| ints/tile/PathExtent | C:64 | {start, regionStart} |
| ints/trackSite/move/TrackSiteMove | C:63 | {player, name, role} |
| equipment/component/tile/Tile | C:68 | {walk, walks}; {slots, slotsPerSide} |
| equipment/container/board/Board | C:81 | {track, tracks}; {values, valuesArray} |
| board/Track | C:148 | {owner, role} |
| board/custom/MancalaBoard | C:61 (after super) | {track, tracks} |
| equipment/container/other/Dice | C:68 | {from, faces} |
| MD/info/Info, MD/graphics/Graphics, MD/recon/Recon | C:47, C:127, C:33 | {item, items}; both null allowed (a null item is added) |
| MD/graphics show/symbol/ShowSymbol; region/colour/RegionColour | C:104; C:64 | {sites, site} |

### 8.3 Range and other explicit checks

| Class | Fails when |
|---|---|
| match/Match C:69 | instances.length == 0 |
| players/Players C:38 | players.size() > MAX_PLAYERS+1 (17) -> LimitPlayerException |
| players/Players C:67 (Integer) | size > 17, or numPlayers < 0 |
| equipment/Equipment | no Board among the items |
| equipment/container/other/Dominoes | upTo < 0 or > 16 (MAX_PITS_DOMINOES) |
| equipment/other/Map (keys, values) | keys.length != values.length |
| component/tile/Tile | numSides non-null and < 0 or > 16 (MAX_SIDES_TILE) |
| board/custom/MancalaBoard C:61 | numRows > 6 or < 2 (:333) |
| container/other/Dice | d < 0 or > 100 (MAX_FACE_DIE); faces or facesByDie length > 100 |
| graph Concentric M:57 | no branch applies. Order: shape and rings both given; else sides and rings both given; else cells. So a shape or `sides:` without `rings:` fails unless cells are given |
| booleans/is/Is M:1132 | `in` == null |
| booleans/is/Is M:147 | inner dataType switch unmatched |
| functions/util ContainerId ctor (util ContainerId.java) | parameter combination not one of: none; index; name; name+role; name+playerId; site |

`MAX_PLAYERS`=16 (Common/src/main/Constants.java:35).

### 8.4 Super-ludeme switches (`default` -> throw IllegalArgumentException or return null)

In game code every enum constant of the switched type has a `case` (checked by script for all 173 switches with resolvable types; the graph shape switches checked by eye except as noted), so the default is effectively unreachable. Classes with this pattern:

rules/start/forEach/ForEach (:40,:71,:104,:134); start/set/Set (:51,:101,:211,:257,:289); meta/no/No (:31,:56); moves foreach/ForEach (:109,:149,:240,:275,:309,:421); state/swap/Swap (:39); forget/Forget (:35 nested rememberType Value + valueType All, :74); remember/Remember (:38,:67); max/Max (:44 Captures/Moves, :79 Distance); take/Take (:39 Domino, :74 Control); set/Set (:342,:374,:405,:445); decision/Move (:79,:140,:185,:398,:450,:497,:546,:588,:635,:674,:722,:773,:853,:897; `default` leaves `moves` null then throws); deductionPuzzle/is/Is (:37,:64,:97), all/All (:37); can/Can; booleans/no/No (:43,:75); booleans/is/Is (:105,:206,:287,:474,:506,:537,:567,:598,:1044,:1132); all/All (:45,:75,:104,:134); was/Was; intArray/values/Values; sizes/Sizes; region/last/Last; region/sites/Sites (:139,:310,:346,:376,:495,:534,:625,:720 SitesIndexType,:816,:953 Hand/Winning,:1001,:1266); ints/last/Last; ints/card/Card (:34,:65); ints/count/Count (:75,:156,:215,:285,:334,:371,:405,:441,:478); ints/value/Value (:41,:68,:141); trackSite/TrackSite (:38,:71,:104); ints/size/Size (:43,:158); types RelationType.convert.

Graph generators: Brick's switch lacks `Circle` (commented out; no such enum constant). Tiling M:63: both switches cover 9 TilingType constants; its default is unreachable. Shape values that reach the throwing default: Square M:54 (:83) `NoShape` **and `Rectangle`**, so `(square Rectangle 3)` fails; Hex (:110) and Tri (:72) `NoShape` only. All observed; no other shape value fails.

Metadata graphics switches that **do** miss constants (-> default -> throw). A fuzz run over every enum constant of all 569 non-hidden executables confirmed exactly this list:

| File (MD/graphics/) | Enum | Unhandled |
|---|---|---|
| no/No.java:30 | NoBooleanType | HandScale, MaskedColour (no other overload takes them: always fail) |
| board/Board.java:143 | PieceGroundType | Hidden |
| show/Show.java:242 | ShowBooleanType | Hints |
| piece/Piece.java:81 | PieceNameType | Hidden |
| piece/Piece.java:171 | PieceGroundType | Hidden |

Other metadata switch defaults (throw): Hand, No, Board (:39,:72,:102,:143,:185,:217,:248), Show (:121,:171,:210,:242,:295 nested,:346,:378), Region, Piece (:42,:81,:120,:171,:224,:266,:309), Player (:32,:64).

### 8.5 Null dereference / unboxing

| Where | Condition |
|---|---|
| types/play/RoleType.toIntFunction(null) (:190) | NPE. (Non-null: owner()>0 -> IntConstant(owner) else Id(null, role).) |
| start Set M:257 `Score` without a role | -> toIntFunction(null) -> NPE: `(set Score 3)` fails. `(set Amount 3)` is fine |
| Is M:287 Tree, SpanningTree, CaterpillarTree, TreeCentre | who and role both null -> NPE (IsTree:48, IsSpanningTree:52, IsCaterpillarTree:52, IsTreeCentre:47). Both given is allowed, role wins |
| moves Set M:203 and Move M:282 `NextPlayer` | who and nextPlayers both null -> NPE at SetNextPlayer:65, so it is really "exactly one" |
| region SitesEmpty M:40 (:46), ints/state/Who M:49 (:56) | call `eval(null)` when the container or level argument's isStatic() is true. Some functions report static but read the context, so they throw NPE and the candidate fails. Observed: centrePoint, row, column, coord, phase, layer, handSite, id "name", mapEntry, card, trackSite, count Players/Rows/Phases. Not static, so fine: from, site, mover, ahead, value Piece, count Moves. These are the only two construction-time `eval(null)` calls in the code |
| RoleType.owner() on a null role | e.g. Hand container: role is required |
| region/sites/crossing/SitesCrossing (:56) | role and who both null -> NPE (`role != null ? .. : who.index()`) |
| basis Celtic C:81 (:105) | poly and sides both null -> NPE on sides.length |
| basis Hex M:124, Square M:98, Tri M:85 | poly and sides both null -> NPE (CustomOnHex:69, CustomOnSquare:77, CustomOnTri:68), so `(hex)` fails; `{}` is non-null and succeeds |
| graph shape/Repeat C:49 (:82) | poly and polys both null -> NPE |
| basis Tiling M:108 (T3636, T33344, T3464, T488) | poly and sides both null passes null to CustomOnX -> NPE (:69, :70, :89, :68). The other five ignore sides and use a fixed dim: T333333_33434 2; T4612, T31212, T33336, T33434 3. They also ignore poly, except T33434 with a poly -> Keep(Tiling33434(5), poly) |
| MD/recon/concept/Concept (:52) | valueDouble and valueBoolean both null -> NPE |
| container/other/Dice | `num.intValue()` (num is a required param, so only via reflection) |
| MD/graphics/util/colour/Colour | r,g,b,a unboxed (required); `java.awt.Color` throws IAE for components outside 0..255; `Color.decode` throws NumberFormatException on a bad hex string |
| equipment/component/Card C:69 | none reachable: rank, value, trumpRank, trumpValue and suit are all mandatory (`@Name` without `@Opt`), so the guards that test the wrong variable (:88-89) never matter |

`Player.index()` with a null index returns `Mover()` (no failure).

### 8.6 Index, size and arithmetic errors at construction

| Where | Condition |
|---|---|
| container/other/Deck C (:150-161) | `val[0]` with cards = {} or cardsBySuit 0 -> AIOOBE; negative -> NegativeArraySizeException; no `cards`... `typeOfCards[i-1] = CardType.values()[i]` with cardsBySuit >= 14 -> AIOOBE (14 constants, Joker..King). cardsBySuit = cards.length when `cards` given; else given or 13; suits default 4 |
| container/other/Dice C:68 | num < 0 -> NegativeArraySizeException (:142, :151), except when facesByDie is given; facesByDie = {} -> AIOOBE on facesByDie[0]; numFaces = d, else faces.length, else facesByDie[0].length, else 6; `from` defaults to 1 only when faces and facesByDie are null |
| graph Concentric M:57 (:100) | Target with `steps:` and negative `rings:` -> NegativeArraySizeException. Without steps a negative rings is accepted here |
| start/deductionPuzzle/Set C:43 (:61-62) | a pair shorter than 2 -> AIOOBE: `(set {{0}})` fails; further values are ignored |
| start PlaceItem (:156), PlaceMonotonousStack (:105) | `counts:{}` -> AIOOBE on counts[0] |
| util/graph/Graph (vertices, edges) | vertex tuple of length 0 or 1 -> AIOOBE (length 2 -> z=0, else uses [2]); edge pair shorter than 2 -> AIOOBE (:1838); vertex id >= the vertex count: findOrAddEdge prints and returns null (:973), setEdges ignores it, so that edge is silently missing and the graph is still built; negative id -> vertices.get(-1) throws, so the candidate fails. Duplicate edges are dropped (:980) |
| graph shape/Repeat C:49 (:64) | no error: `step` with fewer than 2 pairs, or either of the first two pairs shorter than 2, prints a warning and uses (1,0),(0,1). Observed: `step:{{1 0}}` |
| CustomOnMesh / Mesh | points shorter than 2 are skipped, no error |
| main/math/Polygon(Float[][]) | a pair shorter than 2 prints and clears all points, no error |
| any `dim` evaluated at construction by graph generators | dim Div by zero -> IAE, so e.g. `(square (/ 4 0))` fails; otherwise Java int division (truncates toward zero). Pow is `(int)Math.pow` (`(^ 2 -1)` = 0). Add, Sub, Mul wrap as int |
| Sites M:853 name `""` | `StringRoutines.isCoordinate("")` reads charAt(-1) (StringRoutines.java:456) -> exception, so `(sites "")` fails |

### 8.7 Value-dependent choices (no failure, but the returned class differs)

| construct() | Rule |
|---|---|
| region/sites/index/SitesEmpty (observed: `0`, `(- 1 1)`, `(if true 0 1)` -> EmptyDefault) | cont == null or (cont.isStatic() && eval == 0) -> EmptyDefault(type), else SitesEmpty |
| ints/state/Who | level == null or (static && == UNDEFINED(-1)) -> WhoNoLevel |
| basis Celtic C:57 (:64), Brick (:46), SquareOrRectangleOnBrick (:48,:50), SquareOrRectangleOn488 (:50,:51) | compare the two dims by **object identity**. Two written arguments are always different objects, so `(celtic 3 3)`, `(brick 3 3)`, `(tiling T488 3 3)` get shape Rectangle; only an omitted second dim gives Square. In Brick the dims also override the written shape: `(brick Square 3 4)` builds a Rectangle and `(brick Rectangle 3)` a Square (Brick.java:52, one case for both) |
| CustomOnTri :68, CustomOnHex :69, CustomOn3636 :69, CustomOn33344 :70, CustomOn3464 :89 | exactly two sides with sides[0] == sides[1] - 1 -> shape Limping, else Custom |
| start/place/Place (stack) | items == null and (locs, region, coord or counts non-null) -> PlaceMonotonousStack, else PlaceCustomStack |

## 9. Open points

- The JVM that made the recorded trials is unknown, so its reflection order is too. This matters only for the section 7 rows. In the sweep only row 6 gave results that differ at all between orders (static status and site-type flag, same empty region).
- Combinations of several options were not swept, only one option at a time; and calls of 1,500 characters or more were not recompiled for non-default options.
- The sweep compiles only; it does not call `game.create()`.
- The fuzz run could not build arguments of type `Vertex`, `Properties` or `java.awt.*` in its first pass; a later pass with minimal nested util objects found nothing new.

## 11. What the call tree records (checked against `calls/`)

- For a single bracket the tree holds the arguments of the **first** successful exec, while the object comes from the **last** one. The two can name different overloads.
- An array shares one record among its elements, and each element appends one entry per successful exec. A list can therefore record an item more than once although the array holds it once. `(union {(sites Cell) (sites Top)})` records three items: `Sites - - Cell -`, `Sites Cell - -` and `Sites Top -`.
- The table has no `terminal` lines for lower-case `off` and `end`, which are `CountSiteType.Off` and `TrackStepType.Off`/`End`. The matcher adds them.
- `object` keeps its value from one exec to the next (ArgClass.java, the loop over execs). Once one has succeeded, the first placement that fits a later exec is recorded too, even when that exec throws. The object stays the earlier one. This is from the source: no game and none of 14,268 random list items showed it, and the matcher does not copy it.

## 12. What the parser refuses although the compiler would not

`Parser` runs `ParseItem.parse` on the game (not on its metadata) before compiling. It takes at most one argument of each run of neighbouring `@Or` or `@Or2` parameters, also where the constructor has no such check. `(to (sites Empty) 0)` compiles on its own, but a game with it fails with "Unexpected syntax '0'". Of 35,392 random fragments that compile, the parser refused 284, all for this reason.
