# The two apps

What both apps show and how they behave. Rust decides everything about a game (`docs/ARCHITECTURE.md`, "Showing and playing"). Each app decides how its screens are arranged, and builds them the way its platform does. Design each screen once, build it twice.

## The idea

The collection is 1,296 boards from five thousand years. Nobody else can show that, so the boards are the identity. The library is a wall of real boards, drawn by the engine itself, each one different. They look like real objects: on the pages that show a game they lie at an angle, with a thick edge and a shadow. Everything around them takes its colour from the game, and there is no marketing.

**Two looks.** By day the app is **Studio**: white, bright and friendly, and every family of games has colours of its own. By night it is **Lamplight**: dark plum, with boards of wood in the light of a lamp and titles in a serif. The system or the player chooses.

**What can be done now is always marked the same way**: a dark dot by day, a coral one by night, like the main button of the screen. Yellow means "this has been picked" or "this just happened". Never rely on colour alone: places to go are dots, pieces that can move have rings.

## Name

"Every Board", confirmed by the owner. It is written in one place in each app. Say "for Ludii game files" and never imply that the authors of Ludii endorse it.

## Colours

| Name | Day | Night | Used for |
|---|---|---|---|
| Page | `#FFFFFF` | `#260F20`, with a glow of `#6B2A48` above | What everything lies on where no game gives it a colour |
| Sheet | `#FFFFFF` | `#3A1A30` | Sheets and panels |
| Ink | `#2B2140` | `#F4E3D3` | Text |
| Quiet | `#655B7B` | `#CDB3A9` | Second lines and hints |
| Act | `#2B2140` | `#FF9B85` | The main button. Text on it: `#FFFFFF`, `#2B0E1C` |
| Danger | `#B3261E` | `#FFA59B` | Errors, deleting |
| Bare | `#FFFFFF` | `#B98A5C` | A sheet of paper or a plank below what has no board of its own |

Roles in scenes:

| Role | Day | Night | Meaning |
|---|---|---|---|
| `target` | `#2B2140` | `#FF9B85` | Where a piece can go |
| `taken` | `#E2341D` | `#FF6A52` | What a move would take |
| `edge` | white, 90% | `#2A1210`, 90% | The line around these marks |
| `selected` | `#FFC43A` | `#FFD9A0` | What has been picked |
| `recent` | `#FFD23F`, 60% | `#FF9B85`, 40% | The last move |
| `danger` | `#B3261E` | `#FF8A7A` | Checks |
| `label` | Quiet | Quiet | Coordinates |

The first three show what could be done, and leaving their shapes out hides all of them. Every pair used for text reaches a contrast of 4.5 to 1, checked by a test.

**Worlds.** Each family of games has a world of colours. Rust picks it from the `(classification ...)` of the game and paints boards and pieces in its colours (`crates/ludii-app/src/scene/dye.rs`). `Listing`, `Picture` and `Scene` say which `world` it is, and the app colours what is around the board by day: a gradient from the top to the bottom, and the edge of the board. By night the edge is always `#2D120C` and the surroundings stay plum.

| World | Families | From | To | Edge |
|---|---|---|---|---|
| `coral` | Chess | `#FFC2AB` | `#F99C83` | `#B9482F` |
| `pink` | Draughts and other leaping games | `#F9CFE2` | `#F1A9C9` | `#A23B6B` |
| `brick` | Other war games | `#FAC9C3` | `#F0A29C` | `#9C3A3E` |
| `steel` | Games of surrounding, such as Tablut | `#CFE2EB` | `#A3C4D4` | `#3B6B82` |
| `teal` | Hunt | `#C6EAE4` | `#92D2C9` | `#22756E` |
| `amber` | Race | `#FFDF9E` | `#F9C25E` | `#A8621A` |
| `lilac` | Races to a goal | `#DDD4FA` | `#BBABF0` | `#634BAB` |
| `clay` | Sowing | `#F9CFB1` | `#F0AA80` | `#9C4F26` |
| `sun` | Lines and patterns | `#FFE996` | `#FFD450` | `#94700F` |
| `sky` | Connection and groups | `#C9E4FA` | `#98C9F1` | `#2C669F` |
| `mint` | Territory | `#C6EEDC` | `#92DABA` | `#2A7A55` |
| `leaf` | Blocking | `#DDEFB9` | `#BBDD84` | `#567A25` |
| `iris` | Puzzles and everything else | `#D3D7FA` | `#ABB3F2` | `#474EA6` |

**Day and night.** The colours in a scene are those of the day. `night` is a table that says what each of them becomes in the dark, and like drawings it is only sent when something is new.

**Material.** Three finishes are painted by each app, because they have to fit its way of painting:

- `grained` in a panel or picture lists the shapes of the backdrop that are the board itself. By night they get the lines of wood on top. Where `bare` is set, the board has only thin lines or nothing, and lies on a sheet in the colour Bare.
- `body` in a drawing is the shape that light falls on: a soft shine from the upper left and a little shade at the lower right.
- The edge of a board is the same outline once more, 6 points further down, in the colour of the edge, with a soft shadow below.

**Boards at an angle.** On the hero cards of the library and on a game's page the board leans back by 50 degrees and is turned by 30, with a slight perspective. It is the same flat drawing for every game, with the pieces raised: each has a side in the shade below it, so that it looks like a tile to pick up. The engine says which shapes of a picture are pieces and how thick they are. **On the table it is always seen straight from above**, because places at the far end would be too small for a finger.

## Type

By day Instrument Sans for everything, with bold, tight titles. By night Figtree, with titles in Gloock. All three are free (SIL Open Font License) and come with the website. Text on boards stays in the system font. Use at most four sizes on a screen, sentence case everywhere, no all-caps labels. Numbers that change (scores, counts) have equal widths. The iPhone app follows the text size the player has set, and the website scales with the browser's.

## Screens

**Library.** Opens straight away, with no introduction.

- At the top a search field and "Open a file". Then two large cards with boards at an angle: the last unfinished game, or for a new player a good first one, and "Something new", which another touch replaces with another game. Then "Continue" with the other unfinished games, each with a picture of the board as it stands, then "Well known" with games that most people have heard of (chosen when the pack is built), then all games.
- Each game shows a picture of its board, its name and one quiet line (kind and number of players). A phone shows two columns, wider screens as many as fit.
- Search looks in names, other names and kinds, ignores case, accents and punctuation, and answers while typing. The game with that very name comes first, then names that start with what was typed, then names that hold it further on, then kinds. Filters: kind, number of players. The state of a filter is always visible and one tap clears it.
- "Open a file" takes a `.lud` file, with its own `.def` files if it needs them. The text of a game can be pasted instead. Dropping files on the website and opening them from the Files app or the share sheet do the same.
- "Try a game" opens one good first game directly.

**Game page.** A sheet over the library, or a side panel on wide screens.

- A large picture, the name, who plays, one main button "Play", options, other names, the story and how to play. "Who plays" is one choice of "Computer", "A friend" and "Just watch", with each seat (person or computer) folded away below it. Nothing has to be changed before playing. The first player is a person and the others are the computer, unless the player says otherwise.
- Rulesets and options are ordinary menus. Changing one shows at once which ruleset it amounts to.
- At the end: origin, date, author, publisher, who described it, sources with links, and "Show the game file".

**Table.** Where a game is played.

- The board is as large as the screen allows. Phone in portrait: the other players with their hands above, the board, then the player's own hand, one line saying whose turn it is, choices, and a bar with undo, redo and more. Phone in landscape and wide screens: the board on the left, everything else in one column on the right.
- Panels that belong to player 1 go below the board, the others above. Shared panels and dice go between the board and the status line.
- "You" stands beside the player in front of the device when only one person plays.
- The status line says whose turn it is or how the game ended, always in the same place. The active player is also marked with a shape, not only a colour. A dot shows the colour of each player. Where two players have the same colour, as in Shogi, the view has a `token` for them, a piece of theirs, which is shown instead.
- Choices offered by name appear as a row of buttons, or a scrolling list if there are more than four. Nothing is ever chosen for the player.
- A board can be zoomed and moved with two fingers or the wheel, as far as the scene says. Double tap goes back to the whole board. Panning never makes a move.
- Moving pieces slide to their place in about 200 ms. With reduced motion they appear there.
- The rules are one touch away: a button beside the name.
- "More" has: moves so far, players, restart, save as a file, report a problem, delete. Restart and delete ask first once there are moves to lose. A saved game is a `.ludsave` file that either app opens. The website also opens the `.save.json` files that it wrote before.
- Against the computer, undo takes back the player's last move and the answer to it, and "More" says so.

**Moves so far.** A list of what happened. Choosing one shows that position with "Back to the game" as the only action.

**Pass the device.** In games with secrets, a full screen with "Player 2's turn" and one button, "I am Player 2". Nothing of the position is behind it.

**The end.** The status line says who won, and the board stays visible. Two buttons: "Play again" and "Library".

**Settings.** Appearance (system, light, dark), show where pieces can go, show coordinates, animation, feel (haptics, iPhone only). Then what is stored on this device with a way to delete it, the words "Nothing leaves this device.", the version and "Report a problem" (website only), credits and licence. Both apps give the credits in the same words.

**Report a problem.** In "More", and wherever a game cannot be shown or go on. The player says what went wrong and gets one text from Rust (`engine/report.rs`): the words, the app and its version, the game with its options, the players, every move, and as its last line the saved game. They email, share, copy or save it. No app sends it by itself. The website opens such a text like a saved game, so whoever repairs the problem stands where the player stood. The address is in `web/src/name.ts` and `ios/App/State/Reports.swift`, backwards and in parts, so that programs that gather addresses do not find it. Never write it out in a file of this repository.

**When something goes wrong.** Say what happened and what to do, in place. A file with a mistake shows the message, the file name and the line, with that line of the text, as soon as it is opened. A file that lacks a definition asks for the file that has it. A game that needs a feature we leave out says which. Losing the engine is never the player's problem: the app starts it again from the last save and says so in one line.

## Behaviour

- Every change is saved before the next one can be made. Opening the app again returns to the same position.
- The computer thinks for about one second, in small steps, and half a second for each further move of the same turn. Any touch on undo, restart or back stops it. Once the engine says that it has nothing left to find out (`done`), the app waits for the rest of the second without asking again.
- Where the view has a `computerRefusal`, every seat is for a person, and its words say why.
- When players swap sides, as the second player may in Hex, whoever plays goes along. The `seat` of each player in the view says who plays them now.
- An answer that belongs to an older revision is dropped.
- The website sends commands to one Worker. If a command takes longer than expected the player can stop it, which ends the Worker and starts a new one from the last save.
- The iPhone app has one engine thread with a stack of 64 MB. Leaving a screen stops what it was waiting for.
- Nothing leaves the device unless the player sends it. No analytics, no accounts, no requests except for the website's own files.

## Reaching everyone

- Every spot has a label from Rust. VoiceOver and other screen readers can go through the spots that can be used, and hear the turn and the result announced.
- Keyboard on the website: arrow keys move between spots by direction, Enter picks, Escape lets go, U and R undo and redo. Focus is always visible.
- Buttons are at least 44 points high. On boards with smaller places a touch goes to the nearest usable place, and zoom helps.
- Smallest sizes that must work: 320 pixels wide on the website, iPhone SE for the app.
