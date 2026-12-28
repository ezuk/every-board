# Troubleshooting

## Building

| What you see | What to do |
| --- | --- |
| `Run: cargo install wasm-bindgen-cli --version ...` | Run exactly that. The tool has to match the version in `Cargo.lock` |
| `Run "PROFILE=release tools/build.sh pack" first` from the website build, or `The games are not built yet` from Xcode | Build the games first |
| The website build cannot find `../engine/ludii.js` | `tools/build.sh web` |
| `packages/web was not written: it needs npm ci in web/` | `cd web && npm ci`, then `tools/build.sh web` again |
| `swift build` or Xcode cannot find `ios/Engine/Ludii.xcframework` | `tools/build.sh ios-sim` |
| `can't find crate for core` or a missing target | Use rustup, which reads `rust-toolchain.toml`. A Rust from Homebrew or a Linux package does not have the targets |
| Playwright says a browser is missing | `cd web && npx playwright install` (on Linux also `--with-deps`) |
| A browser test in Firefox on a Mac waits for a download until its time is up | Firefox asks Spotlight first. If `mdimport -X` hangs too, Spotlight has stopped answering, and the tests are not to blame |
| `THIRD-PARTY.md is out of date` | `tools/notices.py`, and commit the file |

## Using the apps

| What you see | Why, and what to do |
| --- | --- |
| The website shows an old version after an update | A new version waits until all pages of the site are closed. Close every tab of it and open it again |
| The website does not work offline | It needs one full visit over HTTPS or from `localhost`. Private windows may not keep it |
| Saved games are gone from the website | The browser cleared the site's data, or you use another browser or private window. Keep games you care about with "Save as a file" |
| "needs another file" | Choose the `.lud` file together with the `.def` files it uses |
| A file is refused for a feature that is left out | `docs/LIMITS.md` |
| No computer can be chosen for a seat | `docs/LIMITS.md`, "Games for people only" |
| A game takes long to set up | Some boards are large. "Stop" ends it |
