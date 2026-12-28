# Tutorials

"Learn to play": a real game against a simple opponent, with a coach that says in plain words what is going on. Rust writes every word and decides every step (`crates/ludii-app/src/tutor`). The apps paint the coach's card and send back which button was pressed.

Status: a prototype on the website, waiting for the owner's word before it is built out.

## What the engine can say truthfully

| Source | Used for | How sure |
|---|---|---|
| The position and the legal moves | "These are your knights", where a piece can go now, "every move you have takes a piece" | Certain |
| What a move changed | "Black's pawn moved from E7 to E5", captures, promotions, dice used, scores, another turn | Certain |
| The rules for each kind of piece | "Steps one place forward onto an empty place" | Only for forms that are fully understood |
| The end rules | "You win if your opponent has no move left" | Only for forms that are fully understood |
| The texts that come with the game | Quoted and marked as the game's own words | As good as their author |

The engine reads the rules as the author wrote them, after options and definitions, the same tree that the game is built from.

Rules of wording:

- A rule is put into words only if every part of it is understood. An argument that the translator does not know makes it say nothing about that rule.
- What is left out is admitted: "There are other ways for this game to end."
- One idea in a sentence, everyday words, "you" for the learner, the players' own names for the others.
- Nothing about a hidden piece that the learner cannot see. What a move did is told only from what the learner saw before and sees after.
- No game is recognised by name, file or number.

No texts are written ahead of time by a model. Nothing is sent anywhere.

## How the player goes through it

Three goals are shown from the start and ticked off: **a turn**, **the pieces**, **how it ends**.

1. **Welcome.** What the game is, in its own words, and who you are.
2. **The pieces.** A card for each kind of piece, those that are told alike sharing one, eight cards at most. The pieces are ringed, one that can move is picked up so that its places show, and the card says how it moves where that is known. Where it is not, the game's own text is quoted.
3. **Your turn.** A hint that fits the moves there are (pick a piece, place one, choose a hole, choose a button). The player makes the move on the board.
4. **What happened.** What the move did, and, the first time, a remark on it: a capture, a promotion, turned pieces, a forced pass.
5. **Their turn.** One button. The opponent's move is made and described. Then 3 again, as long as the player likes. "How does it end?" is offered once the player has seen a whole turn, or has made four moves of a long one.
6. **How it ends.** The end rules in words, with the places they speak of ringed. Then the engine plays games from the start until one can be won by one move, and sets the player that move to find. If none is found, it shows the last move of a finished game. Where the count decides, the first finished game is shown.
7. **Done.** Play a real game, or go back.

The board marks where to touch only when there is a move to make. Undo, redo, restarting and changing seats are refused during a tutorial, and nothing can be moved in the other player's name. A tutorial is not stored.

## The opponent

It takes a capture until one has been seen, otherwise any move, and does not end the game if it can help it. It does not swap sides, and passes only when it must. The welcome says that it plays simply.

## Unusual games

| Kind of game | What the tutorial does |
|---|---|
| Dice | Says what was thrown at the start of a turn |
| Hidden pieces | Tells only what the learner sees. The ending is told in words, without a position to win |
| Everyone moves at once | The other players' choices are made with the learner's. No position to win |
| One player (puzzles) | No opponent and no position to win: the rules and the game's own words |
| Sowing | Words for picking up and sowing |
| Matches of several games | The first game only, and says so |
| Ends by counting | Shows a finished game and the score |
| Nobody takes turns | Refused, with the reason. The website offers no button |
| Nothing understood | The pieces, the turns and the game's own words. Short, but never wrong |
| An author's own file | The same. Without texts in the file there are no quotes |

## Limits of work

Every search spends from a budget and can be stopped. Looking for an ending is also limited by the work it does (3 million units of the engine's budget, and 200,000 legal moves). Most games take under a second natively, and large ones a few seconds, while the card says that it is working. The same seed gives the same lesson everywhere.

## How much it covers today

From running the tutorial of all 1,296 games through the engine, natively (26 December 2026):

| | Games |
|---|---|
| Reach the last card, with no crash and no screen without a way on | 1,295 |
| Refused, since nobody takes turns | 1 |
| Every way to end is put into words | 618 |
| Some of them are | 165 |
| None are, so the card says so and quotes the game | 512 |
| The player gets a winning move to find | 638 |
| The player is shown a finished game | 391 |
| Neither (hidden pieces, one player, or none found) | 266 |

Of 1,814 cards about pieces, 830 cannot say how the piece moves. The slowest step took 3.2 seconds. The words themselves were read for a handful of games only.
