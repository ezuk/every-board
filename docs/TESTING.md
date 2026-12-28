# Testing the games

| To check | Run |
| --- | --- |
| A change | `tools/ci.sh`, or one of its jobs such as `tools/ci.sh rust` |
| Everything that takes long | `tools/nightly.sh`. It compares with the run before, and its summary is in `target/nightly` |
| How far the evidence goes for each game | `ludii report`, which writes [`COMPATIBILITY.md`](COMPATIBILITY.md) and `compatibility.tsv` |

`ludii` is `target/release/ludii`. A check of all games writes its results to `target/checks`. With parts of names, such as `ludii check computer Chess`, a check looks at those games only.

Three checks cover what rules alone do not: the display check, which runs on the Mac, the painting test, which looks at what both apps paint, and the all-games test, which runs inside both apps.

## What holds in every game

`ludii check properties` plays 30 random decisions of every game and compares whole positions, with their dice. Taking everything back and making it again has to give the same positions, and so does a save that is read into a second copy of the game. A move that does not exist or was stopped, and a computer that thinks, must not change anything. Built twice, a game has the same board.

## The computer opponent

`ludii check computer` lets the computer decide in every game that offers it. Its move has to be legal and the same again with the same chance. Given a second to think, as in the apps, it has to have chosen within two, and it has to stop within a quarter of a second. At the end of random games it has to win at once if it can, and otherwise stop the next player if that is possible. In a game with secrets it must choose the same in two positions that look the same to it. A busy Mac makes any program late, so a game in which it was late gets a second look by itself. Nothing else is forgiven.

`ludii duel core` plays 200 games against random moves in each of six different games and fails if the computer gets less than three quarters of the points. `ludii opponents` compares the games that are for people only with `fixtures/no-computer.tsv`.

## The display check

`ludii display [part of a name...]` inspects the scenes that the engine gives the apps. `ludii score` counts a game under `display` when it has nothing wrong. `ludii display` also inspects the opening of games that cannot be played yet. It writes one example of every fault, and why a game cannot be drawn or played, to `target/checks/display.tsv`, and fails if there is any.

A game is played through its first recording. Every position gets the cheap checks. The opening, the middle and the end get all of them. A game with secrets is inspected for every player, and on the screen that asks for the device to be passed on. What should be visible is read from the engine's position, not from the drawing code. Each picture says which site it belongs to, and that claim is checked against the position of the site and the pieces that the engine has there.

A game that cannot be played to the end of the recording fails, with the reason. There is no list of games that are excused.

| What has to hold | Why |
| --- | --- |
| Every number in a scene is finite | Anything else cannot be sent or painted |
| Every panel has a size, and a backdrop (a tray: something painted under the pieces) unless it is a boardless board or the author leaves the board out with `(no Board)` | An app cannot place a panel without a size, and a player cannot see a board that is not drawn |
| The board and every hand, deck and set of dice has its panel | What is in it could not be seen or used |
| Every picture a piece names is in the scene, and is not empty or tiny. A tiny one is right where the author draws a symbol of normal size in the colour of its owner on the same site | The app would paint nothing |
| Every piece the viewer may see is shown on its site, at its level, and those above it leave some of it to see, beside them or through a hole. It is on its site if it is near the middle, or where a touch means that site. One picture can stand for a heap if it has something for each piece, or for ten of them, and the number is written. A picture more than one and a half times as wide as its site only has to lie over the spot | A missing piece cannot be played with |
| A level left out of a tall stack is the same as one that is shown, as far as the viewer may know, and the height is written | Otherwise nobody knows what is below |
| Only where the author wants pieces to lie on one another, a piece can be completely under a larger one. Then its picture is there, and the height is written | On a table it would be out of sight too, and some games ask players to remember it. The height says that something is there |
| A count above one is written on its site | Otherwise one seed and twenty look the same |
| No picture stands where there is no piece to see, and no number is written that is not true | It would be a piece shown twice, or one that should be hidden |
| Spots and pieces stay inside their panel | What sticks out is cut off or covers the next panel |
| Hidden pieces give nothing away in their picture, count or label, or by a mark of the last move. A level of a stack that a player may know nothing of is not counted either | A player must not learn what the rules keep from them |
| Every value that is settled in a deduction puzzle is shown on its site, as its number or as the picture that the author gives it | It is the answer so far |
| Pieces that differ in kind, owner or rotation look different, where the rules use these. So does a piece with an unusual state or value, where the rules ask for it (see below). A die is known by the number it shows for the coming turn, a heap by all of its pieces, and a state also by a ring in the colour of the player with that number | A player has to be able to tell them apart |
| Every spot, choice, status, player and panel has words | Screen readers and keyboards have nothing else |
| Spots, choices and players have different words | The same words for two places cannot be told apart |
| The label of a site names the highest piece on it, its owner, the number a die shows, and a count or height above one. It says the state and value of that piece where the rules ask for them and they are not 0, or the player or site that they stand for. It also names the next eight levels below with their states and values, except for pieces that lie unseen under larger ones | It is all that a blind player has |
| Every site of the board and of hands has a spot. The empty rows at the end of a tray are left out. On a boardless board, every site with a piece or a move has one | Otherwise it cannot be touched or read out |
| The spots marked for a touch are those that can be chosen, and no others | A player would not know where to go, or touch in vain |
| Spots of different sites do not coincide, and a touch on the middle of a spot reaches its site and level | Otherwise a site cannot be chosen |
| Text fits its place | Cut or overlapping text cannot be read |
| No mark and no other part of a piece covers a number, sign or character, and text without a rim differs from the colour under it | Half a number says something wrong |
| Every site is at least 44 points across on a 375 by 500 point screen, and that far from the next one, at the closest zoom that the scene allows, which is at most 64 times. Beside the board four times count | A finger has to be able to hit it, and nothing else |
| A scene is at most 512 KiB of JSON | It is sent after every move |
| The same position gives the same scene | Saves, tests and both apps rely on it |

The usual state or value of a piece is the one that all pieces of its kind and owner had at the start, or 0 if they differed. A kind that comes into the game later has 0, or the value that the rules always give it when they make it. A state or value of 0 is not unusual either, whatever it was before: it mostly says that a pawn can no longer leap or a rook no longer castle, and nobody marks that on a real board. Only where all pieces that a player started with are of one kind does a state that has fallen to 0 have to show, because nothing else tells these pieces apart. A value that is worked out and used up within the same move is a note of the author's and does not count, and one that stands for a site only has to be in the label.

Hidden things are found by comparison, over the scenes of all players in the whole game. Two sites that a player cannot tell apart have to have the same picture and the same words, apart from the name of the site. A piece must not look as it does to someone who may see it, if pieces that it could be taken for look different.

Not checked: whether the status line, choice names or notes give away a secret; whether the pictures look right, or two kinds of pieces have each other's picture throughout a game; whether colours can be told from the board. The width of text is estimated from the number of characters.

## The stored scenes

`fixtures/scenes` holds the scenes of twelve positions as data, a few moves into games that together show most ways of drawing. An ordinary test compares them, so a change of the drawing cannot go unnoticed. `ludii check scenes` does the same and names the first line that differs. If the change is meant, look at the pictures, then store the new scenes with `ludii check scenes accept` and run `tools/fixtures.py`.

## The painting test

The display check looks at what the engine sends. It cannot see what an app makes of it: once the website left out the round ends of lines, and most dots in the library were gone. This test paints with the real painters of both apps and compares every pixel.

1. `ludii paint write <folder>` writes scenes and pictures as the apps get them. An `index.json` says how large each image is and where each panel goes. Next to each file is the engine's own image of the same shapes (`tools/runner/src/paint/raster.rs`), made with line ends, dashes and role colours as `docs/APPS.md` and `scene/shape.rs` describe them.
2. An app paints each of them with its own components into a folder of images of the same names. Every other game is painted with dark surroundings, which must change nothing.
3. `ludii paint check <folder> <folder of the app>` compares them. Every pixel has to have a colour between those of the pixels around the same place in the other image, or close to that. This is asked both ways. Smoothed edges may differ, but nothing may be missing or added. Where images differ, `<number>.wrong.png` in the app's folder shows the engine's, the app's and what is wrong, side by side.

Fonts differ, so the pixels around text are left out. Instead each text has to be there, in its colour, with its middle in the right place, and digits and capitals have to be as tall as they should be. Texts that something else covers or touches are not measured. Text of 20 pixels or more on a ground that differs from it is measured closely: letters that are 15% too small are found, a missing line around them is found, and from 30 pixels on so are thin letters that should be bold, or the reverse. Smaller text is measured roughly. Of a text less than 12 pixels high, only a trace is asked for.

| What is painted | When |
| --- | --- |
| The sample, `fixtures/painting.txt`: the opening, a position in play with a piece picked up, and the picture for the library | In the website's browser tests (`web/e2e/paint.spec.ts`) and in `tools/ios.sh test` (`ios/Tests/BoardsTests.swift`). `tools/build.sh pack` writes it to `target/apps/paint` |
| The opening and the picture of all 1,296 games, or of those with parts of names | `npm run paint -- chromium` (or `firefox`, `webkit`) in `web`, and `tools/ios.sh paint` |

The sample has a game for every style that a game names for its boards or pieces, and for every way in which something is painted: each kind of panel, line, fill, curve, text and role, on boards, pieces and pictures. `ludii paint sample` looks through all games and fails if the sample lacks something. `ludii paint sample accept` chooses it again. `ludii paint write` adds a made-up table with large letters of every kind, also on turned pieces, because no game has them.

Each run also proves that it would notice. The browser tests paint the sample again without round line ends, with a role in the colour of another, with text a little too low, with thin letters in place of bold ones, and without the lines around letters. The iPhone's tests paint it without round line ends. The comparison has to fail each time.

Firefox starts the dots of a dotted square at its top left corner, wherever the line starts. That puts them up to half a gap from where the other browsers have them, so `npm run paint -- firefox` reports Let's Catch the Lion, SpanRups and DisPath. Nothing is missing there.

Not covered: what the apps draw around the boards, pieces on their way, and zoomed boards.

`tools/dev/apps.py <folder>` compares the images of the two apps with each other after both have painted the sample, and puts them on sheets to look at.

## The display review

Whether a picture looks right is for eyes. `docs/reviews/display.md` records who looked at which games, beside Java's own pictures, and what came of it. To do it again:

1. `tools/oracle/display_sample.py` chooses games that together have every setting of the display that a game uses.
2. `ludii draw moments <folder> <game>...` draws them at the start, in the middle and at the end.
3. `tools/dev/compare.py` has Java draw the same positions and puts both side by side.

## The all-games test

The test plays every recording of every game that matches Java through the engine of an app, by touch. Both apps build their side from this section alone. Three numbers come out of it, each out of all 1,296 games:

- **match**: every recording of the game gives the same digest after every turn, and the same end.
- **display**: every scene on the way can be painted by the app.
- **touch**: every recorded move is made through the app's own handling of touches.

A game counts only when all its recordings in the test pack have run and passed. A game without recordings, or one that does not match yet, is not in the test pack, so it does not count.

### Building

A test build of the engine takes a list of chance results and answers `digest`. Builds for players do neither.

```
TESTING=1 tools/build.sh web        # or ios, ios-sim, which write to ios/Engine/Testing
(cd web && TESTING=1 npm run build) # the site with the page of the test, in web/dist-test
tools/build.sh pack                 # target/apps/pack.json
ludii tests target/apps/tests       # the test pack, about 120 MB
```

Parts of names after the folder make a small test pack of the games that have one of them in their name, such as `ludii tests target/apps/some Chess/ Mancala`. That is enough to build an app's side with.

The test pack and `pack.json` have to be written by the same checkout. Neither is kept in git, and the test pack does not go into a release. An app gets the test pack as files: the website from the server that serves the test build, the iPhone app from its bundle in a build for testing.

A test build also answers two commands that show the apps cope:

- `{"op":"board","game":GAME,"choice":CHOICE}` answers with the digest of a board as `fixtures/boards.tsv` holds it, from its first two columns. `node tools/dev/wasm-checks.mjs web/engine target/apps/pack.json` compares every row in WASM, and also opens the files of `fixtures/nasty`.
- `{"op":"panic"}` makes the engine fail. With `"later":true` it answers, and the next command fails.

### The test pack

`index.json`:

```json
{
  "format": 2,
  "protocol": 1,
  "pack": "0123456789abcdef",
  "games": 1296,
  "recordings": 1234,
  "files": [{ "name": "tests-000.jsonl", "digest": "0123456789abcdef", "recordings": 210 }]
}
```

Every digest of a file here is the 64-bit FNV-1a hash of its bytes as 16 hexadecimal digits: start with `cbf29ce484222325`, and for each byte take the exclusive or and then multiply by `100000001b3`, modulo 2^64. `pack` is the digest of `pack.json`.

Refuse to start, with a message, if `format` or `protocol` is not the one the app was built for, if a digest differs, if `games` is not the number of games that the engine's `hello` gives, if a file does not hold as many lines as its `recordings`, if all files together do not hold `recordings` lines or hold none, or if a recording is there twice. Otherwise a test that was cut short would pass.

Each file of `files` holds one recording per line. Read it line by line, one file at a time: the whole test pack is too much for the memory of a phone.

```json
{"game":"board/space/line/Tic-Tac-Toe","recording":"Tic-Tac-Toe_0","options":[],
 "chance":"910a2dec89025cc1...","start":"4fd0bfc1a93c07e2",
 "turns":[{"do":[[0,50.0,50.0]],"digest":"..."},{"do":[[0,20.0,20.0],3],"digest":"..."}],
 "end":{"over":true,"status":"Player 1 wins"}}
```

`game`, `options` and `chance` are handed to the engine as they are. A step in `do` is either a touch, `[panel, x, y]` in the positions of that panel, with `panel` its number in `scene.panels` from 0, or a number, which is a choice from the list that the view offers. `do` holds one step or more. A line with a `problem` could not be played to its end when the test pack was written. It fails with that problem, after its turns have run.

The digest of a position is two hashes of 8 digits each. The first stands for the move that was made last. The second stands for the position, the legal moves, whose turn it is, the scores and the result.

### Running one recording

Commands and answers are those of the engine. A command is one JSON object. Add `"v"`, equal to `protocol`, and `"request"`, any number, which comes back. Send one at a time and wait for its answer:

```json
{"v":1,"request":7,"op":"touch","session":1,"panel":0,"x":50.0,"y":50.0}
{"v":1,"request":7,"ok":true,"result":{"is":"view","session":1,"name":"Tic-Tac-Toe","view":{}}}
{"v":1,"request":7,"ok":false,"error":{"kind":"refused","message":"That move is not a legal one"}}
```

`result.view` is the whole view. `open`, `look`, `touch` and `play` answer with one, and its scene is painted as below before the next command. Leave out `revision`, or send that of the view just shown, as an app does for a player. One command at a time, neither is ever out of date.

1. `{"op":"open","game":{"pack":GAME},"options":OPTIONS,"chance":CHANCE}`. No `seats`, `ruleset` or `seed`: every player is a person, and the computer never moves. The answer holds the number of the session, S.
2. `{"op":"digest","session":S}` answers `{"is":"digest","digest":"..."}`. Compare it with `start`.
3. For each turn, for each step in `do`:
   - If `view.passTo` is not null, first pass the device on with the code behind the button for it, which sends `{"op":"look","session":S}`.
   - A touch: turn `(panel, x, y)` into a point on the screen with the app's function for that. Then hand the point to the code that handles a finger, which turns it back into a panel and a position and sends `{"op":"touch","session":S,"panel":P,"x":X,"y":Y}`, with anything else that the app adds for a finger. If the point is not on the screen, first zoom out and scroll as a player would. A point is on the screen only where a finger would reach the board: a place under the buttons or outside the edges is not. A game that is over takes no touch, so a step then cannot be done.
   - A number: if `view.choices` has a choice with this `number`, choose it with the code behind the list of choices, which sends `{"op":"play","session":S,"choice":N}`. Otherwise the step cannot be done.
4. After the steps of a turn, `view.decisions` must equal the number of turns so far. Then ask for the digest and compare it with that of the turn.
5. After the last turn, compare `view.over` and `view.status` with `end`.
6. `{"op":"close","session":S}`, also after a failure.

Do not write saves while testing, and do not wait for animations.

### Judging

Each recording starts with `match`, `display` and `touch` true.

- A digest or an end that differs: `match` is false. If the first 8 digits differ, another move was made, and `touch` is false as well. Go on with the next turn.
- A scene that cannot be painted: `display` is false. Go on.
- A touch whose point turns back into another panel, or into a position more than 0.5 away: `touch` is false. So it is if the screen shows another position of the panel at that point, as the two functions of the app could be wrong together. Go on.
- An answer with `ok` false, a step that cannot be done, a point that cannot be brought onto the screen, or touches that do not make one move: `match` and `touch` are false, and the recording stops. `display` is also false if no view was ever shown.
- Anything else that goes wrong in the engine, such as a crash, a trap, an answer that is not JSON or that the app cannot decode, or no answer within five minutes, or sooner if the app gives up on it sooner: all three are false, and the recording stops. Start a new engine for the next recording. A WASM instance that has trapped cannot be used again, so the website starts a new Worker.

Keep the first problem as a sentence, with the number of the move.

A scene can be painted when all of this holds, keeping what earlier scenes of the session have sent:

- If `complete` is true, forget the drawings and backdrops kept so far. Keep every drawing in `drawings` by its `name`, and every `backdrop` by the number of its panel.
- There is at least one panel. Every panel has a `width`, a `height` and a backdrop, sent now or before. The list of a backdrop can be empty.
- The app's layout puts every panel on the screen, whole and with nothing over it.
- Every piece names a kept drawing and has a position `at` and a `size` above zero.
- Every spot has a position and a label.
- The app's own painting code paints the scene, on screen or into an image, and reports nothing it could not paint: an unknown kind of shape or colour role, a missing drawing, a number it cannot use, an outline it cannot read, an answer it cannot decode. Where the app can tell what has been painted, as the website can, all of the scene has to be there and every piece in its place.

### Reporting and resuming

The report is a file of lines that is only appended to, so that the test can be interrupted at any moment. The first line says what is being tested:

```json
{"format":2,"tests":"0123456789abcdef","build":"0123456789abcdef"}
```

`tests` is the digest of `index.json`. `build` changes whenever the engine or the app changes, for example a digest of the program that runs. The website also writes `"browser"`, `chromium`, `firefox` or `webkit`, as one browser's outcomes say nothing about another's. A run with a deliberate fault adds `"fault":"touch"` or whichever it is. If the first line of an existing report differs, start the report again.

Before a recording runs, append `{"game":...,"recording":...,"started":true}`. After it, append its outcome:

```json
{"game":"...","recording":"...","match":true,"display":true,"touch":false,"problem":"move 3: ..."}
```

To resume, skip recordings that have an outcome. Of two outcomes of a recording the first counts. If the file does not end with a line break, add one. Ignore lines that do not parse. A recording that has been started twice and has no outcome has ended the app both times: give it an outcome with all three false, and go on. To try it again, delete the report.

When the app itself ends a recording early, because the player stops the test or the system is about to suspend the app, it drops the engine without an outcome and appends the same line with `"started":false`. That takes back one start, so that a long recording is not taken for one that ends the app. The recording runs again from its beginning the next time.

At the end, and while running, show for each of the three numbers how many games pass out of `games` and how many recordings out of `recordings`, then the first failures. The test has passed only when all three numbers of recordings equal `recordings`. A test pack can hold fewer than all games, so an app says "Passed" alone only when all three numbers of games also equal `games`. A recording without an outcome has not passed, so a game with one does not count. The owner must be able to send the report file from the phone.

A recording takes as long as its moves take, from a few milliseconds to minutes. Run them one after another, show progress, keep the screen awake and let the player stop at any time.

An app shows that its side works with the same three faults as below: it puts one into the first recording with a turn, or for `touch` with a touch, and the right number goes down by one.

### On the website

The page `test.html` runs the test, by hand in any browser or with `web/tools/games.ts` in Chromium, Firefox and WebKit. `web/README.md` says how, and what the page is compared with.

### In the iPhone app

The build configuration `Testing` is the only one that holds the test, the test pack and the engine's test commands. `ios/README.md` says how it is run, on a phone and with `tools/ios.sh games`. The program's identifier that the linker writes into it (`LC_UUID`) is its `build`, so signing the app again does not start the report again.

Every position is laid out for the screen of the phone, held as it was when the test was started. The board is shown whole, so nothing has to be scrolled before a touch. The app also works out where the finger would land after zooming in on the place as far as the board goes, and that has to be the same position. While the app's painter paints into a bitmap, the test notes where: something has to be painted for every shape under and over the pieces, and for every piece in its place.

What this leaves out, and `ios/UITests` tries with real touches in the app for players: that the system hands a finger's point to the table as it is, that the table puts its picture on the screen, and that the buttons can be pressed. Nobody checks whether a picture is the right one.

`ludii tests count <folder> <report>` prints the numbers of a report that an app has written, without running anything, and fails unless every recording in the test pack passed.

### Without the Ludii checkout

`ludii tests records FOLDER` writes a small test pack from what is kept in this repository: the recordings in `fixtures/recordings` and the records of live Java in `fixtures/traces`, after comparing each with Java's numbers. A `pack.json` lies beside it, because some of the games were written for this project and are not in the apps. `tools/ci.sh web` runs it in WASM, and `tools/ci.sh ios` through the engine that is built for the iPhone, in the simulator.

`ludii tests records FOLDER target/oracle/traces` does the same with every record of Java that is there, about 5,300. Such a line can also hold a `ruleset`, the number that `open` takes. Only `tools/dev/wasm-tests.mjs` and `ludii tests check` read it, so give this pack to neither app.

`tools/dev/simulate.sh PROGRAM` runs any program that was built for `aarch64-apple-ios-sim`, without opening a simulator. This compares every first board and all records with Java on that build:

```
cargo build --release -p ludii-runner --target aarch64-apple-ios-sim
tools/dev/simulate.sh "$PWD/target/aarch64-apple-ios-sim/release/ludii" check boards
tools/dev/simulate.sh "$PWD/target/aarch64-apple-ios-sim/release/ludii" check traces "$PWD/fixtures/traces"
```

### For the report

`ludii report` reads the reports of the all-games test from `target/apps`: `report-wasm.jsonl`, `report-web-chromium.jsonl` and the same for `firefox` and `webkit`, and `report-ios.jsonl` from the simulator. Save what the owner's phone sends there as `report-iphone.jsonl` for the app and `report-safari.jsonl` for the website. Folders after `ludii report` are searched too, and of two files with the same name the newer one counts.

### On the Mac

```
ludii tests check target/apps/tests target/apps/report.jsonl
node tools/dev/wasm-tests.mjs web/engine target/apps/pack.json target/apps/tests target/apps/report-wasm.jsonl
```

Both run the test pack through the engine's commands, the first natively and the second in WASM. They check scenes by the rules above but paint nothing. `JOBS` limits how many recordings run at once.

Both also write `"views"` into each outcome, a digest of every view that the engine sent, word for word. `ludii tests same <report> <report>` compares them: builds that show anything else in any scene, label or list of moves differ there. `tools/ci.sh` does this with the small test pack above, between the Mac, WASM and the simulator.

`--break FAULT` at the end puts a fault into one recording, in a report of its own:

| Fault | What is done | What must go down by one |
| --- | --- | --- |
| `digest` | The last 8 digits of a digest are changed | match |
| `touch` | A touch goes far outside the board | touch, and match, as the move is not made |
| `drawing` | The first drawings that the engine sends get lost | display |
