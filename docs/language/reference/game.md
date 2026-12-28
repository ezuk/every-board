# The parts of a game

A game has a name, players, equipment and rules. This is a complete one:

```lud
(game "Five in a Row"
    (players 2)
    (equipment {
        (board (square 9))
        (piece "Stone" Each)
    })
    (rules
        (play (move Add (to (sites Empty))))
        (end (if (is Line 5) (result Mover Win)))
    )
)
```

In a turn the engine works out the list of all moves that `(play ...)` gives. The player takes one of them. Its effects are done, first those of `(apply ...)` and then those of `(then ...)`. After that the end rules are asked. If none ends the game, the turn passes to the next player.

Everything in the rules is a number to compare: a place, a player (P1 is 1, nobody is 0), a kind of piece, a state, a value. -1 stands for nothing or nowhere.

## equipment

Gives: all equipment. Games: 1290, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

Everything the game is played with: one board, and pieces, dice, hands, tracks, regions and maps.

Form: `(equipment {<items> ..})`

- items: list of equipment. The parts, in any order.

Notes:

- The pieces are numbered in the order in which they stand here, dice first. (piece "Disc" Each) counts once for every player.

Example, as all equipment:

    (equipment { (board (square 3)) (piece "Disc" P1) (piece "Cross" P2) })

## game

Gives: game. Games: 1290, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

A whole game: its name, players, equipment and rules, in this order.

Form: `(game <name> <players> [<mode>] <equipment> <rules>)`

- name: text. The name.
- players: players. The players.
- mode: mode. How the players take turns. Default: one after the other.
- equipment: (equipment ...). Everything the game is played with.
- rules: rules. The rules.

Notes:

- Definitions, options and rulesets stand before or after it in the file, the metadata at the end. See GRAMMAR.md.

Example, as game:

    (game "Tic-Tac-Toe"
        (players 2)
        (equipment {
            (board (square 3))
            (piece "Disc" P1)
            (piece "Cross" P2)
        })
        (rules
            (play (move Add (to (sites Empty))))
            (end (if (is Line 3) (result Mover Win)))
        )
    )

## metadata

Gives: metadata. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

What the file says about its game, and how the game looks. It is the last thing in a file and changes no rule.

Form: `(metadata [<info>] [<graphics>])`

- info: (info ...). Name, rules in words, source and so on.
- graphics: (graphics ...). How the game looks.

Notes:

- (ai ...) and (recon ...) can stand here as well. They are for Ludii's own computer players and for research on lost games, and do nothing in this version.

Example, as metadata:

    (metadata (info { (description "Description of The game") (source "Source of the game") (version "1.0.0") (classification "board/space/territory") (origin "Origin of the game.") }) (graphics { (board Style Go) (player Colour P1 (colour Black)) (player Colour P2 (colour White)) }) (ai (bestAgent "UCT")) )

## mode

Gives: mode. Games: 3, such as math/Iterated Prisoners Dilemma, math/hand/Rock-Paper-Scissors, math/hand/Morra.

How the players take turns.

Form: `(mode <mode>)`

- mode: Alternating | Simultaneous | Simulation. The way.

Notes:

- Alternating is the usual way and need not be written.
- Simultaneous: all players choose a move and then all are made. Every move has to say whose it is: (or (move Select (from (sites P1)) P1) (move Select (from (sites P2)) P2)). Without that only the player to move has a choice.
- Simulation, with (players 0): all moves that are found are made at once, as in the Game of Life.

Examples, as mode:

    (mode Simultaneous)
    (mode Simulation)

## play

Gives: play. Games: 1290, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

What the player to move can do. All the moves it gives are the choices.

Form: `(play <moves>)`

- moves: moves. The moves.

Notes:

- A player without a move passes by force. When all players pass one after the other the game ends in a draw: say in (end ...) what happens to a player who cannot move, usually (if (no Moves Next) (result Next Loss)).
- A game in which a player may pass needs (move Pass) among the moves.

Example, as play:

    (play (forEach Piece))

## player (player)

Gives: player. Games: 181, such as board/space/blocking/Dodo, board/space/line/Roll-Ing to Four, board/race/reach/Knightthrough.

One player, with the direction that the pieces of the player face.

Form: `(player <direction>)`

- direction: compass direction. The direction.

Notes:

- A name or a colour goes into the metadata: (player Name ...), (player Colour ...).

Example, as player:

    (player N)

## players (players)

Gives: players. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

How many players there are, 0 to 16, or which way each of them faces.

Form 1: `(players {<players> ..})` With directions.

- players: list of (player ...). One (player ...) for each.

Form 2: `(players <numPlayers>)` By number.

- numPlayers: whole number. How many.

Notes:

- The direction of a player is that of all pieces without one of their own. It is what Forward means for them. Without directions all pieces face N: write (players {(player N) (player S)}) as soon as something moves Forward.
- Teams are made with (set Team ...) in the start rules.

Examples, as players:

    (players {(player N) (player S)})
    (players 2)

## rules (rules)

Gives: rules. Games: 1290, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

How the game is set up, what a player can do, and how it ends.

Form 1: `(rules [<meta>] [<start>] <play> <end>)` The same moves all through the game.

- meta: (meta ...). Rules for every move, such as (swap) or (no Repeat).
- start: (start ...). How the game is set up. Default: an empty board.
- play: (play ...). What a player can do.
- end: (end ...). How the game ends.

Form 2: `(rules [<meta>] [<start>] [<play>] phases:{<phases> ..} [<end>])` With phases.

- meta: (meta ...). Rules for every move, such as (swap) or (no Repeat).
- start: (start ...). How the game is set up. Default: an empty board.
- play: (play ...). The moves for phases that have none of their own.
- phases: list of phase. The phases, in order.
- end: (end ...). The endings for phases that have none of their own.

Examples, as rules:

    (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win))))
    (rules (meta (swap)) (start (place "Disc1" (sites Bottom))) (play (forEach Piece)) (end (if (no Pieces Next) (result Mover Win))))
    (rules (start (place "Ball" "Hand" count:3)) phases:{ (phase "Placement" (play (move (from (handSite Mover)) (to (sites Empty)))) (nextPhase Mover (is Empty (handSite Mover)) "Movement")) (phase "Movement" (play (forEach Piece))) } (end (if (is Line 3) (result Mover Win))))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
