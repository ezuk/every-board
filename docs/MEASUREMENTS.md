# Measurements

What was measured, when and how. Numbers from a busy Mac are higher than those from an idle one, so compare two builds one straight after the other.

## Speed of the engine

`ludii speed [game...]` plays 12 varied games, or those named, at random and always the same way. Every step is timed several times, and the fastest time counts.

| Column | Meaning |
| --- | --- |
| read | reading the text of the game, with every shared definition put in its place, in milliseconds |
| build | making the board and the rules from it, in milliseconds |
| legal | working out the legal moves of a position, in microseconds |
| apply | making a move and working out the legal moves after it, in microseconds |
| copy | copying a position, in microseconds |
| replay | playing a whole random game again, in milliseconds |
| playouts | random games in a second |
| search | the same while the computer opponent thinks |
| turns | the turns of a random game. It is stopped after 1,000 |

On 24 December 2026, on an Apple M5 with a load of 13 from other programs:

| Game | read ms | build ms | legal µs | apply µs | copy µs | replay ms | playouts/s | search/s | turns |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Tic-Tac-Toe | 0.1 | 0.3 | 0.2 | 0.8 | 0.1 | 0.0 | 150,984 | 64,330 | 9 |
| Chess | 3.5 | 18.8 | 115 | 170 | 0.6 | 106 | 13.3 | 6.9 | 442 |
| Xiangqi | 4.7 | 13.7 | 307 | 330 | 0.8 | 418 | 3.0 | 0.0 | 1,000 |
| English Draughts | 3.5 | 15.7 | 8.2 | 15.5 | 2.0 | 1.5 | 901 | 382 | 72 |
| Amazons | 0.6 | 29.9 | 7.7 | 14.9 | 0.4 | 4.4 | 494 | 194 | 136 |
| Reversi | 1.4 | 15.6 | 55 | 60 | 1.1 | 7.3 | 266 | 98 | 63 |
| Yavalath | 0.7 | 17.5 | 10.6 | 14.1 | 1.3 | 0.2 | 3,648 | 1,155 | 20 |
| Oware | 0.9 | 2.5 | 47 | 48 | 1.7 | 8.6 | 127 | 72 | 165 |
| Backgammon | 8.2 | 4.3 | 30 | 33 | 2.5 | 24.9 | 140 | 45 | 219 |
| Chinese Checkers | 4.3 | 56.2 | 31 | 31 | 1.0 | 28.8 | 32 | 37 | 1,000 |
| Konane | 2.2 | 29.0 | 8.7 | 33.9 | 1.1 | 10.6 | 339 | 158 | 87 |
| Surakarta | 1.2 | 14.3 | 11.0 | 24.6 | 0.5 | 8.4 | 187 | 42 | 217 |

Not yet reached: 100 microseconds for the legal moves of chess, and 10 milliseconds for a random game of it.

## The computer opponent

`ludii check computer` for all 1,296 games, on 24 December 2026: 1,295 pass with 7,573 moves, and Game of Life has no turns to play. The computer has a second to think in the apps. The latest choice came after 1.7 seconds, and every search stopped within a quarter of a second after it was told to. It won at once in 1,533 positions and stopped the next player in 999. The Mac was so busy that one game of draughts was looked at twice.

`ludii duel core`: 200 games against random moves, half of them in each seat, with 500,000 units of work for each move. On a Mac that is not busy this takes well under the second that the apps allow.

| Game | Won | Drawn | Lost |
| --- | ---: | ---: | ---: |
| Tic-Tac-Toe | 200 | 0 | 0 |
| Hex | 199 | 0 | 1 |
| English Draughts | 200 | 0 | 0 |
| Chess | 191 | 9 | 0 |
| Oware | 198 | 1 | 1 |
| Backgammon | 183 | 0 | 17 |

Before the computer looked at the pieces that a move takes and loses, it won 10 of 20 games of Chess and drew the others. With so little work it is weaker than before where taking pieces helps the opponent: in Lines of Action it won 15 of 20 games instead of 19. With four times the work, which is still less than in the apps, it won 10 of 10 games there and in Chess.

## More plays against Java

`tools/oracle/traces.py check --seeds 1-20 --game-turns 300` is made for the release: 20 plays of up to 300 turns of every game. It has not been run for all games.

On 24 December 2026 it was tried on five small games with 20 plays each (Backgammon, Oware, Gomoku, English Draughts, Konane) and on 61 plays of 59 games from all over the collection. All 161 plays agreed with Java at every turn. 26 of them were cut off at 300 turns, so their ending was not compared. The 61 plays took 63 seconds with three Java programs and wrote 267 MB, which were deleted batch by batch. For all 25,920 plays that means about 7 to 8 hours and 113 GB written in passing. On the disk at once is one batch of 60 plays, up to about 5 GB.
