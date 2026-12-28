# The Java reference

What the Rust version is compared with, and how to build it. Only `tools/oracle` needs any of this. The engine and both apps build without Java and without the checkout.

## Lock

| Item | Value |
|---|---|
| Repository | `https://github.com/Ludeme/Ludii` |
| Commit | `8ba67089dd65129c9256031f00c5a32b4618da76` |
| Language version | 1.3.14, from `Common/src/main/Constants.java` |
| Compiler and runtime | JDK 25 (25.0.5.1 on this Mac), with `-parameters -nowarn -proc:none -encoding UTF-8` |
| Libraries | The JAR files inside the checkout, with digests in `tools/oracle/libraries.sha256` |
| Game files | `Common/res/lud` and `Common/res/def`, copied unchanged to `games/`, with digests in `games/manifest.tsv` |
| Recordings | `Player/res/random_trials`, 359 MB, read from the checkout |

`tools/oracle/survey.sh` stops if the commit or a library is different. No released JAR is used, so source and behaviour cannot drift apart. The checkout is never modified: test access lives in the small programs in `tools/oracle`.

`-parameters` is required. Java matches the text of a game to constructors by the names of their parameters.

## Build

```bash
tools/oracle/survey.sh build
```

This writes `target/oracle/ludii-ref.jar` and compiles the tools. `LUDII` names another checkout and `JDK` another Java home. `tools/oracle/run.sh Class arguments...` then runs one tool.

## Golden check

```bash
tools/oracle/golden.sh clean
```

This builds the reference from nothing in a temporary folder, plays three recorded games and the games in `fixtures/games` in two separate Java programs, and compares every turn with `fixtures/traces`. Then `Audit` plays the same games with Java's own playouts, to show that recording a trace does not change a game. The check fails if the two runs differ, if they differ from the fixtures or from Java's playouts, or if a trace with an altered winner is not noticed. Without `clean` it uses the reference in `target/oracle`.

## Traces

`tools/oracle/traces.py list FOLDER > jobs.tsv` lists the traces that a folder still needs, and `run.sh Traces batch jobs.tsv 0 1` writes them. `run.sh Audit "$LUDII/Common/res/lud" list.txt 0 1` checks the traces named in a list against Java's own playouts. Two kinds of trace cannot be used:

- The four `Random ... Map` scenarios of Mini Wars. Java draws the map when it compiles the game, from generators that start from the clock, so every run has another map. The header says `randomMap`.
- Latin Square on 31x31. Java stops with a null pointer at the first move.

`tools/oracle/traces.py check` needs no such folder: it lets Java play a batch of games, follows them with `ludii check traces`, deletes the batch and goes on. `--seeds 1-20 --game-turns 300` asks for 20 plays of up to 300 turns of every game. Each play adds a line to `target/checks/plays.tsv`, so a run can be stopped and started again, and plays that differ stay in `target/plays/differ`. A play that takes Java more than `--seconds` (600) is cut off and says so in its line. [`MEASUREMENTS.md`](MEASUREMENTS.md) says how long all of them take.

`tools/oracle/carried.py` finds rules that a game names but that no compared play carries out. `fixtures/not-carried-out.tsv` lists them with the reasons.

## Endings the recordings miss

Many games' recordings never show a winner, or never end by the rules, and the deduction puzzles have no recordings of random play. `tools/oracle/endings.py` lists these games. Each needs extra plays: one with the ending, or two solved plays of every choice of a deduction puzzle, with wrong entries and corrections on the way.

Java makes every one of these plays. Our engine is much faster, so it only looks for the line of play. Java then plays that line from the first move to the end, and `keep` takes Java's trace if every position and every legal move in it matches ours.

```bash
ludii endings find scratch 60 1 board/     # looks for lines of play, 60 s for each game
ludii endings solved scratch 60 puzzle/    # the same for the deduction puzzles
tools/oracle/run.sh Traces batch scratch/jobs.tsv 0 1    # Java plays them
ludii endings keep scratch                 # into fixtures/endings
ludii check endings                        # plays what is kept again
```

`ludii endings again <folder>` writes the jobs that let Java make every kept play once more. After Java has run, `endings keep` on that folder has to leave `fixtures/endings` as it is.

`find` takes the seconds for each game, a number that picks other dice and choices for another go, and parts of game names. It tries random moves, random moves that take a winning one, players that like what takes something, comes closer or repeats less, a search that keeps many such lines at once, a search that goes back to promising positions, the computer player against random moves, and the computer player helped by the others. It skips games that the folder or `fixtures/endings` has already. A few endings need a plan that no general search finds. Their lines came from searches written for one game, which are not kept: only the line matters, and Java has played it.

A kept play is a short form of Java's trace: the choice of options, the random state it starts from, and for every turn the number of legal moves, the choice made and a digest of all changes, then the winner, end type, ranking and random state.

`fixtures/endings.tsv` has a row for each ending that has no play. Its third column says what is known, and the fourth says why.

| Word | Meaning | Does the game count? |
|---|---|---|
| cannot happen | The rules leave no way to the ending | Yes |
| every position played | The game is so small that `ludii score` comes to every position each time and finds no line with the ending | Yes |
| open | Nobody has found a play or a proof | No, unless the row is for an option or ruleset that is not the default |

`ludii endings whole <game> <most positions> <folder>` is for a small game without chance. It comes to every position, says how the game can end, and writes lines that together make every move of every position, with their jobs. When Java has played them all and `ludii check traces <folder>` matches, an ending that no line has cannot happen.

## Random games

```bash
python3 tools/oracle/random_games --style team --games 200 --seed 7 groups
```

The shipped games use each rule in a few ways only, but any author's file should play as it does in Java. This tool writes small games that ask many random questions about one family of rules after every move, lets Java play them at random, and replays the plays with our engine through `ludii check traces`. It prints the question behind each difference. The same seed gives the same games. Every file in `tools/oracle/random_games` except `words.py` and `language.py` is a family: add one to test more rules. When Java itself crashes, only the turns before are compared, and the summary counts those plays apart.

The family `mutants` takes shipped games and changes a few things in each: a word, a number, the board, an argument, or a rule grown from the grammar or taken from another game. Its styles `damaged` and `words` also break the text. `--needs` plays nothing: it only compares what the games need from the storage of positions, which takes a few milliseconds per game. `(max Distance ...)` and `(firstMoveOnTrack ...)` are left out of games without a track: Java then writes a forced pass into the rule itself, where it stays, so a play depends on the plays before it.

## Compile times

Java needs 112 ms for the middle game of the 1,296 (game and definitions from text, 8 programs at once on this Mac). 95% take less than 0.8 s and the slowest, Stargazers, 9.5 s. Ludii has no compiled form of a game: a bundled one goes through the same compiler as a file.

## Modules

| Module | Uses | Needed here for |
|---|---|---|
| Common | json, Trove, jfreesvg | Constants, options, game files, piece drawings |
| Language | Common | Expansion and parsing |
| Core | Common, Language | Rules, boards, positions, play |
| Features | Common, Core | Compiling AI and Manager |
| AI | Common, Language, Core, Features | Compiling Manager |
| Manager | The above, Evaluation, ViewController | Saved trials |
| ViewController | Common, Core, Batik, jfreesvg | Pictures for the display review |
| Evaluation, Generation, Mining, Player, PlayerDesktop | The above | Not built. Player's tests and libraries are read |

## Licences and credits

Ludii is an initiative by Cameron Browne 2017-2023 (http://ludii.games, http://github.com/Ludeme/Ludii), developed as part of the ERC-funded Digital Ludeme Project (http://ludeme.eu). Its licence is Creative Commons Attribution-NonCommercial-NoDerivatives 4.0. The owner of this project has confirmed that the game files and piece art may be bundled. None of the Java libraries is shipped.
