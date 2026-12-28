# Speed: what makes it fast, and what has to stay true

Numbers are instructions retired, because times on a busy Mac mean little: M is a million, G a thousand million. The builder of this work saw 26 G a second in chess and 20 G in Dai Seireigi on an idle Mac, so 50 ms would be 1,000 to 1,300 M. The review never had an idle Mac: it saw 10 to 12 G a second.

## What was gained

`ludii score`, every recording played by the rules and again by touch, with the check of every scene. Before is `rules-merge` without this work, on 25 December. After is `0af663e7`. Both draw and check the same things, and lose nothing.

| Work | Before, G | After, G |
|---|---|---|
| All 1,296 games | 24,011 | 10,437 |
| Skirt | 1,190 | 67 |
| Mini Wars | 833 | 180 |
| Tai Shogi | 734 | 258 |
| Kriegspiel (Chess) | 574 | 325 |
| Pagade Kayi Ata (Sixteen-handed) | 473 | 255 |
| L'attaque | 463 | 115 |
| Labirintus | 376 | 258 |
| Poprad Game | 278 | 211 |
| Russian Fortress Chess | 236 | 166 |
| Rithmomachia | 215 | 67 |
| Xiangqi | 82 | 25 |
| Quoridor | 53 | 33 |

The four largest were not measured again with the old program. An earlier comparison, `7f6dae9` with `ecea537`, had a display check that looked for less: Dai Seireigi 4,792 → 823 G, Taikyoku Shogi 1,177 → 561, Samurai Sudoku 996 → 410, Latin Square 656 → 192. Now they take 792, 641, 412 and 189 G.

What is left in Labirintus, Pagade and the like is the check of the scenes, not the rules.

In one random game of each of the 1,296, the longest turns were Trax 760 M, Quoridor 598 M, Dai Seireigi 585 M, Buffa de Baldrac 570 M, Samurai Sudoku 495 M and Gyre 306 M. At 20 G a second that is under 40 ms, and on the busy Mac it was 45 to 112 ms. Before, the recordings of six games had turns over 1,000 M, and Dai Seireigi one of 3,053 M. The longest turn of a recording was not measured again.

| Aim on an idle Mac | Before | Now |
|---|---|---|
| Legal moves of chess under 100 µs | 96 µs, busy | 46 µs, busy |
| A random playout of chess under 10 ms | 34 ms, busy | 16 to 22 ms, busy. It takes about 250 M, so 10 ms needs 25 G a second |
| A random playout of Tic-Tac-Toe under 20 µs | 18 µs, busy | the same |
| No turn over 50 ms | up to 3,053 M | up to 760 M in random games |
| The computer stops within 100 ms | up to 280 M between two looks at the cancel flag | up to 26 M, about 1 ms |

Busy means a load average of 65 to 300 on 10 cores. Nothing was measured on an idle Mac or on an iPhone.

## Looking ahead in place

`Context::ahead` does not copy the game. It marks where it is, lets the closure change the position itself, and puts back what was overwritten. One rule holds everywhere: **keep the old contents of a unit before writing to it**. There is no inverse for each of the 46 effects, because effects leave traces that Java forgets to clear, and the order of the piece lists decides the order of the moves. Old contents bring both back exactly.

One small type does the work, `Kept<T>` in `state/kept.rs`: the items, the overwritten items with their places, and one mark for each look ahead under way. `edit(at)` is the only way to write. `begin`, `back` and `settle` work like brackets. It reads as a slice.

| What a move can change | What is kept |
|---|---|
| Piece, owner, count, state, rotation, value of a flat site | The slot, in `Kept<Slot>` |
| Sets of empty, playable and hidden sites; open values of a puzzle | The 64-bit word |
| A stack, with its hidden information | The whole stack |
| Piece lists | The whole list of that piece, so that its order returns |
| Counts along tracks | The count |
| Mover, next, counters, temporary value, pot, trump | A plain copy, a few numbers |
| Dice, remembered values, notes, votes, visited sites, pieces to remove, player flags and teams | A pointer, `CopyOnWrite`. The first write copies what it points to |
| Pending values, scores and ranks | A copy, with pointers to the long lists |
| History of moves and of position keys | Their length. `Log::cut` shortens them |
| Keys of this turn | A copy |
| Position keys | Nothing, they are worked out from the contents. A stored key is among the remembered values |
| Random generator | Nothing. The look ahead gets a copy, made when it first asks for a number |
| Variables of the rules (`from`, `to`, `site` ...) | A clone |
| Tally, starting sites, puzzle variables, length of the setup, costs, phases | Nothing, only the start of a game writes them |

What always holds:

1. Only `Context::ahead` and `Context::try_out` call `begin` and `back`. They take `&mut self`, and the closure cannot leave early.
2. `try_out` is for the places where Java makes a move on the game itself and takes it back imperfectly. It uses the same brackets: `Play::keep_traces` first works out what Java leaves behind, and what is left stays because `settle` keeps it out of what `back` restores. There is no second way of going back.
3. The items of `Kept` are private and their number never changes, so a write that is not recorded does not compile. No list is replaced while a game is played.
4. A copy of a position has the present contents and can go back like the original.
5. Nested looks ahead are nested brackets. The inner one goes back to its own mark, and the outer one finds everything as it left it.
6. Budget empty or cancelled half way: rules return early with what they have, so the closure ends normally and everything is taken back. Work spent stays spent. `budget.check` then throws the result away.
7. `Game::go_on` works on one copy for the whole turn and stores it only on success, so an error leaves the trial alone.

## Leaving out what does not matter

A rule is often asked about one site: does any move go there, is it in this set? Then it can leave out the rest. `Purpose` says why moves are wanted, `Moves::moves_to` and `Sites::contains` pass the site on, and a table of the sites in line rules out most sliding pieces at once.

Leaving something out can still be seen, so the short ways have limits:

- **Random numbers.** Rules that draw some have to be asked in full. `Context::can_skip` is true only in a game without chance, or while looking for a threat, where Java's numbers go nowhere.
- **Variables that Java forgets to put back**, such as `(to)` after a hop or the last `(level)`. A later condition can read them. So a hop follows all its lines if its test asks where another line went, and a move between sites looks at all destinations if its start, its count or its set of destinations asks where the last one was. `asks_where_to` finds such rules when a game is built.
- **Rules that leave something behind themselves.** `(forEach Level ...)` in what follows from a step leaves `(level)` at the last level, whichever site was asked about. `rules/traces.rs` lists the constructs that do so. A rule or set with one of them inside is always worked out whole, and so is one that asks for the rules of pieces or regions that have one.
- **Puzzles.** Only if all constraints hold before a value is tried can it be enough to look at the lists that its variable is in.
- **Named regions.** For Java, `(is In x (sites P1))` sees a region that can change as it is now, but a region inside another set as it was at first.

A build with debug assertions checks all this by itself, in all tests: `Context::rehearse` does the same thing the long way first, also for the pieces that are passed over because they are not in line, and `is_as_rehearsed` compares the answer, the position, every variable and the next random number.

What is kept while a position does not change:

| What | How long |
|---|---|
| The steps from each site of a walk, `KnownSteps`, if they never ask for `(site)` | While one filter goes through its sites, or one rule through its destinations. `forget_what_is_known` ends it where a question changes the position, as `(can Move ...)` does with visited sites |
| How long the turn can go on after each move, `Rests` | From `(max Moves ...)` until `rest_of_turn` asks for the same moves while the variables are the same |
| Which puzzle variable has a new value | From a value to the check of the constraints on it |
| The scene | Until the revision or the preferences change |
| The pictures of pieces | As long as the `Painter`, 4,096 at most. Their keys say what went into them |

## What was built

| Commit | Change | Measured |
|---|---|---|
| `b347aba` | Paint a scene once per change | Touch 9,508 → 4,933 G in 1,294 games, in the trial version |
| `692b84b` | Keep the pictures of pieces | 4,933 → 3,586 G, in the trial version |
| `53fcb82` | Tell every rule which site matters | Xiangqi 5.8 → 2.0 M a turn, Dai Seireigi 463 → 321, in the trial version |
| `38ac775` | A table of the sites in line | Chess 1.50 → 1.08 M a turn, in the trial version |
| `6802f47` | Look ahead in place | Chess 1.08 → 0.76 M a turn, Tai Shogi 49 → 33, in the trial version |
| `d33d3c8`, `8825edc` | Puzzles: check only the constraints on a new value, and read open variables as 0 | Samurai Sudoku 570 → 412 G for the second part |
| `af07711` | Work out each step of a walk once | Skirt 1,434 → 65 M a turn, in the trial version |
| `ee08fb6` | Build up a move from its parts in one pass | The longest stretch without a look at the cancel flag was here, 280 M in Throngs. Now 13 M |
| `1e96890` | Keep the places of the moves to pick from | Kriegspiel (Chess) 507 → 307 G |
| `6d6f230` | Ask about one site where nobody can tell the difference | Rithmomachia 159 → 49 G, Mini Wars 521 → 229 G, with the steps before |
| `819bea2`, `ecea537` | Follow only the lines that lead to the site | Dai Seireigi 1,201 → 823 G for the second part |
| `ce5b03c` | Hash each slot in one go | Poprad Game 249 → 189 G, with the steps before |
| `c94126f` | Work out the length of a turn once at each step | The longest turn of Unnamed Dutch Draughts was 134 M. Now it is not among the 24 longest |
| `7aae7b0` | Rule out sites of other pieces before growing a group | Longest turn of Omny 472 → 305 M |
| `b9cf164` | Look up the list of a component in one step | It was 10% of the time of Dai Seireigi |
| `9dae2c3` | The display check measures each picture once | Labirintus 308 → 240 G |
| `255949a8` | One pointer each to the players, dice and memory of a position | With the two below, six random games played three times: chess 5.18 → 4.69 G, Xiangqi 6.56 → 5.95 G |
| `0f0a362b` | Keep a tried move once | |
| `6eeb046c` | Copy each change of a move once | |
| `4ebaf770` | Look only at the sides where tiles touch | Trax 57.5 → 50.4 G |
| `29ac7c9` | Follow a line only if the site is within reach | Small: with the line above, Dai Seireigi 812 → 800 G. The loop is also shorter |

## What was left out

- **No copy in `go_on`**: it would save 2% in chess and 22% in Tic-Tac-Toe, and an error could leave a trial half changed.
- **An inverse for each effect**, and **a pool of copies**: more to get wrong, and the pool would still copy each part that a candidate writes to.
- **Position keys that follow each write**: up to 31% in Poprad, but one more thing to keep. Hashing a slot at once was enough.
- **Knowing the length of a turn in games with chance**, such as Buffa de Baldrac: looking ahead draws numbers there.
- **The shortest path for every wall in Quoridor** and **where a domino can go after each try in Block** are worked out anew for every candidate. Both stay within the limits. A unit of budget costs 20,000 instructions in Block and at most a few thousand in most games, so a step of the computer that is given by its work takes longer there: 270 to 340 ms for 100,000 units on a busy Mac, before and now, and 808 ms once under a load of 300. The apps start with 20,000 units and follow the clock, and cancelling is noticed at once.

## Checks that would catch a mistake

- `ludii check back`: a random game of each of the 1,296. Every turn is also stopped after 0, 3, 15 ... 1,048,575 units of work, and the trial must equal its copy. Moves and the replies to them are made and taken back.
- The same in a build with debug assertions (`CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`): the position after every look ahead is compared with a copy made before, and every short way with the long way.
- `rules/tests/targets.rs`: rules asked about each site of the board against all their moves, the table of sites in line against the lines, the steps of walks, and the length of turns.
- `game/tests/tried.rs`: what is written in a tried move is taken back, and what is kept is forgotten in time.
- `game/tests/near.rs`: every set asked about one site against its list.
- `ludii score`, `ludii check traces` and `ludii speed`, whose last column is the longest turn.
