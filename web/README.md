# The website

TypeScript, Preact and SVG. The engine is the Rust code built to WASM, running in one Worker. What the site does is described in `docs/APPS.md`.

## Build and run

From the root of the repository:

```sh
PROFILE=release tools/build.sh pack   # the games and their pictures, in target/apps
tools/build.sh web                    # the engine, in web/engine
cd web
npm ci
npm run build                         # the site, in web/dist
npm run preview                       # serves it at http://127.0.0.1:4173/every/board/
```

`npm run dev` runs the site without a build step. It has no service worker and no content security policy.

`web/dist` is a folder of static files that works under any path and needs no special headers. The games and pictures are in a folder named after their contents, and the service worker keeps one release together. Serve `.wasm` as `application/wasm`.

## Check

```sh
npm run check                              # types, lint, format
npm test                                   # unit tests, with node's own runner
npm run build && npx playwright test       # Chromium, Firefox and WebKit, against web/dist
                                           # it first builds an engine that can be told to fail
```

The browsers come from `npx playwright install`.

| Command                                           | What it does                                                                                                                                                      |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `SHOTS=<folder> npx playwright test`              | Also saves a picture of every screen and of the unusual games                                                                                                     |
| `npm run paint -- [browser] [part of a name]...`  | Paints the openings of all games, or of some, and compares them with what the engine meant (the painting test in `docs/TESTING.md`)                               |
| `node tools/sweep.ts [turns] [part of a name]...` | Opens every game in the WASM engine, plays a few turns and reads every answer strictly. Fails if any of them cannot be opened or played                           |
| `node tools/measure.ts [browser]...`              | Sizes, the parts of a first visit, decision to paint, search, stopping and memory, as a table. Takes about an hour; `MINUTES=0` leaves out the long computer game |
| `RECORD=1 npx playwright test demonstration`      | Writes the record of the demonstration to `docs/demonstrations/web`                                                                                               |

## The all-games test

`docs/TESTING.md` says what it does. It is a second page of the site, `test.html`, which only a test build has. It builds into `web/dist-test`, apart from the release.

```sh
TESTING=1 tools/build.sh web            # an engine that takes chance results and answers digests
tools/build.sh pack
target/release/ludii tests target/apps/tests    # or with parts of names, for a small test pack
cd web
TESTING=1 npm run build
JOBS=4 npm run games -- chromium        # or firefox, webkit
```

`npm run games` serves the build and the test pack, opens the page in as many windows of a phone's size as `JOBS` says, and keeps one report in `target/apps/report-web-<browser>.jsonl`. It prints the three numbers and the first failures, and fails unless every recording passed all three. Run again, it goes on from the report. A report of another build, test pack or browser is started again. Only one run at a time can write to a report.

| Argument                         | What it does                                               |
| -------------------------------- | ---------------------------------------------------------- |
| `--break digest\|touch\|drawing` | Puts that fault into one recording, in a report of its own |
| `--tests <folder>`               | Takes another test pack                                    |
| `--report <file>`                | Keeps the report somewhere else                            |

To run it by hand, in any browser, `node tools/serve.ts 4173 --test` and open the address it prints. The report is then kept by the browser, for one tab at a time, and can be downloaded or deleted on the page. On a wide screen the page puts itself into a frame of a phone's size. Keep the page in front, as browsers stop drawing pages that are not.

How the page does what `docs/TESTING.md` asks:

- Each recording is played at the table that a player sees, with the site's own engine client, Worker, components and handling of pointers. A touch is a `pointerdown` and `pointerup` on whatever lies at that point of the screen. The page scrolls if something covers it. A button also has to be within reach of a finger, and to have the name of the choice.
- `locate` and `screenOf` could be wrong together and still undo each other. So `touch` also needs the browser to show the position of the panel at the point where the finger goes.
- Every answer is read strictly by the description in `src/engine/protocol.ts`. One that does not fit it counts as a broken engine. Its scene is checked by the rules for painting. After each position the page is compared with the scene that was sent: every panel has to be visible, every outline and text there, and every piece in its place, size and direction, as the browser reports them. Whenever the panels have moved, the test also scrolls to the middle, sides and corners of each, where nothing may lie over it. Colours are not compared. While the device is passed on, the table is not on the screen, so only the answer is checked.
- A command that the site sends for a finger is the site's choice. A finger just beside a place too small to hit is sent as a pick of that place.
- The browser gets a frame to draw about twenty times a second, not after every step.

How long it takes, measured on a Mac with 10 cores in Chromium, while other work was running:

| Recordings                                        | Time                                               |
| ------------------------------------------------- | -------------------------------------------------- |
| 106 of 53 games, every 25th game, 73,000 turns    | 55 s with four pages                               |
| 402 of 205 games of every kind, 314,000 turns     | 13 minutes with four pages, all passed             |
| Kriegspiel, 10,000 turns                          | about 1 minute, 5 ms a turn from start to end      |
| Taikyoku Shogi, 2,581 turns with up to 804 pieces | 3 minutes, slower at the start, when all are there |

The whole test pack, 2,573 recordings, took 44 minutes with three pages in Chromium on 24 December 2026. It has not been run in the other two browsers. A varied test pack of 19 games with 36 recordings, one of them Kriegspiel's 10,000 turns, took 88 s in Chromium, 130 s in WebKit and 590 s in Firefox, with three pages. In Firefox a move of Kriegspiel took about 35 ms on a very busy Mac, and no longer at the end than at the start. Memory does not grow with the length of a recording: the page's own stays below 45 MB, and the renderer with its engine between 500 MB and 1 GB.

A release must hold nothing of this. Its build stops if any file of `src/testing` is used. `npm run build` then ends with `node tools/release-check.ts`, which fails if `dist` has the page or its code, or an engine that knows the test commands. So after `TESTING=1 tools/build.sh web`, run `tools/build.sh web` again before building a release.

The browser tests of the test itself need a very small test pack:

```sh
target/release/ludii tests target/apps/tests-small line/Tic-Tac-Toe two_rows/Oware escape/Tavli
TESTING=1 npm run build && npx playwright test -c playwright.testing.config.ts
```

## Where things are

| Folder        | What is in it                                                        |
| ------------- | -------------------------------------------------------------------- |
| `src/engine`  | The client of the Worker, the Worker, and the shapes of all answers  |
| `src/app`     | State: the library, a game being played, storage, addresses, words   |
| `src/paint`   | Scenes as SVG, where things are on the screen, zoom                  |
| `src/screens` | The screens. A table is `Table.tsx`, `Boards.tsx`, `TableSheets.tsx` |
| `src/testing` | The all-games test. No part of it is in a release                    |
| `test`, `e2e` | Unit tests and browser tests. `e2e-test` tests the all-games test    |

The app knows no rule and no game. `locate` and `screenOf` in `src/paint/coords.ts` turn a position on the screen into a panel and a position on it, and back. Which place a touch means is decided in Rust; `src/paint/spots.ts` only finds places for the keyboard, and for touches just beside a place too small to hit.

`Table` in `src/app/table.ts` does one thing at a time and stores every decision. It asks again after a storage or Worker that failed, and says so if a game could not be stored.
