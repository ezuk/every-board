# Putting the website on a server

## GitHub Pages

The site is at https://ezuk.org/every-board/. The public repository `ezuk/every-board` holds the
source on `main` and the built site on `gh-pages`, which GitHub serves. To publish the last commit:

```sh
tools/publish.sh --dry    # builds, and shows what would be pushed in target/publish
tools/publish.sh
```

It refuses uncommitted changes and leaves out the private notes that it lists. Publishing needs the
owner's word. GitHub decides how long browsers cache files (ten minutes), which suits `index.html`
and `sw.js`.

## Any other server

```sh
tools/bootstrap.sh
PROFILE=release tools/build.sh pack
tools/build.sh web                 # not PROFILE=release: the default makes the smaller engine
cd web && npm run build
```

Copy the whole of `web/dist` to any server of static files.

- It works under any path, needs no special headers and no server code.
- Serve `.wasm` as `application/wasm`. Compress responses: the games and the engine are much
  smaller compressed.
- Use HTTPS. Without it browsers do not run the service worker, so the site does not work
  offline.
- Do not cache `index.html` and `sw.js` for long. Everything else may be cached: its name
  changes with its content.
- Replace the whole folder at once. An open page keeps the files of its release and takes the
  new one after all pages of the site have been closed. Saved games stay.

A build with `TESTING=1` is for the all-games test only and must never be put on a server.

After copying, open the site, play a move, reload, then go offline and reload again.

The iPhone app: `ios/README.md` for your own phone, `docs/RELEASE.md` for the App Store.
