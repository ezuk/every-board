# Release checklist

Nothing is published, pushed or submitted without the owner's word.

## What the owner has to decide

Before anything is published:

| Question | What is there now |
| --- | --- |
| What will players see as the name? | Decided: "Every Board". It is written in `web/src/name.ts` and `ios/Config.xcconfig` only. The app's identifier is `ludii-ios` |
| Does the permission cover each way of publishing? | The owner has decided on a public website and public source. Cameron Browne has allowed this version, the iPhone app included. Whether that means the two packages as well is not written down here |
| Does the licence fit the App Store? | CC BY-NC-ND 4.0 forbids selling and passing on changed versions. So the app has to be free. Nobody with legal training has compared it with the store's terms |
| Where will the website live? | Decided for now: https://ezuk.org/every-board/, on GitHub Pages (`docs/DEPLOY.md`) |
| Will the source be public, and with its history? | Decided: public in `ezuk/every-board`, without the history (`docs/DECISIONS.md`, 90) |
| Will the packages be published? | They work from this repository. Others need the framework at an address with a checksum, and the web package at a registry |
| Who publishes, and who answers? | The store wants a privacy policy and a support address in the publisher's name. `docs/PRIVACY.md` holds the facts for one |

## What only the owner can do

- Run the app and its all-games test on a real iPhone (`docs/IPHONE-CHECKLIST.md`), and the
  website's test in Safari on it.
- Look at the app and the website with VoiceOver on.
- Allow a push, choose the host, sign and submit the app.

## Checks

On the commit to be released, with nothing uncommitted. `LUDII` names the checkout of the Java
version, and `ludii` is `target/release/ludii`.

| Step | Command | Passes when |
| --- | --- | --- |
| Every quick check, every recording, live Java, the website, the app and the packages | `tools/ci.sh` | `All checks passed.` |
| The same on a clean Linux | `tools/ci.sh linux` | It ends with `Everything that was run passed.` and names what a Linux container cannot do |
| The long checks | `tools/nightly.sh` | Its summary has no failure |
| Every recording in the website, by touch | `web/README.md`, "The all-games test" | The three numbers are 1,296 in each browser |
| Every recording in the iPhone app, by touch | `tools/ios.sh games` | The three numbers are 1,296 |
| How far the evidence goes for each game | `ludii report` | `docs/COMPATIBILITY.md` names no failure |
| What is in the builds | `tools/audit.py web/dist <App.app>` | Every file has a known source |

The website's test build and the app's `AllGames` scheme must not be what is released. Build again
without `TESTING=1`: both builds stop if anything of the test is left in them.

## Builds

- Website: `docs/DEPLOY.md`.
- iPhone: `PROFILE=release tools/build.sh pack && tools/build.sh ios`, then archive
  `ios/App.xcodeproj` with the scheme `App` in Xcode. The version is `MARKETING_VERSION` in the
  project.
- Packages: the version is that of `Cargo.toml`, repeated in `packages/web/package.json`.
  `tools/build.sh web` fails if they differ. Swift takes the version from a tag of the repository.

## Not tried

- Safari on a Mac and on an iPhone, and the app on a real iPhone.
- The website on a server other than the test server.
- Signing, archiving and submitting the app.
