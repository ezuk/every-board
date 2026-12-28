# Architecture

How the Rust engine is put together, for anyone about to change it. `docs/DECISIONS.md` holds the reasons behind the choices. `docs/java/` holds notes on how the pinned Java version behaves, one file per subsystem.

## The path from text to play

| Step | Module in `ludii-core` | Takes | Gives | Checked against |
|---|---|---|---|---|
| 1. Expand | `text` | The author's text, chosen options, a library of definitions | The full text of one game and of its metadata | Java's expanded text, for every game and option |
| 2. Match | `language` | Expanded text | A tree of `Call`s: which construct each bracket means, with one argument per parameter | Java's call trees, for every game and option |
| 3. Build | `board`, `equipment`, `rules` | The call tree | An immutable `Game` with typed rules | Java's board numbering and geometry, and the lists of features in use |
| 4. Play | `state`, `play` | A `Game` and a source of chance | A `Trial`: position, history and the current legal moves | The recorded games, and full traces from live Java |
| 5. Show | `ludii-app` | A `Game`, a `Trial` and who is looking | A scene: shapes, touch areas and labels | Automatic checks, and pictures drawn by Java |

For step 2, `ludii check language` compares the call trees of every game with Java's, and `ludii check language choices` those of every option and ruleset.

For step 3, `tools/oracle/boards.sh` dumps every board, hand, track and component of every game, option, ruleset and match round from Java, and `ludii check boards` compares each of them. `boards.sh odd` and `ludii check boards odd` do the same for random boards that no game has: empty and negative sizes, operators inside one another, sites above one another. The quick form needs no Java. It compares one board of every shape with `fixtures/boards.tsv`, and the first thousand odd ones with `fixtures/odd-boards.tsv`.

Each step is a plain function of its input, so it can be run and tested alone. `tools/runner` has one check for each step that covers every game.

## Names

- **Call:** one bracketed construct matched to a class of the language. Class names are Java's, because the language table is extracted from Java and because they are the shared vocabulary with the reference.
- **Rule:** a typed Rust value that can be evaluated, such as a condition or a move generator.
- **Site:** a numbered place. Its number means something only together with a site type (cell, vertex or edge).
- **Container:** something that has sites: the board, a hand, dice, a deck.
- **Component:** a piece, die, card or domino type. Number 0 means none.
- **Move:** what a player chooses. It holds actions, and may cause further moves (`then`).
- **Action:** one change to the position.
- **Play:** everything that changes during a game. Cloning one gives an independent copy.
- **Trial:** a `Play` with the legal moves worked out for it.

## Rules as data

Each kind of value has one enum: `Int`, `Bool`, `Region`, `Float`, `IntArray`, `Range`, `Directions`, `Moves`, `Start`, `End` and so on. Related constructs form a smaller enum in their own file, and the main enum holds one variant for each of those. A file contains three things for its constructs, side by side:

1. the enum, with typed fields,
2. `build`, which turns a `Call` into it, reading arguments by name,
3. `eval` (or `generate` for moves), a match with one short arm or function per construct.

To add a construct, add its line to the language table (`data/language.txt`), a variant, an arm in `build`, an arm in `eval` and a test. The compiler points out a missing arm in `eval`. A missing arm in `build` shows when a game uses the construct: it is refused by name.

Five tables ask about constructs by name, and stay silent about one that they do not know. Look whether the new one belongs in them:

| Table | Says |
|---|---|
| `game/flags.rs` and `game/flags/asked.rs` | Which parts of a position the construct needs, such as piece states or stacks. A game that misses one stores too little |
| `game/carried.rs` | What the states and values of pieces are used for, so that a picture can show them |
| `rules/kept.rs` | Whether Java works its answer out only once, before the setup |
| `game/display.rs` | Whether a picture that asks for it has to be drawn again as the game goes on |
| `rules/traces.rs` | Whether it leaves a variable or the position changed for the rules after it, as Java sometimes does. No short way may pass over such a rule |

`docs/reviews/design.md` tells how this went with a made-up construct.

`build` returns an `Unsupported` error that names the construct when this version leaves it out. Evaluation never fails and never panics: a question about a site that does not exist gets the same neutral answer that Java gives, or the obvious empty answer where Java would crash.

Numbers inside rules are `i32`, and `OFF` (-1) means no site, because authors' arithmetic depends on it. Public types outside the rules use `Option`.

## Evaluation

`Context` is the only thing passed to rules. It holds the `Game`, the `Play`, the variables that rules set for each other (`from`, `to`, `site` and so on), the source of chance and the work budget. A rule that needs to look ahead calls `Context::ahead`. Rules change the `Play` in place there, on a fork of the chance source, and everything is put back afterwards, so nothing leaks back.

`Play` is made of flat arrays behind shared pointers. A copy shares a part until one of them changes it. Looking ahead keeps the old contents of what is overwritten (`state/kept.rs`) and copies the small parts whole.

The legal moves of the next turn are worked out once, at the end of `start` and `apply`, and kept in the `Trial`. This is where dice for the next turn are rolled. Asking for the legal moves only reads them.

## Order matters

Java's results depend on the order in which things are listed: board elements, directions, a player's pieces, candidate moves, matched constructors. Recorded games replay only when these agree. Keep the order that `docs/java/` describes, including where it looks arbitrary, and say so in a short comment where the code would otherwise look wrong.

## Showing and playing

`ludii-app` turns a game into something a person can play. Both apps use it in the same way: load a game, send commands to a `Session`, paint the `View` that comes back.

| Module | Does |
|---|---|
| `load` | Text and options to a `Loaded` game |
| `session` | Turns, picking, undo, redo, seats, saves. Every command gives a new view or an error, and an error changes nothing |
| `picker` | Narrows the legal moves down as the player touches places. Moves that share all their places are offered by name. Nothing is ever chosen for the player |
| `scene` | What to draw for one viewer |
| `words` | Everything the apps say about a position or a move |
| `about` | The story, rules, sources and credits of a game |
| `pack` | The file with all games that comes with both apps |
| `engine` | One place that takes commands as text and answers them, for `ludii-wasm` and `ludii-swift` |

**Scene.** A list of panels: the board first, then hands, dice and decks. Each panel has its own positions, starting at its top left corner, so an app can place and scale panels as its screen allows. The longer side of every board is 100 units. A panel holds an empty backdrop that rarely changes, marks under the pieces, the pieces, marks over them, and the spots that can be touched or read out. A piece refers to a named drawing, which an app can keep. The scene also says how far the board can be enlarged, which is at least four times, and more if its places would still be too small for a finger on a small phone.

**What an app has to paint** is only outlines with a fill or a line, and centred text (`scene::shape`). Colours of the game are given as numbers. Colours that depend on light or dark surroundings are given as roles, such as `target`.

**Secrets.** `scene::seen` is the only place that reads pieces from the position. It leaves out whatever the viewer may not know, so neither pictures nor labels can give it away. While the device is being passed on, the viewer is nobody.

**Chance.** A session takes its dice from the caller. Players get `Dice`, whose state is saved with the game. Tests use the dice of recorded games, so `ludii score` can play every recording by touch.

## Limits

Every loop whose length depends on the game spends from the `Budget`, which also notices a cancel. Rules just end early once it has run out, and the public call that started the work turns that into an error. Text size, nesting depth, board size and the number of moves are limited separately.

## Crates

| Crate | Holds | May use |
|---|---|---|
| `ludii-core` | Steps 1 to 4 | `libm` |
| `ludii-ai` | The computer opponent | `ludii-core` |
| `ludii-app` | Sessions, saves, scenes, wording | `ludii-core`, `ludii-ai` |
| `ludii-wasm`, `ludii-swift` | Conversion of types and errors only | `ludii-app` |
| `tools/runner` | Checks against Java, scoreboard, a command-line player | Everything above |

Only the two adapters contain platform code. Files, clocks, threads, networks and random seeds belong to the apps and reach Rust as arguments.

## Speed

`ludii speed` times 12 varied games, and [`MEASUREMENTS.md`](MEASUREMENTS.md) keeps the results. Most of the remaining cost in chess-like games is copying the position to test each candidate move for safety. Making and taking back a move in place would avoid the copy.

The longest turns in one random game of each of the 1,296 are those of Trax, Quoridor, Dai Seireigi and Buffa de Baldrac: 0.6 to 0.8 thousand million instructions, 70 to 112 milliseconds on that busy Mac. An idle one has not been timed. [SPEED.md](SPEED.md) has the measurements and how the speed was gained.

What keeps it fast, and has to stay true:

- Looking ahead changes the position in place and puts back what was overwritten. Nothing is copied but a few numbers and pointers.
- A copy of a position shares containers, piece lists, notes, the move history, the players, the dice and what is remembered until one of them is written to.
- A rule that is asked about one site works out only what can lead there.
- What cannot change during play, such as the ends of a walk or the first piece with a name, is worked out when the game is built.
- Testing whether one site is empty does not build the set of empty sites.

## A place for other formats

A future importer, such as one for Zillons files, would be a separate crate that returns ordinary `.lud` text, companion definitions, and a map from its places to the original file. Nothing in the engine needs to know about it.
