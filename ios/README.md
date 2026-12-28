# The iPhone app

SwiftUI, Swift 6, iOS 18 or later, no third-party packages. The Rust engine is linked as a framework and answers JSON commands (`docs/APPS.md` says how the app behaves).

## Folders

| Folder | What is in it |
|---|---|
| `LudiiEngine` | The client: the engine thread, commands and answers |
| `App/State` | What the app knows: library, game page, table, saves, own files |
| `App/Painting` | Where panels go on the screen, and how shapes are painted |
| `App/Screens` | The screens |
| `App/AllGames` | The all-games test, which only the build `Testing` holds |
| `Tests`, `UITests` | Swift Testing and UI tests |

## Build and test

Needs Xcode 27 with an iOS simulator, and the Rust toolchain of `rust-toolchain.toml` with the targets `aarch64-apple-ios` and `aarch64-apple-ios-sim`.

```sh
tools/ios.sh build    # the games, the engine and the app, for the simulator
tools/ios.sh test     # the same, then unit and UI tests in a simulator made for the run
tools/ios.sh paint    # paints the openings of all games and compares them with what the engine meant
```

`DEVICE=<identifier>` tests on a simulator of yours, `ONLY=Tests` runs the unit tests alone. Test on an iPhone Pro Max too: held sideways, only the largest phones show a game's page beside the library.

`tools/ios.sh test` ends with the painting test (`docs/TESTING.md`): it compares what `BoardsTests` has painted. In Xcode that test only paints, into `target/apps/paint-ios`.

To work in Xcode, run these two once and open `ios/App.xcodeproj`:

```sh
PROFILE=release tools/build.sh pack
PROFILE=release tools/build.sh ios-sim
```

The games (`target/apps`) and the engine (`ios/Engine`) are not in git. The app copies the games in while it builds. Build the engine again after a change in Rust.

## The all-games test

The build configuration `Testing` (scheme `AllGames`) is an app of its own, "Board Test", with the identifier of the app and `.test` at its end. It installs beside the app for players and shares nothing with it. It opens on "Test all games", which runs the test of `docs/TESTING.md` on the device:

- Each recording runs through the app's engine thread and `TableModel`, the same that a game uses. Every touch is a point of the screen that goes through the code for a finger. Every position is laid out as the table screen lays it out at the size of this screen, and painted into a bitmap by the app's painter. `AllGamesTests` compares that layout with the one of the real table screen.
- The screen stays awake. "Stop" works at any time, and "Go on" continues with the recording that was running, from its beginning. The same happens when the app leaves the front and comes back. A recording that has ended the app twice, or whose engine has not answered for five minutes, counts as failed.
- "Share report" sends `report.jsonl` to Files, Mail or anywhere else.
- When the phone gets too hot, the test waits.
- It opens no files (`AllGames.plist`), so that a `.lud` file goes to the app for players.

It is built with the engine of `TESTING=1`, which lies in `ios/Engine/Testing`, and with the test pack of `target/apps/tests` (`TEST_PACK=<folder>` for another). Build for players as before: they link `ios/Engine`, and their build fails if that engine is one of the test.

```sh
tools/ios.sh games                      # every recording, in 4 simulators
tools/ios.sh games Chess/ Mancala       # only games with these in their names
tools/ios.sh games --break touch Chess/ # with a fault, which must lower a number
tools/ios.sh test-games                 # the unit and UI tests of the test itself, and what the
                                        # table does when the engine fails
tools/ios.sh check                      # fails if the app for players holds anything of the test
PHONE="iPhone SE (3rd generation)" TEXT=accessibility-extra-extra-extra-large tools/ios.sh games
                                        # on another iPhone, with another size of text
```

### How long it takes

The full test pack is about 2,600 recordings with about 1.7 million moves (counted in the Java recordings). On 24 December four simulators played 786 of the 1,296 games: 1,563 recordings with 313,425 moves in 2,595 seconds of work, 8 ms a move on average. The Mac was also busy with other work. For the whole pack that is about four hours on one simulator and a little over one hour on four. The slowest games are the largest boards: a recording of Taikyoku Shogi with 2,581 moves took 170 seconds. The app needed 40 to 49 MB of memory from the first recording to the last.

It has not been measured on a phone. Plan a night, because the phone may have to cool down in between.

`games` makes `JOBS` simulators named `games-iphone-...`, gives each its share of the recordings, collects one report in `target/apps/report-ios.jsonl` (with `PHONE` and `TEXT` in the name if they are set) and deletes them. Run again, it goes on from that report, as long as neither the app nor the test pack has changed. It succeeds only if every recording passes all three.

## Longer checks

`xcodebuild test` passes a variable to the tests when its name starts with `TEST_RUNNER_`.

| Variable | What runs |
|---|---|
| `ALL_GAMES=all` (or parts of identifiers, separated by `:`) | `LibraryTests`: every game is opened, painted, laid out on the smallest screen and played by touch, with 12 touches or as many as `TURNS` says. `SHOTS=<folder>` keeps the report and a picture of each table |
| `PLAY="Oware:Chess"` | `WholeGames`: plays each game to its end by real touches, or stops after `TURNS` (400) of them. `SHOTS` keeps a picture of the beginning and the end |
| `TIMES="<id>:<id>"` | `TimingTests`: prints how long opening and painting take |
| `SHOTS=<folder>` | `ScreenTour`: a picture of every screen. `GAMES="Chess:Oware"` adds a picture of each of those tables |
| `TOUR="-appearance dark"` | Adds launch arguments to every UI test. `-UIPreferredContentSizeCategoryName UICTContentSizeCategoryAccessibilityXXXL` gives the largest text |

## On a phone

1. Copy `ios/Local.example.xcconfig` to `ios/Local.xcconfig` and fill in `DEVELOPMENT_TEAM` (ten characters, shown in Xcode under Signing & Capabilities). The file is not in git. The identifier of the app is in `ios/Config.xcconfig`; an `APP_IDENTIFIER` in the local file replaces it.
2. `PROFILE=ship tools/build.sh pack && tools/build.sh ios`
3. Open `ios/App.xcodeproj`, choose the phone and Run. The first run needs Developer Mode on the phone and your certificate trusted in its settings.

The name shown under the icon is set in `ios/Config.xcconfig`.

`docs/IPHONE-CHECKLIST.md` is the owner's checklist for a phone: both apps, the all-games test and what to try by hand.
