# What a move changes besides pieces

Effects on everything that is not on the board: scores, whose turn it is, numbers that are kept, marks on places. Several effects need `(and {...})`, or `(seq {...})` if a later one has to see what an earlier one did.

## addScore

Gives: effect. Games: 90 (4 only with an option), such as board/space/territory/BlooGo, math/graph/MaxMatch, experimental/graph_theory/Ciri Amber.

Adds points to the score of a player. A negative number takes points away.

Form 1: `(addScore <player> | <role> <score> [(then ...)])` One player.

- player: (player ...). The player, by number.
- role: RoleType word. The player.
- score: number. How many points.

Form 2: `(addScore {<players> ..} | {<roles> ..} {<scores> ..} [(then ...)])` Several players, each with points of its own.

- players: list of numbers. Several players, by number.
- roles: list of RoleType words. Several players.
- scores: list of numbers. The points for each of them.

Examples, as consequence:

    (addScore Mover 50)
    (addScore {P1 P2} {50 10})

## bet

Gives: effect. No game uses it.

Sets the amount that a player bets. As a choice of the player it is (move Bet ...).

Form: `(bet <who> | <role> <range> [(then ...)])`

- who: (player ...). The player, by number.
- role: RoleType word. The player.
- range: range. The amounts. In (then ...) they are all set one after the other, so only the last counts.

Example, as consequence:

    (bet P1 (range 0 5))

## forget Value

Gives: effect. Games: 100 (1 only with an option), such as board/space/territory/Compart, board/hunt/Asalto, board/war/leaping/orthogonal/Kanguruh.

Takes a number out of a list that (remember Value ...) made, or all of them.

Form 1: `(forget Value [<name>] All [(then ...)])` All numbers. Without a name: those of every list.

- name: text. The name of the list. Default: the list without a name.

Form 2: `(forget Value [<name>] <value> [(then ...)])` One number.

- name: text. The name of the list. Default: the list without a name.
- value: number. The number.

Examples, as consequence:

    (forget Value "Used" All)
    (forget Value (count Pips))

## moveAgain

Gives: effect. Games: 642 (11 only with an option), such as board/space/blocking/Snailtrail, board/space/connection/Master Y, board/space/line/Connect6.

Gives the player another move before the turn passes on. The next move has (is Mover (prev)) true.

Form: `(moveAgain [(then ...)])`

Notes:

- The next move can be any move of the play rules. To allow only some, ask first whether it is a second move: (if (is Mover (prev)) A B).
- A player who has another move and cannot make one passes. To give it only if there is something to do: (if (can Move ...) (moveAgain)).

Examples, as consequence:

    (moveAgain)
    (if (is In (last To) (sites Mover)) (moveAgain))

## note

Gives: effect. Games: 14, such as board/space/connection/Coil, board/space/territory/Phantom Go, puzzle/planning/Wumpus World.

Shows a message to the players. It changes nothing in the game.

Form: `(note [player:<player>] <message> | <messageInt> | <messageIntArray> | <messageFloat> | <messageBoolean> | <messageRegion> | <messageRange> | <messageDirection> | <messageGraph> [to:<to>])`

- player: number. A player who is named at the start of the message.
- player: RoleType word. A player who is named at the start of the message.
- message: text. The message as text.
- messageInt: number. A number as the message.
- messageIntArray: list of numbers. A list as the message.
- messageFloat: decimal number. A decimal number as the message.
- messageBoolean: condition. A condition as the message.
- messageRegion: sites. Places as the message.
- messageRange: range. A range as the message.
- messageDirection: directions. Directions as the message.
- messageGraph: board shape. The message as a graph. Not in this version.
- to: (player ...). Who sees it. Default: everybody.
- to: RoleType word. Who sees it. Default: everybody.

Example, as consequence:

    (note "Opponent has played")

## propose

Gives: effect. Games: 2 (1 only with an option), such as experimental/Hops-a-Daisy Generalized.

Makes a proposal. As a choice of the player it is (move Propose ...).

Form: `(propose [<proposition> | {<propositions> ..}] [(then ...)])`

- proposition: text. The proposal.
- propositions: list of texts. Several proposals.

Notes:

- The rules have to ask for the text somewhere, as in (is Proposed "End"), or the file is refused.

Example, as consequence:

    (propose "End")

## remember State

Gives: effect. Games: 1, such as board/race/reach/Arimaa.

Stores the position, for (avoidStoredState ...).

Form: `(remember State [(then ...)])`

Example, as consequence:

    (remember State)

## remember Value

Gives: effect. Games: 104 (1 only with an option), such as board/space/territory/Compart, board/hunt/Asalto, board/war/leaping/orthogonal/Kanguruh.

Adds a number to a list that is kept until it is forgotten. (values Remembered ...) reads it.

Form: `(remember Value [<name>] <value> [unique:<unique>] [(then ...)])`

- name: text. The name of the list. Default: a list without a name.
- value: number. The number.
- unique: condition. True to leave out a number that is stored already. Default: False.

Example, as consequence:

    (remember Value "Used" (last To))

## set Count (effect)

Gives: effect. Games: 5 (1 only with an option), such as math/nim/Nim, board/race/escape/XII Scripta, board/war/replacement/eliminate/target/Kriegsspiel.

Changes how many pieces are on a place.

Form: `(set Count [<type>] at:<at> [level:<level>] <value> [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Changes nothing here.
- value: number. The number.

Notes:

- The place has to have a piece already. It is for piles and hands, not for stacks.

Example, as consequence:

    (set Count at:(last To) 10)

## set Counter

Gives: effect. Games: 46 (1 only with an option), such as board/space/blocking/Susan, board/war/replacement/eliminate/all/Surakarta, board/war/replacement/checkmate/chess/Half Chess.

Sets the counter of the game, which goes up by one after every move. (counter) reads it.

Form: `(set Counter [<newValue>] [(then ...)])`

- newValue: number. The number. Default: -1.

Notes:

- To end a game after a number of moves without a capture, write (set Counter) after every capture and ask for (counter) in the end rules. It is -1 there right after the capture, and one less than the number of moves since then: (= (counter) 49) is true after 50 moves without a capture.

Example, as consequence:

    (set Counter)

## set NextPlayer

Gives: effect. Games: 42, such as board/war/replacement/eliminate/all/Triad, board/space/connection/Coil, experimental/Faraday.

Says who moves next instead of the player whose turn it would be.

Form: `(set NextPlayer [<who> | <nextPlayers>] [(then ...)])`

- who: (player ...). The player, by number.
- nextPlayers: list of numbers. Several players: the last one counts.

Example, as consequence:

    (set NextPlayer (player (prev)))

## set Pending

Gives: effect. Games: 118 (3 only with an option), such as puzzle/planning/Chuka, board/war/leaping/orthogonal/Choko, board/race/escape/Laquet.

Leaves a mark for the next move, or marks places. (is Pending) and (sites Pending) read it in the play for the next move. In the (then ...) of that move it is already gone.

Form: `(set Pending [<value> | <region>] [(then ...)])`

- value: number. A number to leave instead of a plain mark.
- region: sites. The places to mark.

Notes:

- Typical use: a move that has to be followed by a special one says (then (and (set Pending) (moveAgain))), and the play is (if (is Pending) ... ...).

Examples, as consequence:

    (set Pending)
    (set Pending (sites Around (last To)))

## set Pot

Gives: effect. Games: 2, such as math/hand/Morra, board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos.

Sets the number that (pot) gives back, such as the stakes on the table.

Form: `(set Pot [<newValue>] [(then ...)])`

- newValue: number. The number. Default: -1.

Example, as consequence:

    (set Pot)

## set Score (effect)

Gives: effect. Games: 81 (2 only with an option), such as board/space/group/Spao, experimental/Ecosys, board/space/territory/Rolit.

Gives a player a score, instead of the one that was there.

Form: `(set Score <player> | <role> <value> [(then ...)])`

- player: (player ...). The player, by number.
- role: RoleType word. The player.
- value: number. The score.

Example, as consequence:

    (set Score P1 50)

## set State

Gives: effect. Games: 183 (4 only with an option), such as puzzle/planning/Buttons And Lights, board/space/group/Elea, board/space/line/Notakto.

Changes the state of a piece: a small number that the rules can use as they like, such as moved or not moved.

Form: `(set State [<type>] at:<at> [level:<level>] <value> [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.
- value: number. The state.

Notes:

- Every state starts as 0. (state at:...) reads it.
- Large states can be cut off without a message. Safe are those up to the largest state in the start rules, or up to the number of players and one if none is there. Write maxState:20 in the (piece ...) for more.

Example, as consequence:

    (set State at:(last To) 1)

## set Value

Gives: effect. Games: 115 (4 only with an option), such as experimental/Ecosys, board/space/line/Shiva, board/war/replacement/eliminate/all/Awangdu.

Changes the value of a piece, or of a player.

Form 1: `(set Value <player> | <role> <value> [(then ...)])` Of a player. (value Player ...) reads it.

- player: (player ...). The player, by number.
- role: RoleType word. The player.
- value: number. The value.

Form 2: `(set Value [<type>] at:<at> [level:<level>] <value> [(then ...)])` Of a piece. (value Piece at:...) reads it.

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.
- value: number. The value.

Notes:

- Values above 1024 can be cut off unless the (piece ...) says maxValue:.

Examples, as consequence:

    (set Value Mover 1)
    (set Value at:(last To) 10)

## set Var

Gives: effect. Games: 215 (1 only with an option), such as board/space/group/Manalath, math/Iterated Prisoners Dilemma, experimental/Unlace.

Stores a number until it is changed. (var ...) reads it.

Form: `(set Var [<name>] [<newValue>] [(then ...)])`

- name: text. A name. Each name has a number of its own.
- newValue: number. The number. Default: -1.

Notes:

- Give it a name. Without one, numbers larger than the board has places can be cut off without a message.
- Before it is set, (var ...) is -1. No start rule sets it, so ask for that: (if (= -1 (var "Holder")) 1 (var "Holder")).

Example, as consequence:

    (set Var "Captured" (last To))

## swap Pieces

Gives: effect. Games: 2, such as puzzle/planning/Buttons And Lights, board/space/blocking/Quantum Leap.

Lets two pieces change places.

Form: `(swap Pieces [<locA>] [<locB>] [(then ...)])`

- locA: number. The first place. Default: (last From).
- locB: number. The second place. Default: (last To).

Examples, as consequence:

    (swap Pieces)
    (swap Pieces 0 1)

## swap Players

Gives: effect. Games: 7 (1 only with an option), such as board/space/connection/Coil, board/space/territory/Tumbleweed, board/race/escape/Senet.

Lets two players change sides: each goes on with the pieces of the other. The player who swapped moves again.

Form: `(swap Players <player1> | <role1> <player2> | <role2> [(then ...)])`

- player1: number. The first player, by number.
- role1: RoleType word. The first player.
- player2: number. The second player, by number.
- role2: RoleType word. The second player.

Notes:

- For the pie rule, where the second player can take over the first move, write (meta (swap)) in the rules instead.

Example, as consequence:

    (swap Players P1 P2)

## trigger

Gives: effect. Games: 28 (2 only with an option), such as board/space/blocking/Tron, board/space/territory/Atari Go, board/war/custodial/ArdRi.

Records that something has happened to a player. (is Triggered ...) reads it, and it stays true for the rest of the game.

Form: `(trigger <event> <indexPlayer> | <role> [(then ...)])`

- event: text. A name for what happened.
- indexPlayer: number. The player, by number.
- role: RoleType word. The player.

Notes:

- The name only helps the reader: (is Triggered "A" P1) is true after any trigger for player 1, whatever its name, here as in Java. For several events use (set Var "A" 1) with a name for each.

Example, as consequence:

    (trigger "FlagCaptured" Next)

## vote

Gives: effect. Games: 2, such as board/war/replacement/eliminate/all/Surakarta, board/race/fill/Suffragetto.

Votes for a proposal. As a choice of the player it is (move Vote ...).

Form: `(vote [<vote> | {<votes> ..}] [(then ...)])`

- vote: text. What the vote is for.
- votes: list of texts. Several of them.

Notes:

- The rules have to ask for the text somewhere, as in (is Decided "End"), or the file is refused.

Example, as consequence:

    (vote "End")

## set Team (effect)

Gives: effect. Not in this version: a file that uses it is refused.

Changes the teams during the game.

Form: `(set Team <team> {<roles> ..} [(then ...)])`

- team: number. The index of the team.
- roles: list of RoleType words. The roleType of each player on the team.

Not in this version, as consequence:

    (set Team 1 {P1 P3})

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
