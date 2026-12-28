# Display review

A look at every picture of 127 games at the start, in the middle and at the end of a game, next to the picture that Java draws of the same position. The reviewer wrote none of the drawing. The question for each pair was the one a player would ask: whose piece is whose, what lies where, whose turn is it, what can I do, and is anything missing, covered, cut off, mirrored or somewhere else than in Java? Ours may look different on purpose (docs/DECISIONS.md) but must never show less.

Reviewed in December 2026, on the branch `display-review`. How to do it again is in docs/TESTING.md, "The display review".

## The games

`tools/oracle/display_sample.py` reads the full texts of all games and collects every setting of the display that one of them uses: 298 of them. It then chooses as few games as possible that have them all, the unusual games first. These are 102 games:

58 Holes, Agilidade, Bagh Guti, Battleships, Bide, Block, BreakBeer, Celticator, Chameleons, Chukaray, CoDi, Connect Four, Cylinder Chess, Flowers, Fractal, Freeze Frenzy, Futoshiki, Game of Solomon, Greatest Loss, Gyan Chaupar, Gygoreg, Hops-a-Daisy Generalized, Iterated Prisoners Dilemma, Janggi, Kakuro, Katro Bevohoka, Kriegspiel (Chess), Kriegsspiel, L'attaque, Let's Catch the Lion, Lifeline, Make Muster, Mastermind, Mehen, MensaSpiel, Millieu, Mini Wars, Morpion Solitaire, Morra, Mu Torere, MughrabiehSubgame, Murus Gallicus, Mutant Y^3, N Puzzles, Nebakuthana, Netted, Onyx, Patok, Pentalath, Phantom Go, Ploy, Polypods, Puluc, Qi Guo Xiangxi, Quathaxx, Rabbit Warrens, Radran, Residuel, Rithmomachia, Salta, Senet, Shisen-Sho, Shogi Puzzle, Short Assize, Sim, Six-Penny Madell, Skirt, Slimetrail, Sprout-R-Out, Spuzzle, Stairs, Sudoku Mine, Sudoku X, Suffragetto, Surakarta, Tablas Astronomias, Taktik, Tamman, Tank Tactics, Tawlbwrdd, Tenjiku Shogi, Three-Player Hex, Tibetan Jiuqi, Todas Tablas, Toguz Kumalak, Triad, Triple Tangle, Tsun K'i, Ultimate Tic-Tac-Toe, Um el Banat, Uxrijn Ever, Veloop (Hex), Veloop (Square), Windflowers, Windir, Xiang Hex, Xiangqi, Xonin Shatar (Simple), Y (Hex), Yahoudieh, Zombego, Zurgaan Tal.

25 more were added for what the texts do not tell, such as tiles that fill a cell, secrets, large pieces, very large boards and the open notes of earlier work:

Affinage, Andantino, Banqi, Bul, Chex, Dai Seireigi, DisPath, Ecosys, Geister, Gobblet Gobblers, L Game, Lasca, Monty Hall Problem, Pachisi, Pentomino, Quarto, Royal Game of Ur, Siryu (War), Slitherlink, Spyramid, SupplierSabotage, Taikyoku Shogi, Throngs, Trax, Tumbleweed.

| What | Covered by, for example |
| --- | --- |
| All 25 board styles | Backgammon in Yahoudieh and, written small, in MughrabiehSubgame, Board in Mutant Y^3, Chess in Salta, ConnectiveGoal in Three-Player Hex, Connect4 in Connect Four, Futoshiki in Futoshiki, Go in Phantom Go, Graph in Skirt, HoundsAndJackals in 58 Holes, Janggi in Janggi, Kakuro in Kakuro, Lasca in Lasca, Mancala in Toguz Kumalak, PenAndPaper in Morpion Solitaire, Shibumi in Spuzzle, Shogi in Tenjiku Shogi, SnakesAndLadders in Gyan Chaupar, Spiral in Mehen, Sudoku in Sudoku X, Surakarta in Surakarta, Table in Todas Tablas, Tafl in Tawlbwrdd, UltimateTicTacToe in Ultimate Tic-Tac-Toe, Xiangqi in Xiangqi; and boards without a style |
| All shapes of boards | squares, rectangles, diamonds, triangles, stars, prisms, limping hexagons, rings and spirals, four tilings of several shapes, celtic and quadhex boards, wedges, complete graphs, boards that authors cut, merge, shift, skew, rotate or number again, and games without a board |
| Pieces | 29 folders of pictures, among them chess, shogi, xiangqi, janggi, mahjong, stratego, armies, ploy, hands, hieroglyphs, letters and numbers, and pieces without a picture |
| Stacks and counts | all 11 ways of stacking, numbers for counts, mancala holes, columns in Yahoudieh and Tsun K'i, rings in Tamman |
| States and values | on pieces, in corners, as pictures, as colours, as rings of holes, as costs in Radran |
| Everything beside the board | hands, dice of all kinds, dominoes in Block, tiles in Trax and Pentomino, tracks, regions, scores, votes and offers. No game uses cards |
| Secrets | Banqi, Geister, Kriegspiel (Chess), Kriegsspiel, L'attaque, Phantom Go |

Every picture has its partner from Java. Shogi Puzzle has only a start and an end, because its recording has a single move.

## Found and repaired

Each repair is general, and has a test that fails without it.

| Fault | Seen in | Now |
| --- | --- | --- |
| Pieces had the picture of another set where the game extends the names of its pieces | 10 games, among them Janggi, Xiang Hex and Mini Wars | The pictures are included. `ludii check pieces` compares the picture of every piece with the one Java would choose |
| Nothing showed which line or chain ended a game | Taktik, Y (Hex), Onyx, Fractal, Pentalath, Andantino, Quarto, Spyramid | Golden rings, or dots on pieces that fill their place, and words for the screen reader |
| Marks covered part of a number, character or sign | Mini Wars, Tenjiku Shogi, Dai Seireigi, BreakBeer, Bide, Bul, Futoshiki | They go below or beside it. `ludii display` has a check for it |
| Numbers of covered pieces could be read by half | Yahoudieh and other columns | They are left out. The label still says them |
| The colour of the last move changed colours that matter | Triad, MensaSpiel | A frame instead of a tint |
| The last move could not be seen on pieces that fill their place | Trax, Chex, Andantino, Fractal | The frame lies on the piece |
| Text that the author puts on a piece had the colour of the piece | Throngs | Black with a light rim, as in Java. `ludii display` has a check for it |
| Symbols with a colour of their own had pale lines | SupplierSabotage | Dark lines |
| A stray character lay under pieces in the style of a tile | Chameleons | Only what the author puts there |
| Rings of cells, edges and points covered each other's pieces | Triple Tangle, Quarto | Rings lie as close to small pieces as they can |
| A large round piece had a square frame | Spyramid, Make Muster | A round one |
| Rings crossed the numbers of the same piece or the next one | L'attaque, Mini Wars, Dablot Prejjesne; numbers of hands in Pylos, Spire, Gobblet Gobblers and others | Lines have a gap where something is written |
| The mark for the winning line lay on the empty places above the columns | Connect Four | It lies on the four pieces |
| The place that the last piece left was not tinted if thin lines met there | Mu Torere | It is |
| Numbered balls covered each other's numbers in one hole | Laomuzhu, Yucebao | They lie side by side, with the plain seeds in a bow above |
| A tiny name peeped out from under the author's own picture | MensaSpiel | It is left out |
| Small characters lost strokes in the pictures of the library | Janggi | Outlines are kept closer to the true ones |
| The golden ring of the winning pieces cut the corners off square ones and lay across stacks | Quarto, Agilidade | It lies below the pieces |
| Letters on the board were smaller than in Java, with lines of the board through them | Bide, Polypods | They are as high as in Java, with a rim in the colour of the board |
| Marks framed only one cell of a piece that covers several | Block, Pentomino, L Game | They follow the sides of the whole piece |
| The last move could not be seen under a square tile with a number in its corner | Ecosys | A frame lies on the tile, open at the number. `ludii display` has a check for marks that pieces hide |
| The ring around a group of small pieces ran across them | Tamman, Gyan Chaupar | It lies below them |

## The open notes

- **Movement numbers in Mini Wars.** The small round numbers are the state of a unit: how far it can go. The rules ask for them and Java leaves them out. They are now at the lower left, where they cover neither the unit nor its strength.
- **Plates of lower pieces in a column.** Left out where another piece covers them, see above.
- **The dot on the first character in Tenjiku Shogi and Dai Seireigi.** It is the state that the rules keep of a piece once it could have been promoted, and Java leaves it out. It now stands in a free corner.
- **Pieces that look alike.** In Bide all pieces are discs that differ in their value, which only the numbers tell; Java does not show it at all. In Bul the sticks differ by colour, and prisoners by their number. Siryu has white sticks and black discs, and a small dot on discs that have moved, which Java does not show. In Mini Wars units had the picture of another set; each has its own now.

## Right, although Java looks different

- **Futoshiki:** in Java some signs point the wrong way, so that its own solution breaks them. Ours follow the rules.
- **Janggi** has no river. **Radran** shows the cost of edges only; Java also writes a 0 on every cell and point and covers some costs with it.
- **Secrets:** Java draws what a spectator may see, ours what the player at the turn may see.
- **Colours** of boards without colours of their own, wood, and pieces with an edge are ours (decision 18).
- **Writing on shogi pieces** stays upright when the piece belongs to the other side; Java turns it with the piece. The shape of the piece shows the side.
- Openings of games with dice show another throw, since a position without moves has no recording.

## Left as it is

- In Rithmomachia a pyramid shows its four parts side by side with tiny numbers. Java shows only the top one. The label names them all.
- The signs in the middle of the triangles of Mutant Y^3 are thinner than in Java, and can be read.
- The pieces of Pachisi and Bul are tiny on a telephone, as in Java. The board can be zoomed.
- In Geister both players have white pieces, as the author says. The direction tells them apart.
- In Sim the last line has a tint on both sides that is hard to see. The label tells it.

- In MensaSpiel prisoners and reserves have the picture of the same pyramid. Small plates tell them apart, and cover most of the pyramids in a pile; the count and the label say the rest. In Java they cannot be told apart.
- In Triple Tangle the line around a triangle that can be moved from crosses a piece on its edge.
- Blue rings cover the feet of figures that are wider than the ring, as in Short Assize and Senet. The figures can still be told apart.
- The ring of the last move is pale on yellow and orange boards, as in Tablas Astronomias and Lifeline.
- The leaf and the snail of Slimetrail are our own pictures; the snail looks the other way.

## The two apps side by side

`tools/dev/apps.py` puts what the website (in WebKit) and the iPhone app (in the simulator) painted next to each other: the 30 games of the painting sample, each at the opening, in play with a piece picked up, and as the picture of the library. These are 90 pairs. The program compares them without their letters, and all of them pass. Each pair was also looked at. Two differences were found, both in letters:

- Each app uses the font of its platform, so digits have slightly different forms.
- Browsers on a Mac paint light letters on dark somewhat bolder, which shows in the sums of Kakuro. The scene asks for the same weight in both.

The iPhone app was not looked at on a real iPhone, and boards were compared without what the apps draw around them.

## What a program keeps watching

- `ludii display` looks at all games, and now also finds marks on writing, writing that cannot be told from its ground, and equal pictures of pieces that differ.
- `ludii check pieces` compares the picture of each piece with the one Java would choose.
- `ludii check scenes`, also an ordinary test, compares twelve positions with their stored scenes in `fixtures/scenes`.

