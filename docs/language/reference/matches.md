# Matches of several games

A match plays several games that the app already knows and adds up their results:

```lud
(match "Best of Three"
    (players 2)
    (games {
        (subgame "Tic-Tac-Toe" next:0)
    })
    (end (if (>= (matchScore Mover) 2) (result Mover Win)))
)
```

## count Trials

Gives: number. Games: 1, such as board/war/replacement/eliminate/all/Bul.

How many games of the match are finished.

Form: `(count Trials [<type>])`

- type: Vertex | Edge | Cell. Does nothing here. Default: that of the board.

Example, as number:

    (count Trials)

## games

Gives: games. Games: 6, such as board/race/escape/Grand Trictrac, board/war/replacement/eliminate/all/Bul, board/race/escape/Julbahar.

The games of a match.

Form: `(games <game> | {<games> ..})`

- game: (subgame ...). One game that is played again and again.
- games: list of (subgame ...). The games, in order.

Examples, as games:

    (games (subgame "Tic-Tac-Toe"))
    (games { (subgame "Tic-Tac-Toe" next:1) (subgame "Yavalath" next:2) (subgame "Breakthrough" next:0) })

## match

Gives: game. Games: 6, such as board/race/escape/Grand Trictrac, board/war/replacement/eliminate/all/Bul, board/race/escape/Julbahar.

Several games, one after the other, with a score.

Form: `(match <name> [<players>] <games> <end>)`

- name: text. The name.
- players: players. The players. Default: (players 2).
- games: (games ...). The games, in order.
- end: (end ...). The rules that end the match. They are asked after every game.

Notes:

- A match has no equipment and no rules of its own.
- Its end rules see the finished games: (count Trials) is how many there are, and (matchScore P1) the points of a player.
- (result P1 Loss) does nothing in a match. Say who wins.

Example, as game:

    (match "Best of Three"
        (players 2)
        (games {
            (subgame "Tic-Tac-Toe" next:1)
            (subgame "Tic-Tac-Toe" next:0)
        })
        (end {
            (if (>= (matchScore P1) 2) (result P1 Win))
            (if (>= (matchScore P2) 2) (result P2 Win))
            (if (>= (count Trials) 5) (result Mover Draw))
        })
    )

## matchScore

Gives: number. Games: 6, such as board/race/escape/Grand Trictrac, board/war/replacement/eliminate/all/Bul, board/race/escape/Julbahar.

The points of a player in the match.

Form: `(matchScore <role>)`

- role: RoleType word. The player.

Example, as number:

    (matchScore P1)

## subgame

Gives: subgame. Games: 6, such as board/race/escape/Grand Trictrac, board/war/replacement/eliminate/all/Bul, board/race/escape/Julbahar.

One game of a match.

Form: `(subgame <name> [<option>] [next:<next>] [result:<result>])`

- name: text. The name of a game in the library.
- option: text. An option for it, as its heading and item: "Board Size/9x9".
- next: number. The number of the game that follows, from 0. Default: the next in the list, and the first after the last.
- result: number. How many points the winner gets. Default: 1.

Notes:

- The game has to be one that the app knows by its name. A match cannot contain a game that is written in the same file.
- Without result: a draw gives every player a point. With result: only a winner gets points.
- result: and next: are worked out at the end of the game, so that they can depend on the position: result:(score Mover).

Examples, as subgame:

    (subgame "Tic-Tac-Toe")
    (subgame "Hex" "Board Size/9x9" next:1)
    (subgame "Tic-Tac-Toe" result:2)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
