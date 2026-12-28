# Ludii in Rust

A Rust version of the [Ludii](https://github.com/Ludeme/Ludii) general game system: one engine
that reads Ludii game files, a website and a native iPhone app. All 1,296 games that ship with
Ludii 1.3.14 are included.

The apps are called "Every Board". The website is at https://ezuk.org/every-board/. The authors of Ludii have not made or endorsed
this project. It has the licence of Ludii, CC BY-NC-ND 4.0 (`LICENSE`): free to use and share, not
to sell or to change and pass on. `NOTICE.md` says more.

## What you need

| For | Tools |
| --- | --- |
| Everything | macOS on Apple Silicon or Linux, `bash`, Python 3, [rustup](https://rustup.rs). `rust-toolchain.toml` names the version of Rust and its targets |
| The website | Node 22.18 or newer (tried with 26.12) and `wasm-bindgen` in the version of `Cargo.lock`. `wasm-opt` from binaryen makes the engine smaller and is optional |
| The iPhone app and the Swift package | A Mac with Xcode 27 and an iOS simulator |
| Comparing with Java | A Ludii checkout and JDK 25 (`docs/UPSTREAM.md`). Nothing else needs them |

## Get started

```sh
tools/bootstrap.sh --browsers          # checks the tools, fetches the libraries and test browsers
PROFILE=release tools/build.sh pack    # the games and pictures of their boards
tools/build.sh web                     # the engine for the website, and packages/web
cd web && npm run build && npm run preview
```

The site is then at http://127.0.0.1:4173/every/board/. For the iPhone app, `tools/ios.sh build`
builds it for the simulator, and `ios/README.md` says how to put it on a phone.

## Commands

All run from the top of the repository, except those that start with `npm` or `npx`, which run
in `web/`.

| What | Command |
| --- | --- |
| Get a fresh checkout ready | `tools/bootstrap.sh` |
| Check a change, in eight jobs that also run alone. What a machine cannot do is named as not run | `tools/ci.sh`, `tools/ci.sh rust` |
| The same in a clean Linux container, from the last commit | `tools/ci.sh linux` |
| The checks that take hours, compared with the run before | `tools/nightly.sh` |
| Build the engine for the website | `tools/build.sh web` |
| Website, for development | `npm run dev` |
| Website, for release, in `web/dist` | `npm run build` |
| Website, types and unit tests | `npm run check && npm test` |
| Website, tests in Chromium, Firefox and WebKit | `npm run build && npx playwright test` |
| iPhone app for the simulator | `tools/ios.sh build` |
| iPhone app, unit and interface tests in a simulator | `tools/ios.sh test` |
| The two embedding examples and the two packages | `tools/examples.sh` |
| What is in the built website and app | `tools/audit.py web/dist <App.app>` |
| Libraries and their licences | `tools/notices.py` |
| Build the Java reference | `tools/oracle/survey.sh build` |
| Java's own records of play, compared | `tools/oracle/golden.sh clean` |
| How far each game gets, compared with Java's recordings | `cargo run --release -p ludii-runner -- score` |
| The all-games test, natively and in WASM | `docs/TESTING.md` |
| How far the evidence goes for each game, in `docs/COMPATIBILITY.md` | `cargo run --release -p ludii-runner -- report` |
| Speed of the engine | `cargo run --release -p ludii-runner -- speed` |
| Sizes and times of the website | `npm run measure` |

`ludii score` needs the recordings of the Ludii checkout. `LUDII` names it.

## Where things are

| Folder | What is in it |
| --- | --- |
| `crates/ludii-core` | The language and the rules |
| `crates/ludii-app` | Sessions, saves and scenes, the same for both apps |
| `crates/ludii-ai` | A casual computer opponent |
| `crates/ludii-wasm`, `crates/ludii-swift` | The adapters for the browser and for Swift |
| `web`, `ios` | The two apps |
| `packages/web`, `Package.swift` | The engine as packages for other programs |
| `examples` | The smallest programs that play a game with those packages |
| `games` | The game files of Ludii |
| `tools` | Builds, checks and the comparison with Java |

## Read more

- `docs/GUIDE.md`: how to play, open files and save.
- `docs/LIMITS.md`: what is left out. `docs/COMPATIBILITY.md`: what was checked for each game.
- `docs/MEASUREMENTS.md`: speed, and how well the computer plays.
- `docs/TROUBLESHOOTING.md`, `docs/PRIVACY.md`.
- `docs/DEPLOY.md`, `docs/RELEASE.md`: putting it out, and what has to be decided before.
- `docs/IPHONE-CHECKLIST.md`: trying the app on a real iPhone.
- `docs/ARCHITECTURE.md`, `docs/APPS.md`, `docs/TESTING.md`, `docs/DECISIONS.md`.
- `docs/PROVENANCE.md`, `docs/UPSTREAM.md`: where everything comes from.
- `CHANGELOG.md`.
