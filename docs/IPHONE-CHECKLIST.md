# Checking the app on your iPhone

You need the Mac with Xcode, the iPhone, a cable and your Apple account signed in to Xcode (Xcode, Settings, Accounts). Steps 1 to 3 are enough for the first version. Step 4 is optional.

## 1. Fill in your team, once

In Terminal, in the project folder. If `ios/Local.xcconfig` is there already with your team in it, leave it and go to step 2.

```sh
cp -n ios/Local.example.xcconfig ios/Local.xcconfig
open -e ios/Local.xcconfig
```

After `DEVELOPMENT_TEAM =` write your team ID, ten letters and digits, and save. With a paid account it is at developer.apple.com, Account, Membership details. This prints it as well, once Xcode has made a certificate for you:

```sh
security find-certificate -c "Apple Development" -p | openssl x509 -noout -subject | sed -E 's/.*OU ?= ?([A-Z0-9]+).*/\1/'
```

The code in brackets that Xcode shows after your name is another one and does not work here.

The identifier of the app is `ludii-ios`, and that of the test app `ludii-ios.test`. If Xcode says later that somebody else has taken one of them, write `APP_IDENTIFIER = ` and another one into the same file.

## 2. Install the app

In Terminal, in the project folder:

```sh
PROFILE=release tools/build.sh pack
tools/build.sh ios
open ios/App.xcodeproj
```

Connect the phone, unlock it and trust the Mac. In Xcode choose your iPhone and the scheme **App** at the top, and press Run. This installs "Every Board".

- The first time, the phone asks for Developer Mode: Settings, Privacy & Security, Developer Mode, at the very bottom. It restarts the phone.
- If the phone says the developer is not trusted: Settings, General, VPN & Device Management, and trust your certificate.
- With a free Apple account the app stops opening after seven days. Running it from Xcode again renews it.

## 3. Try it by hand, about ten minutes

Type the names into the search field of the library. On the page of each new game choose "A friend" ("Friends" with more than two players) under "Who plays" if you want to move every side.

- [ ] Play a few moves of "Chess", "Oware" (seeds), "Backgammon" (dice), "Block" (dominoes) and "L'attaque" (hidden pieces). You can tell the pieces apart. In "L'attaque" a page asks you to pass the phone on, and hides the board until the other player is there. Setting up changes hands after every piece, so a few are enough.
- [ ] Start "Chess" with the computer as player 2 and play until it has answered twice.
- [ ] Open "Taikyoku Shogi", a very large board. Zoom with two fingers, move it with one, then double tap to see all of it again.
- [ ] In any game choose More, then "Report a problem". Write a few words and share it with yourself by Mail or AirDrop. The text holds your words, the game and the moves.
- [ ] Make a move, close the app by swiping it away, open it again: the same position is there.
- [ ] Send a game file from the Mac with AirDrop, for example `Common/res/lud/board/space/line/Tic-Tac-Toe.lud` in the Ludii folder, and save it to Files. Open Files, touch the file, and share it with "Every Board" if it does not open there by itself. Play a move.
- [ ] Turn the phone sideways in a game and in the library.
- [ ] Settings, Accessibility, Display & Text Size, Larger Text: set it to the largest, look at the library and a game, then set it back.
- [ ] Say "turn on VoiceOver" to Siri. Go through the board by swiping, make a move with double taps, then say "turn off VoiceOver".

Write down anything that looks wrong, with the name of the game, or use "Report a problem".

## 4. Optional: every game by itself, over a night

All games passed this test in the simulator with an earlier version. On a phone it shows whether anything is different there. It takes hours.

```sh
TESTING=1 tools/build.sh ios
target/release/ludii tests target/apps/tests
```

In Xcode choose the scheme **AllGames** and press Run. This installs "Board Test" beside the app. Press Stop in Xcode and open it from the phone, so that the test does not depend on the Mac. Plug the phone into power.

1. Open "Board Test". It first checks its test pack, which can take a few minutes. Then press **Start**.
2. Leave it in front, upright and plugged in. The full test takes hours, so plan a night for it. It takes about four hours in a simulator on the Mac, and nobody has measured it on a phone yet. You can press **Stop** and later **Go on**. It also goes on by itself when you come back to the app.
3. It has passed only if it says **Passed**, and nothing more. If it says that the test pack holds only some of the games, the other games have not been tested.

Press **Stop** if it is still running, then **Share report**, and send it with AirDrop to the Mac or by Mail. On the Mac, this prints the same numbers and the first failures:

```sh
target/release/ludii tests count target/apps/tests ~/Downloads/report.jsonl
```
