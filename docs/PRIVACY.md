# Privacy

Nothing you do leaves your device unless you send it yourself. There are no accounts, no analytics,
no advertising, no automatic crash reports and no cookies.

"Report a problem" writes a text and hands it to you: to email, share, copy or save. It holds your words,
the game with its options and moves, the text of the file if the game is your own, the version of
the app, and the browser or the version of iOS. The website shows the whole text before you send
it. Neither app sends it anywhere by itself. If you email it, we also see your address.

## The website

| What is kept | Where | Removed by |
| --- | --- | --- |
| Your games in progress. A game from a file of your own includes the text of that file | IndexedDB `every-board`, in your browser | "Delete all saved games" in Settings, or clearing the site's data |
| Your settings | `localStorage`, key `every-board.settings` | Clearing the site's data |
| The site itself and all games, to work without a network | The browser's cache storage | Clearing the site's data |

The site asks its own server for its own files and nothing else. Its content security policy
(`web/vite.config.ts`) forbids the rest. The server that hosts it sees what every web server
sees: your address, your browser and which files were asked for. Whoever hosts the site decides
what its logs keep.

Links to sources of games, to Ludii and to the licence open another site only when you follow
them.

The test `nothing is asked of another host, and nothing breaks the security policy` in
`web/e2e/site.spec.ts` goes through every screen and fails on a request to another host.

## The iPhone app

The app makes no network requests: no file in `ios/App` or `ios/LudiiEngine` uses the network.

| What is kept | Where | Removed by |
| --- | --- | --- |
| Your games in progress, with the text of files of your own | `Application Support/Games` in the app's own storage | "Delete all saved games" in Settings, or deleting the app |
| Your settings | `UserDefaults` | Deleting the app |

A backup of the phone, to iCloud or a computer, includes these files. That is done by iOS under
your settings, not by the app.

`ios/App/PrivacyInfo.xcprivacy` is the privacy manifest. It states that no data is collected and
that nothing is tracked. It names two of Apple's "required reason" interfaces:

- `UserDefaults`, for the app's own settings (reason `CA92.1`).
- File timestamps (reason `C617.1`, files of the app's own). The built program imports `stat`,
  `fstat`, `lstat` and `fstatat`, which Apple lists under this name. `nm -u` on the built
  program shows them.

## Not reviewed

This describes what the code does. No lawyer has reviewed it, and it is not a privacy policy of
a publisher: an app store listing needs one in the publisher's name.
