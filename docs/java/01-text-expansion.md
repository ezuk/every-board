# Ludii 1.3.14 (8ba67089): raw .lud text -> expanded game text + metadata text

Paths relative to the checkout. Abbreviations: Ex = Language/src/parser/Expander.java, Pa = Language/src/parser/Parser.java,
KD = Language/src/parser/KnownDefines.java, SR = Common/src/main/StringRoutines.java, Tok = Common/src/main/grammar/Token.java,
GO/Opt/OC/RS = Common/src/main/options/{GameOptions,Option,OptionCategory,Ruleset}.java, Desc = Common/src/main/grammar/Description.java.

All indices are UTF-16 char indices in Java; every syntax character involved is ASCII.

## 0. Pipeline (order matters)

Load (Core/src/other/GameLoader.java:129-139, 221-231): read file line by line, append line + "\n" (so CRLF/CR -> LF, always ends
with "\n"). UTF-8 (resource load uses platform default charset, which is UTF-8 on current JDKs). BOM is not stripped.

Compiler.compile(description, userSelections) (Language/src/compiler/Compiler.java:94-319):
`Parser.expandAndParse(desc, sel, report, allowExamples=TRUE, verbose)` (Compiler.java:145). Then compile `description.expanded()`
as "game", then `description.metadata()` as "metadata".

expandAndParse (Pa:95-171):
1. Reconstruction check: take `rawGameDescription()` = raw from first "(game" (substring match, also matches "(games", also inside
   comments) to its matching ")" ("" if there is no "(game"); strip comments; if it contains both '[' and ']' -> Completer fills it
   (random; out of scope). This runs OUTSIDE the try block (Pa:104): an unclosed "(game" not at index 0 throws
   StringIndexOutOfBounds straight out (Desc:259-261), surfacing as IllegalArgumentException, not as a report error.
2. Expander.expand (below). If it leaves a report error, stop there: return false, section 10 is never reached. ANY exception thrown
   inside with no report error is swallowed (Pa:147-159), including DuplicateOptionUse/UnusedOptionException; `expanded` stays null
   and section 10 reports either the raw quote/bracket mismatch or else
   "Could not expand. Check that bracket pairs '(..)' and '{..}' match."
3. parseExpanded (section 10).

Expander.expand (Ex:62-156):
```
s = raw
s = removeComments(s)
checkDefineCase(s)                    // warnings only
s = realiseOptions(s)                 // abort if error
s = realiseRulesets(s)                // abort if error
s = expandDefines(s)                  // abort if error
s = removeComments(s)                 // defines from files carry comments
s = expandRanges(s)                   // "3..6"
s = expandSiteRanges(s)               // "A1".."C3"
s = extractMetadata(s)                // cuts (metadata ..), filters (useFor ..), stores text
s = cleanUp(s)                        // whitespace + "((" removal
if s == null or s.trim() empty: s = description.metadata
tokenForest.populate(s)               // error "Expander can't tokenise the game description." if no first tree / null type
expanded = format(all trees) joined "\n"
```
Consequences: options are realised BEFORE defines (option blocks cannot come from a define; option markers may appear inside
in-file define bodies and option args may contain define calls). Ruleset headings have had option substitution. Metadata is NOT
whitespace-cleaned and NOT "((" processed; game text is.

## 1. removeComments (Ex:1710-1742)
```
c = 0
while c < len-1:
  if s[c]=='"': c = matchingQuoteAt(s,c)+1; if c<=0 (unclosed): return s immediately (rest keeps its comments)
  elif s[c..c+1]=="//": delete from c up to (not including) next '\n' (or end); do not advance
  else c++
```
Only `//` line comments. No block comments (`//****` in games is just a line comment). `//` inside strings preserved.

matchingQuoteAt(s, from) (SR:160-200): s[from] must be '"' (else IllegalArgumentException). Scan c=from+1..; if s[c]=='\\' and
s[c+1]=='"' skip both; if '"' return c. Return -1 if none. (`\\"` is read as backslash, then escaped quote.)

## 2. Bracket matching (SR:95-158)
Bracket pairs: () {} [] <>.
```
matchingBracketAt(s, from, nesting=true):
  bid = kind of s[from] (opening) else print + return -1
  depth=0; inString=false; c=from
  while c < len:
    ch=s[c]; if ch=='"': inString = !inString          // toggles on EVERY quote, escaped ones too
    if !inString:
      prev = c==0 ? '?' : s[c-1]
      if ch==open[bid]:  if not (prev=='(' && ch=='<'): depth++
      elif ch==close[bid]: if not (prev=='(' && ch=='>'):
                             if !nesting: break        // first closer wins
                             depth--
    if depth==0: break
    c++
  return c>=len ? -1 : c
```
Only the same bracket kind is counted. `(<`, `(<=`, `(>`, `(>=` are operators, not angle brackets. If `from` is a '<' preceded by
'(' the function returns `from` itself (depth stays 0).

## 3. Character classes (SR)
- isTokenChar (SR:510-557): a-z A-Z 0-9 and `_ " - . + * / % = ! ^ ~ < > & | #` (and 'v'). NOT: ':' '\'' ',' brackets other than <> , ';' '?' '$' '@' '`' '\\' '[' ']'.
- isNameChar (SR:492-505): a-z A-Z 0-9 _ -
- isName(s) (SR:434-445): s contains ':' and all chars before the FIRST ':' are name chars (true if ':' is at 0).
  isToken: same with token chars.
- isLetter a-zA-Z; isDigit 0-9; isNumeric(ch): digit or '.' 'e' '-'.
- isInteger(s): Integer.parseInt succeeds (accepts "+5", "-5"; rejects overflow). isFloat(s): Float.parseFloat succeeds (Java
  accepts " 1.5 ", "1e5", "NaN", "Infinity", "1f", "1d", "0x1p3") else parseInt. isDouble: Double.parseDouble.
- isCoordinate(s) (SR:450-475):
```
null -> false;  c=len-1; if !digit(s[c]) false            // EMPTY STRING THROWS
skip trailing digits; if c<0 -> true (all digits)
if c>2 -> false                                           // c = index of last non-digit
if c>1 && s[0]!=s[1] -> false                             // 3 letters: first two equal
while c>=0 && letter(s[c]) c--; return c<0
```
- gameName(s) (SR:795-816): first "(game " ; null if absent; from that+5 find first '"'; return raw text to matchingQuoteAt;
  RuntimeException "gameName(): Game name not found." if missing.

## 4. checkDefineCase (Ex:240-270)
For each `(define "` whose next char is not Unicode-uppercase (digits count as lowercase): `Lowercase define name "` + the token-char run
from there + `.`, added as log line, warning AND note. '"' is a token char, so a one-word name prints as `"foo".`, but a name with a
space prints as `"foo.` (no closing quote). Never fatal.

## 5. Options

### 5.1 realiseOptions (Ex:328-436)
```
gameOptions.clear()
if !s.contains("(option \""): return s            // selections are NOT validated then
extractOptions: while s contains "(option \"": take that clause via matchingBracketAt
     (error "Couldn't close clause '<clip20>'."), build OptionCategory, check every item's two headings for '/'
     (error `Bad '/' in option header "H".`), append to list, delete clause text from s
sel[] = computeOptionSelections(userSelected)
   on UnusedOptionException: print, set userSelections.selected = [] (MUTATES caller), recompute with defaults
for cat in 0..n-1 (order of appearance in file):
   if category has no options: continue
   opt = category.options[sel[cat]]
   if opt.arguments is empty: RETURN s      // quirk: remaining categories are NOT expanded either
   s = expandOption(s, opt)
```
Categories are never merged, even with identical tag or heading (each `(option` is its own category, GO:139-142).

### 5.2 Syntax and parsing (OC:124-274)
```
(option "Category Heading" <Tag> args:{ <a1> <a2> ... }
  { (item "Item Name" <expr1> <expr2> ... "Description")**  ... })
```
Category (all parse exceptions are only printed, not reported):
- heading = text between first two '"' (no escape handling).
- tag = contents of first '<'..matching '>' after it. QUIRK: the one char right after '>' is dropped too (OC:222-228), so
  `<Size>args:{..}` with no space reads "rgs:", throws, and the category ends up with NO items (its markers stay in the text).
- must contain "args:" ("Option category must define args:{...}."). Arg names: first '{' of the remainder to its match; inside,
  repeatedly `<name>` (nesting match). Continue after the '}'.
- item list: next '{' to its match. Loop: c = indexOf("(item "); end = matching ')' +1, then absorb directly adjacent '*';
  make Option; then `list = list[c+1..].trim()` — so a "(item " nested inside an item is also read as an item.
  Only the exact "(item " (with a space) is recognised.

Option.interpret (Opt:103-217), str = trimmed item text:
1. priority = number of trailing '*' (stripped). Must contain "(item " and ")".
2. strip first and last char.
3. item name = between first '"' and next '"' (no escapes). headings = [categoryHeading, itemName].
4. description = between the LAST two '"' (searching backwards; `\"` not handled). str = text before the opening one.
5. args: repeat: c = indexOf('<'); none -> stop. If c>0 and str[c-1]=='(' (an operator): str = str[c+1..].trim(); continue.
   cc = matchingBracketAt(str,c,nesting=FALSE) -> the FIRST '>' outside strings not preceded by '('. arg = str[c+1..cc] (may be "").
   Name = category argTags[index] (if more args than tags: exception "Not enough tags for option arguments: ..", option keeps
   what it has). str = str[cc+1..].trim().
   QUIRK: an unquoted nested `<X>` inside an argument truncates the argument at the first '>'. `"<...>"` inside quotes is safe.
An item that throws keeps possibly empty headings/args.

### 5.3 Option heading string and selection (GO:152-200)
The id of an option = join("/", [categoryHeading, itemName]) e.g. "Board Size/3x3". Exact, case-sensitive match.
```
for each category:
  maxPri = MIN; chosen = -1
  for i, opt:
     if headingString(opt) in selected: (if that selected entry already used by an earlier category -> throw DuplicateOptionUseException)
                                        chosen=i; break
     if opt.priority > maxPri: chosen=i; maxPri=opt.priority
  sel[cat]=chosen
any selected string (by list index) unused -> throw UnusedOptionException
```
- Default = item with most asterisks; ties (incl. none) -> first such item.
- Explicit selection beats priority wherever it is. Two selections in one category: the one earlier in item order wins, the other
  is "unused" -> ALL selections dropped -> pure defaults.
- One unknown string drops ALL selections.
- The same string listed twice in the selection: indexOf finds only the first, so the second is "unused" -> ALL dropped -> defaults.
- DuplicateOptionUseException (two categories holding the same full heading, and it is selected) is not caught there; the Parser
  swallows it and the compile fails with "Could not expand. ..." (section 0). No finished game has such a duplicate heading.
- allOptionStrings(selected) (GO:206-252): same algorithm returning the chosen string per category (null for empty category);
  same exceptions.
- GameOptions.MAX_OPTION_CATEGORIES=10 is only used by GameLoader.convertStringsToOptions (case-INSENSITIVE per heading, warns on
  unresolved, Core/src/other/GameLoader.java:268-320); not by compile.

### 5.4 expandOption (Ex:444-528): textual substitution over the whole remaining source (incl. defines, rulesets, metadata)
```
for arg in opt.arguments (declared order):
   marker = "<"+tag+":"+argName+">"
   while s.contains(marker): replace FIRST occurrence with arg.expression
while s.contains("<"+tag+">"): replace first occurrence with arguments[0].expression
```
Limits per marker: the 1001st replacement errors "An option has more than 1000 expansions."; before each replacement,
len>1_000_000 errors "The option [..] has more than 1000000 characters.". Replacement is rescanned from the start.
(Unnamed arg error "Some option arguments are named but this one is not." is unreachable.)
Cross-category: a later category's markers inside an earlier arg get expanded; an earlier category's markers inside a later
category's arg stay unexpanded (not checked in the compile path). A marker whose arg the item lacks stays in the text.
Two categories with the same tag: the first consumes every marker it has args for (board/sow/two_rows/Ceelkoqyuqkoqiji.lud
declares <Row> twice).

## 6. Rulesets

### 6.1 Extraction (Ex:535-628)
If s contains "(rulesets": description.rulesets cleared; take first "(rulesets" clause (error "No closing bracket ')' in rulesets '..'.");
body = inside after "(rulesets", trimmed; remove the whole clause from s. In body loop: c=indexOf("(ruleset ") (space required);
cc = match (error "No closing bracket ')' in ruleset '..'."); text = clause plus any '*' immediately following; add Ruleset;
body = body[cc+1..] (the asterisks are left and ignored).
Additional "(rulesets" blocks in s: removed with `s = s[..c] + s[cc..]` — QUIRK: their closing ')' STAYS (error
"No closing bracket ')' in extra rulesets '..'." if unmatched). Those extra rulesets are not recorded.

### 6.2 Ruleset.interpret (RS:77-219) (exceptions only printed; object keeps what was set)
```
priority = count trailing '*'                     // NOTHING ever reads it for selection
if contains "variations:": open = next '{' at/after +11; close = match; collect all quoted strings between (actually all quoted
    strings from open+1 to END of ruleset text), then delete "variations:{..}" from the text
heading = from first '"' to next '"' not preceded by '\'   (backslashes retained)
optionSettings = every subsequent quoted string (no escape handling)
for each variation "H/T": variations[H] += T  (split at FIRST '/')
for each setting "H/T": if variations has H: insert T at index 0 of variations[H]
     (a setting without '/' throws here, after heading/settings are stored)
     (a VARIATION without '/' throws before the heading is read: heading stays null, no settings)
```
Note the variation-string collection loop (RS:186-205) does not stop at `close`; it scans indexOf('"') to the end of the text.
Variations are not used by compilation; allOptionSettings() (cartesian product over variations, else [optionSettings]) has no
caller in Core/Player load paths.
Typical form: `(ruleset "Ruleset/Name (Tag)" { "Board/3x3" "End/Standard" } variations:{ "Board/4x4" })*`.

### 6.3 Selection
- UserSelections = { selectedOptionStrings (explicit only), ruleset index (-1 = undefined) } (UserSelections.java).
- Default compile selects NO ruleset explicitly and does not apply any ruleset's settings: options = item priorities.
- autoSelectRuleset(selected) (Desc:219-242): active = allOptionStrings(selected); first ruleset (file order) with non-empty
  optionSettings ALL contained in active; else -1. Settings need not cover all categories.
  It is called only inside metadata filtering (so only if the file has "(metadata"), only when ruleset index <0, and the result is
  stored into the caller's UserSelections.
- Because it goes through allOptionStrings, a non-empty selection on a game WITHOUT options throws UnusedOptionException here (if the
  file has metadata): not reverted to defaults as in 5.1, the compile FAILS with "Could not expand. ...". Without metadata: ignored.
- Asterisks on rulesets do not pick the default: in 6 finished games the first starred ruleset is not the auto-selected one
  (e.g. Pente Grammai, Dabuda), and 4 games with rulesets match none by default (Komikan, Medio Emperador, Garrisons, Mbenga
  Alignment Game): index stays -1, so every `(useFor "Ruleset/..")` block is dropped for them.
- Game.getRuleset() (Core/src/game/Game.java:3832-3843) uses a DIFFERENT rule: first ruleset with settings whose
  allOptionStrings(settings) EQUALS the full active list (so categories a ruleset does not mention count at their defaults), else
  null. Used by the Mining tools and QR code naming, not by compile or play.
- Player menu (PlayerDesktop/src/app/menu/MainMenu.java:1284-1345, MainMenuFunctions.java:1559-1645): shows rulesets with non-empty
  settings whose heading does not contain "Incomplete". Variations are only a submenu: picking one selects that OPTION like any other
  option click (replace the entry with the same text before the last '/', append, then autoSelectRuleset on the new selection);
  nothing enforces that the result stays inside the ruleset.
- Loading a ruleset by name (GameLoader.java:54-72, 183-201): compile once with defaults, find first ruleset whose heading equals name,
  recompile with selected = its optionSettings (ruleset index left undefined -> auto-select, which could land on an EARLIER ruleset
  with a subset of settings; measured: never happens for the 546 rulesets with settings in the finished games). Unknown name: print
  error, load defaults. The Player UI instead sets index AND settings (Player/src/app/utils/GameUtil.java:237-260). Rulesets with empty settings are "unimplemented/hidden"
  (GameLoader.allAnalysisGameRulesetNames skips them).

## 7. Defines

### 7.1 Sources
- In-file `(define "Name" body)`.
- Known defines: every *.def under Common/res/def/** (164 files; classpath "def/"). KD:78-203. Each file is read as
  lines+"\n" and passed to interpretDefine: only the first "(define " clause counts (leading `//` doc lines ignored); comments
  inside the body are kept until the post-expansion removeComments. Key = the tag INSIDE the file, not the file name
  (equipment/board/CrossBoard.def defines "StarBoard" and StarBoard.def defines "CrossBoard"). No duplicate tags; all uppercase.
- AI defines: Common/res/def_ai/<GameName>_ai.def (section 7.5).
There is no parameter declaration: parameters are just #1, #2.. in the body.

### 7.2 interpretDefine (Ex:800-863)
c=indexOf("(define "); cc=match (error "Could not close '(define ...' in '..'."); desc = inside (without outer parens) trimmed.
Scan for the 2nd '"' (error `Badly formed '(define "name"...' in '..'.`). tag = first quoted token INCLUDING the quotes
(e.g. `"StepToEmpty"`). body = desc after the 2nd quote, trimmed (may be empty).
extractDefines (Ex:765-791): while s contains "(define " : interpret, append to list, delete clause. `(define` followed by
newline/tab is not recognised.

### 7.3 Expansion driver (Ex:635-758)
```
aiDef = loadKnownAIDefine(input)
loop:  t = pass(s)
       if t == s: break
       s = t; if ++n > 1000 or len(s) > 1_000_000: error "Suspected infinitely recursive define."

pass(s):
  (s, local) = extractDefines(s)        // local list in file order; only this pass knows them
  do:
     did = false
     repeat: for def in local (order): if s.contains(def.tag): s = expandDefine(s, def)     until a full sweep expands nothing
     meta = ""; c = indexOf("(metadata"); if c>=0: meta = s[c..=matchingBracket(s,c)]; s = s[0..c]
                                       // QUIRK: any text AFTER the metadata clause is discarded here
     repeat: for def in KNOWN (HashMap order): if s.contains(def.tag): s = expandDefine(..)   until a full sweep expands nothing
     s += meta
     if aiDef && s.contains(aiDef.tag): s = expandDefine(s, aiDef)
  while did (any expansion in this iteration)
```
- "Expands" = at least one non-protected occurrence replaced, even if the text ends up identical. The two sweeps and the outer do loop
  have NO iteration or length limit. Java HANGS FOREVER (measured) on bare cycles: `(define "A" "A")`, `(define "A" "B") (define "B" "A")`,
  `(define "A" ("B" #1)) (define "B" ("A" #1))`. "Suspected infinitely recursive define." cannot catch these. Rust must bound the sweeps.
  A self-call inside its own body (`(define "A" (x "A"))`) does hit the 1000 limit of 7.4.
- An unclosed "(metadata" throws here (substring(c,0)), so the friendlier message of 9.1 is unreachable.
- In-file defines override known ones (all expanded first) and DO apply inside metadata. Known defines do NOT apply inside
  metadata. In-file duplicate names: the first one in the file wins (10 repeated names in the finished games).
- Unused definitions are simply deleted.

Known-define iteration order = Java HashMap<String,_> order: bucket = (h ^ (h>>>16)) & 255 where h = String.hashCode of the tag
WITH quotes; within a shared bucket, insertion order. When run from a jar (the release and our reference) insertion follows the
SORTED full path of the .def files (FileHandling.java:401; `/def/equipment/..` before `/def/rules/..`); from loose class files it is
raw directory-listing order. Read back from the reference jar's real map ({} = shared bucket, in iteration order):
{TableTracksOpposite,StepOrthogonalToEmpty} AlquerqueBoardWithBottomAndTopTriangles SameTurn IsPhaseZero RemoveAnyEnemyPiece
LWalk HopCapture {NoEnemyOrOnlyOne,ThreeMensMorrisGraphWithLeftAndRightTriangles} DoubleStepForwardToEmpty
{TableTracksSameDirectionOppositeCorners,AlquerqueGraph} StepToEnemy HandEmpty HopSequenceCapture NoMovesP1NoPiecesP2
NoMovesLossAndLessNumPiecesPlayerLoss BeforeAfterCentreSetup {HopCaptureDistance,SlideCapture,KnightWalk} CaptureAll
{HopOrthogonalSequenceCapture,BottomTopSetup} NoPieceOnBoard ChessKing HopRotationalCapture
BackgammonTracksSameDirectionOppositeCornersWithBars2 {LastDirection,AlquerqueBoardWithBottomTriangle}
ThreeMensMorrisBoardWithLeftAndRightTriangles NoMoves SingleGroupWin {HandOccupied,ShogiGold}
{StarBoard,ReplayNotAllDiceUsed} StepForwardToEmpty ReachWin {DrawIfNoMoves,ForEachNonMoverNoMovesLoss}
{ChessPawn,GiraffeWalk} HavingLessPiecesLoss ReplayIfCanMove StepDiagonalToEmpty IsTopLevel
{CustodialCapturePieceType,ReplayIfLine3} {LascaGraph,MancalaByScoreWhen} {FillWin,LeapToEmpty} OppositePitTwoRows IsPieceAt
FortyStonesWithFourGapsBoard MisereBlockWin EncloseCapture LascaBoard LeapCapture CaptureAllTeam ChessQueen
HopCaptureDistanceNotAlreadyHopped HasFreedom BackgammonTracksSameDirectionOppositeCornersWithBars InterveneCapture
{StickDice,CrossGraph} ForEachPlayerNoPiecesLoss WhiteCellsSetup StepBackwardToEmpty
{AlquerqueBoardWithEightTriangles,HopOrthogonalCapture,StepStackToEmpty} Checkmate NineMensMorrisBoard CustodialCapture
{BackgammonBoard,NoMovesLossAndNoPiecesPlayerLoss,HopDiagonalCapture} BackgammonTracksSameDirectionWithHands
{IsFriendAt,HittingCapture} CrossBoard {IsSingletonStack,BackgammonTracksWithHands} EscapeTeamWin
{IsEnemyAt,PachisiBoard,RollEachNewTurnMove} {AllOwnedPiecesIn,BlackCellsSetup} {IsNotOffBoard,TableBoard,Line3Win}
AlquerqueBoardWithFourTriangles DominoWalk HopRotationalSequenceCapture TableTracksOpposite2 {ChessRook,HopAllPiecesToEmpty}
ChessKnight ChessBishop IsEmptyOrSingletonStack StepForwardsToEmpty HopFriendCapture NewTurn
{BackgammonTracksWithBar,PieceTypeReachWin} DieNotUsed HopRotationalSequenceCaptureAgain HittingStackCapture
{AlquerqueGraphWithBottomTriangle,MoveToEmptyOrOccupiedByLargerPiece} NoMovesP2NoPiecesP1 HopOrthogonalSequenceCaptureAgain
HopSequenceCaptureAgain EscapeWin TableTracksOppositeWithHands2 HopStackEnemyCaptureTopDistance
HopDiagonalSequenceCaptureAgain TableTracksSameDirectionWithHands OccupiedNbors {IsInCheck,SurroundCapture}
{IsSingleGroup,BlockWin,TWalk} HopDiagonalSequenceCapture TwoPlayersNorthSouth BackgammonTracks {LastDistance,StepToEmpty}
IsPhaseOne {ThreeMensMorrisBoard,BackgammonTracksSameDirectionWithBar} IsNotEndTrack KintsBoard PromoteIfReach
{IsEndTrack,BackgammonTracksSameDirectionOppositeCorners} RollMove NoSites
{IsEmptyAndNotVisited,OppositeOuterPit,StepRotationalToEmpty} OppositePit ForEachPlayerNoMovesLoss
TableTracksOppositeWithHands AlquerqueBoard {AlquerqueGraphWithFourTriangles,PhaseMovePiece} StepToNotFriend
{LastHoleSowed,ReplayInMovingOn} AlquerqueGraphWithBottomAndTopTriangles HopStackEnemyCaptureTop DraughtsEquipment
RemoveAnyEnemyPieceNotInLine3 IsOffBoard HopInternationalDraughtsStyle {NextSiteOnTrack,HopOnlyCounters}
Order can matter only where one bare define expands into several tokens used inside another's arguments, or a define drops/duplicates
args. MEASURED on the finished games with the default choice, every single option item and every ruleset (6,206 selections): fully
reversing the order gives identical text every time, and no define error occurs. Rust may use any fixed order; copy this one to be safe.

### 7.4 expandDefine (all occurrences of one define) (Ex:869-955)
```
L = len(tag); c = 0; it = 0
loop:
  if ++it > 1000: error "Define has more than 1000 expansions '..'."     // so >=1000 hits (incl. protected) fails
  if len(s) > 1_000_000: error "Define has more than 1000000 characters '..'."
  c = s.indexOf(tag, c+1); if c<0 break            // an occurrence at index 0 is never found
  if protected(s, c): continue
  cc = c+L-1
  if s[c-1]=='(':  c--; cc = matchingBracketAt(s,c)   // error "Failed to handle parameter in define '..'."
  call = s[c..=cc].trim()
  args = extractDefineArgs(call)
  e = substitute(def.body, args)
  record instance in description.defineInstances[tag]   // NOT only diagnostic, see below
  s = s[..c] + e + s[cc+1..]
remove every "<DELETE_ME>" from s
```
- The tag is the quoted name, so ANY string literal equal to a define name is replaced (piece/phase names included), bare or called.
- `("Name" a b)` is a call with args only if '(' is immediately before the quote; `( "Name" a)` replaces only the quoted name.
- After replacing, search resumes at c+1, so occurrences inside the inserted text are expanded in the same call, except one starting
  exactly at c (a body that begins with its own quoted tag, bare call): that waits for the next sweep.
- defineInstances (keyed by tag with quotes) is read by Game.computeBooleanConcepts (Core/src/game/Game.java:2023-2111): expanding a
  KNOWN board define (AlquerqueBoard.., ThreeMensMorris.., NineMensMorrisBoard, StarBoard, CrossBoard, CrossGraph, KintsBoard,
  PachisiBoard, FortyStonesWithFourGapsBoard) sets the matching board Concept. An in-file define of the same name does not
  (isKnown=false). Concepts only, no effect on moves.
- protected(s,i) (Ex:1119-1167): from i-1 walk back over non-token chars, then collect the token-char run (note '"' is a token
  char). If the run reaches index 0 (nothing before it) -> false. True iff token is exactly `game`, `match` or `instance`.
  (`subgame`, `phase` etc. are NOT protected.) Game titles that equal define names are thus safe.

extractDefineArgs (Ex:959-1056):
```
str = call.trim(); if str[0]=='(' : str = inside its matching bracket (error "Failed to read bracketed clause '(...)' from '..'.")
skip the first whitespace-delimited word (the label); if nothing left: []
str = rest.trim()
while str non-empty:
  if str[0] is ( { [ <  : end = matchingBracketAt(str,0)+1      (error "Failed to read bracketed clause from '..'.")
  elif str[0]=='"'      : end = matchingQuoteAt(str,0)+1        (error `Failed to read quoted clause '"..."' from '..'.`)
  else: scan to whitespace; if a ':' is followed directly by an open bracket, end = that bracket's match+1 (error
        "Failed to read bracketed clause '{...}' from '..'.") and stop.  (':' as last char of str -> exception)
  args += str[0..min(end,len)]; str = str[end..].trim()
```
- "Skip first word" means a define name containing spaces leaks its tail words as args (`("Ankh Waset Site")` -> args
  [`Waset`, `Site"`]; only 2 corpus games have spaced names).
- `name:"two words"` is split at the space (leaving an odd quote in each half, usually a "Couldn't close clause" error later);
  `name:value` is one arg; `name:(..)`/`name:{..}` one arg.
- A bare (unbracketed) occurrence has no args, unless the name has spaces: bare `"My Def"` gets the one arg `Def"`.
- The label ends at WHITESPACE only: `("A"(a b) c)` skips `"A"(a` and yields args [`b)`, `c`].

substitute (Ex:1058-1108):
```
e = body
for n in 0..<20:
  m = "#" + (n+1); if !e.contains(m): break          // QUIRK: a gap stops everything: body using #2 but not #1 is untouched
  while e.contains(m):
     (more than 1000 iterations -> "Define has more than 1000 expansions '..'."; len>1e6 -> "...characters")
     i = e.indexOf(m)
     a = (n < args.len && args[n] != "~") ? args[n] : "<DELETE_ME>"
     e = e[..i] + a + e[i+2..]                       // always removes exactly 2 chars
     if a[0]=='#': break                             // QUIRK: other occurrences of m then remain
```
- "#1" also matches the prefix of "#10".."#19" (and of hex colours like "#1a2b3c"): `#10` -> arg1 followed by "0".
  Args 10+ only work if no earlier marker is a prefix, i.e. effectively never.
- Text inserted by arg k is visible to later markers (k+1..) and, if it contains the same marker not at position 0, loops to the limit.
- Extra args are ignored; missing args and a literal `~` arg become <DELETE_ME>, removed after the define's sweep. `name:~` is NOT
  the placeholder (stays literally). A `~` written directly in game text that is not a define arg stays and later fails as a token.
- Deleting a named value `if:#1` leaves `if:`; see cleanUp/tokeniser effects (section 9).
All 164 known defines use a gap-free #1..#k set.

### 7.5 AI define (Ex:1174-1274)
Only if the INPUT of expandDefines contains both "(ai" and "_ai". aiName = gameName(input); if `_ai"` occurs, aiName = text from
the preceding '"' up to "_ai" (may name another game). Load def_ai/<aiName>_ai.def (form `(define "Chess_ai" ...)`, processed
like a known define). If absent: a define `"<aiName>_ai"` with empty body + warning
"Failed to load AI define specified in metadata; reverting to default AI." It is expanded only in step 3 of a pass (so normally
inside metadata). Affects only AI metadata.

## 8. Ranges

### 8.1 Number ranges (Ex:1282-1354) — applies everywhere incl. strings and metadata
```
if !contains "..": return
ref=1; inBr=false
while ref < len-2:
  '[' at ref sets inBr, ']' clears it
  if !inBr && s[ref..ref+1]==".." && digit(s[ref-1]) && digit(s[ref+2]):
     m = digit run ending at ref-1; n = digit run starting ref+2 (parseInt; overflow throws)
     if |n-m|>1000: error "Range exceeded maximum of 1000."
     sub = " " + every integer strictly between m and n, each followed by " " (step +1 if m<=n else -1)
     s = s[..ref] + sub + s[ref+2..]; ref += len(sub)
  ref++
```
`1..4` -> `1 2 3 4`; `5..2` -> `5 4 3 2`; `3..3` -> `3 3`; `1..3..5` -> `1 2 3 4 5`; `-3..3` -> `-3 3` (sign ignored: m=n=3).
'[' / ']' exactly at index 0 are not seen.

### 8.2 Site ranges (Ex:1360-1446): form is `"A1".."C3"` (two quoted strings)
Same scan/bracket rule; match when s[ref..]==".." and s[ref-1]=='"' and s[ref+2]=='"'.
c = previous '"' before ref-1; strC = between; strD = next quoted content.
If len<2 or first not a letter: error `Bad 'from' coordinate in site range: ..` / `Bad 'to' ...`. col = upper(first)-'A';
row = parseInt(rest) (so two-letter columns throw).
sub = for m in fromCol..=toCol: for n in fromRow..=toRow: `"Xn" `  (column outer loop; reversed ranges give nothing;
letters are consecutive, 'I' is NOT skipped). Replace s[c..=closing quote of strD] with sub.trim(); ref += len(untrimmed sub); ref++.
QUIRK (checked against the real class): the scan resumes len(strC)+4 chars past the end of the inserted text, so a following range
whose ".." starts earlier than that is NOT expanded: `"A1".."A3" "B1".."B3"` (one space) leaves the second, two spaces expand it;
after `"A10".."A12"` even two spaces are not enough. '[' and ']' in the skipped stretch are not seen either. No finished game
leaves a ".." behind.

## 9. Metadata extraction, cleanUp, tokenising

### 9.1 extractMetadata (Ex:1456-1504)
c = indexOf("(metadata"); none -> no metadata (description.metadata stays null). cc = match (error
"Failed to close '(metadata' in '..'."). meta = clause; filtered by useFor; stored; game text = s[..c] + s[cc+1..].

### 9.2 useFor filtering (Ex:1510-1700)
Forms: `(useFor "Heading/Item" body..)`, `(useFor "Ruleset/Name" body..)`, `(useFor { "A/x" "B/y" } body..)`.
```
if ruleset<0: ruleset = autoSelectRuleset(selected) (stored if >=0)
active = allOptionStrings(selected)
while (i = indexOf("(useFor ")) >= 0:
  end = matching ')'      (error "Failed to close '(useFor' in '..'.")
  q = next '"' from i     (error "No quote after '(useFor' in '..'.")
  b = next '{' from i
  if b exists and b<q:  region = (b+1 .. matching '}')  (error "Failed to close curly bracket '{' in '..'."); R = index of '}'
  else: close = next '"' after q, skipping quotes preceded by '\' (error "Failed to close quote after '(useFor' in '..'.")
        region = q..=close; R = close+1
  required = every quoted string in region (quote preceded by '\' skipped)
  for r in required: if not (optionExists(r) or some ruleset.heading==r):
        error "Metadata has option requirement for option or ruleset that does not exist: R"
  fail = exists r: r not in active && (ruleset<0 || rulesets[ruleset].heading != r)      // AND semantics
  if fail: delete s[i..=end]
  else:    delete s[end] (the closer), then delete s[i .. R+1)      // R+1 exclusive
```
QUIRK: in the single-string form one extra character after the closing quote is removed (normally a space/newline), whatever it is:
`(useFor "H/A"(info "x"))` becomes `info "x")`. The `{..}` form removes exactly through '}'.
Text before the first quote is not looked at, so a `{` anywhere before the first `"` selects the braces form.
Only the currently selected ruleset index can satisfy a ruleset heading. Nested useFor handled by the loop.

### 9.3 cleanUp (Ex:160-192) — game text only
Replace "\n","\r","\t" with " "; collapse all runs of spaces to one; " )"->")", "( "->"(", " }"->"}", "{ "->"{";
repeat ": "->":" until none. ALL of this also applies INSIDE string literals. Then handleDoubleBrackets.
(cleanUp is also used by the reconstruction path.)

handleDoubleBrackets (Ex:279-320): while s contains "((": c = first; cc = matchingBracketAt(s,c) (error "Couldn't close clause
'..'."); if s[cc]==')' && s[cc-1]==')': delete s[cc] and s[c] (the OUTER pair); else error
"Opening bracket pair '((' in '..' does not have closing pair.".
QUIRK: only the two final chars are checked, so `((a) (b))` loses its outer parens -> `(a) (b)`. Strings containing "((" are
processed too.

clip(str,max) (Report.java): len<max ? str : str[..max-3]+"...". Report ignores duplicate error messages.

### 9.4 TokenForest / Token (Common/src/main/grammar/{TokenForest,Token}.java)
populate: empty -> "Empty string in TokenForest.populate().". str=trim; while '(' present: c=first '('; cc=match (error
"Couldn't close clause '..'."); tree = Token(str[c..]) ; str = str[cc+1..].trim(). Text outside top-level "( )" is dropped.
Only the FIRST tree is compiled (compileTask builds one Token from the whole string; decompose stops at the first clause).

Token = {name?, label?, open/close, args}. type: '(' ')' with name = Class; '{' '}' = Array; no brackets with name = Terminal; else null.

decompose(str) (Tok:177-273):
```
str = trim; empty -> error "Can't decompose token from empty string."
if isName(str): label = chars before first ':'; str = (rest after ':').trim()
if str[0]=='"': name = string (below); done
if '(' : cb=match (error "No closing bracket ')' for clause '..'."); inner = str[1..cb]
         name = leading isTokenChar run of inner; argsString = inner[(len(name)+1)..].trim()
                // QUIRK: exactly ONE terminating non-token char is consumed with the name, even if it is '(' '{'
                // so `(foo(bar))` -> foo, bar + "Empty substring" error. `( foo a)` -> name "" (type is still Class), args foo a;
                // cleanUp prevents this in game text but not in metadata
         if inner empty ("()"): name=null (type null)
if '{' : cb=match (error "No closing bracket '}' for clause '..'."); argsString = inside
else   : terminal: name = leading token-char run (rest ignored)
if argsString != null: handleArgs
```
String name (consumeString, Tok:473-511): `"` + chars up to the first '"' not preceded by '\' + `"`; each `\"` becomes `'`
(backslash removed, quote replaced by apostrophe). Other backslashes kept. Newlines kept (metadata).

handleArgs(str) (Tok:277-469):
```
while str.trim() non-empty:
  c = 0; if isName(str): c = index after ':'
  if c >= len: warning `Named arg with no value "x". Null arg to define?`; break
  ch = str[c]
  '"': end = next '"' with str[end-1] != '\' (error `No closing quote '"' for token arg '..'.`); push Token(str[..=end]); str = str[end+1..]
  '{' / '(': end = match (error "No closing bracket '}'/')' for token arg '..'."); push Token(str[..=end]); advance
  other non-space: cc = c; while tokenChar(str[cc]) cc++
        if cc==0: error "Empty substring from '<clip20 of whole argsString>'. Maybe a wrong bracket type '}'?"; return
        push Token(str[0..cc]); advance
        // cc==c>0 (label followed by a non-token char, e.g. newline or ','): Token("name:") throws StringIndexOutOfBounds
  ' ': str = str[1..]                      // removes the FIRST char of str, so "name: next" is eaten letter by letter until the
                                           // label is gone: result is the unlabelled arg `next`, no warning
finally remove args whose type() is null (e.g. "()")
```
A space or newline after ':' survives only in metadata (cleanUp removes it from game text); no finished game has one there.
No whitespace needed between args. ',' '\'' '[' etc. give the "Empty substring" error. '<' and '>' are token chars.

Effects of a deleted named value (label left without value):
- before ')' or '}': cleanUp turns "x: )" into "x:)", then "Named arg with no value" warning, label dropped silently.
- before another arg: cleanUp's ": "->":" glues the label to the next arg ("if: then:(y)" -> "if:then:(y)"), which tokenises as two
  args `if:then` and `:(y)` (label "") and normally fails to parse; "if: 5" silently becomes `if:5`.

format (Tok:583-828): `expanded` is a pretty-print of the trees (label: , open, name, args separated by " ", arrays get a
trailing space) with line wrapping at 78 columns; re-tokenising it yields the same tree (measured, 1,296 of 1,296, each a single tree) (strings already contain ' instead of \").
You only need the tree. Game.noPieceOwnedBySpecificPlayer (Core/src/game/Game.java:3970) string-scans `expanded` for "(piece"; its only
caller is the manual generator (PlayerDesktop MoveComparison.java:27), not play.

### 9.5 Metadata text
The metadata string is tokenised directly (`new Token(metadata)`, Compiler.java:498), with original whitespace/newlines inside
strings, ranges expanded, `\"` -> `'`. No cleanUp. If absent/empty (or null tree type) a default Metadata() is used
(Compiler.java:264-291). A non-null metadata that fails to compile is a normal compile error path.

## 10. Checks after expansion (Pa:185-322), in this order, with allowExamples=true in the compile path
Reached only when the Expander reported no error, so a bracket error normally surfaces as an Expander message (e.g. "Couldn't close
clause '..'." + "Expander can't tokenise the game description.") and checks 3 and 5 mostly speak after a swallowed exception.
1. raw null/empty: "Could not expand empty game description. This message was brought to you by Dennis." Unreachable in practice: ""
   already failed with "Empty string in TokenForest.populate()." + "Expander can't tokenise the game description.".
2. (allowExamples=false only) checkVersion: warnings only (no version / newer / older); errors "Couldn't find version string in
   (version ...) entry." / "Couldn't close version string in (version ...) entry.". Uses major*1e6+minor*1e3+patch.
3. On raw with comments removed and truncated at first "(metadata" (trimmed):
   - odd number of '"' (escaped ones count): `Mismatched quotation marks '"'.`
   - counts of ( vs ) then { vs } (plain char counts, strings included): "Missing an open bracket '('." /
     "Missing N open brackets '('." / "Missing a close bracket ')'." / "Missing N close brackets ')'." ; same with "brace(s)" '{' '}'.
4. expanded==null: "Could not expand. Check that bracket pairs '(..)' and '{..}' match."
5. Same quote and bracket counts on expanded.
6. (allowExamples=false only) any '<' followed by a name char: "Option tag <..> not expanded."
7. No token tree: "Couldn't generate token tree from expanded game description."
8. Symbol matching for every node (depth-first pre-order; continues after errors): no grammar symbol ->
   "Couldn't find token 'x'." (+ " Maybe missing bracket '(x ...)'?" if it starts lowercase) or
   "Couldn't find ludeme class for token 'x'." (arrays exempt). Lowercase constants only warn. Stop if errors.
9. If text contains "(game" or "(match": checkStrings (10.1).
10. Grammar parse of the tree (10.2).
Compiler turns any report errors into one exception message: errors each + "\n", then "Warning: w\n", "Note: n\n".

### 10.1 checkStrings (Pa:527-774), on expanded text
numPlayers: first "(players" clause: count "(player" (not "(players") inside; if 0, parse first space-separated word after
"(players " as int, else error "Couldn't extract player count from '..'." (unused otherwise; a missing ')' -> "No closing
bracket for '(players ...'.").
known = map hashCode->string, initially Player Board Hand Ball Bag Domino.
For each (prefix, firstOnly) scan every textual occurrence of prefix (substring match), take its bracket clause, add quoted
strings that are not coordinates (firstOnly: just the first such):
 (game T, (match T, (subgame T then (subgame F, (players F, (equipment F, (phase T, (vote T, (move Vote T, (is Proposed T,
 (is Decided T, (note T, (trigger T, (is Trigger T, (trackSite F, (set Var F, (var F, (remember F, (set RememberValue F,
 (values Remembered F
Then for every string s in the whole text (after each, resume 2 chars past the closing quote): skip coordinates; accept if
equal to a known, or (one contains the other and |len difference| <= 2) for any known (e.g. "Pawn1" ~ "Pawn"). Else error
"Could not match string 's'. Misspelt define or item?" (first only). "Couldn't close string: ..." if unclosed.
An empty string "" reaching this throws (isCoordinate) -> compile fails.

### 10.2 ParseItem.parse (Common/src/main/grammar/ParseItem.java:190-510) (boolean validation only)
- Terminal: ok if any instance without clauses is compatible with expected symbol.
- Array: every element parses with the same expected symbol (stop at first failure).
- Class: for each compatible instance, each clause in order; reject if nargs > clause slots; try every slot bitmask `seed`
  ascending 0..2^slots with popcount==nargs that covers the mandatory set: unfilled slots must be optional or in an @Or group;
  at most one filled per Or group; label rule: both absent, or both present and equalsIgnoreCase; recurse with slot symbol.
  First success wins.
Errors at the deepest visited-but-failed depth: "Unexpected syntax 'clip24' in 'clip32'." (root: "Unexpected syntax 'clip32'.").

## 11. Subgames / matches and name lookup
After compiling a (match ...), each (subgame "Name" "OptionString"?) is loaded by name "Name.lud" with selected =
[OptionString] or [] (GameLoader.java:149-160, 439-461). OptionString is a "Heading/Item" string; unknown -> defaults if that game
has options, compile failure if it has none (6.3).
loadGameFromName(name): try resource /lud/name; else scan listGames() (all .lud under lud/, sorted, excluding paths containing
lud/bad/, lud/bad_playout/, lud/wishlist/) for lowercase path endsWith lowercase name: first whose basename equals it exactly,
otherwise the shortest path.

## 12. What to watch (corpus facts)
~1060 of 2200 .lud files use defines, 874 options, 489 rulesets, 96 ruleset variations, ~210 numeric ranges, 6 site ranges,
~1000 _ai references, 108 useFor, ~140 use `~`. (Counts include test/experimental folders.)
Measured with the reference jar over the 1,296 finished games, default choice: no expansion errors, no expansion warnings; all have
metadata; none has text after the metadata clause, "((" or "( " or a label followed by whitespace in its metadata, an item without
arguments or with fewer arguments than tags, an empty category, a duplicate full option heading, a gap in #n parameters, or an
unexpanded marker left in the game text. 484 have options, 3 reuse a tag (Gavalata <Num>, Ceelkoqyuqkoqiji <Row>, Theseus and the
Minotaur <Minotaur>), 55 in-file defines replace a known one, 2 defines have a space in the name (Senet, Rascals). 546 rulesets have
settings, 69 have none; every setting names a real option.
