# Hidden information

Hidden information says what a player cannot see. The rules of the game still know everything. The computer player of this app goes by what its player can see. It cannot play a game in which pieces are hidden and all players move at the same time.

```lud
(game "Blind Steps"
    (players 2)
    (equipment {
        (board (square 5))
        (piece "Spy" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))
        (piece "King" Each (move Step (to if:(is Empty (to)))))
    })
    (rules
        (start {
            (place "Spy1" {"A1" "B1" "D1" "E1"}) (place "King1" {"C1"})
            (place "Spy2" {"A5" "B5" "D5" "E5"}) (place "King2" {"C5"})
            (set Hidden What (sites Bottom) to:P2)
            (set Hidden What (sites Top) to:P1)
        })
        (play (forEach Piece))
        (end (if (no Pieces Next "King") (result Mover Win)))
    )
)
```

## is Hidden

Gives: condition. Games: 2, such as board/race/reach/Sneakthrough, board/space/blocking/Banqi.

Whether something at a place is hidden from a player.

Form: `(is Hidden [<dataType>] [<type>] at:<at> [level:<level>] to:<to>)`

- dataType: What | Who | State | Count | Rotation | Value. What is asked about. Default: everything.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. The place.
- level: number. The place in the stack, from the bottom. Default: 0.
- to: (player ...). The player, as (player ...) or as a word.
- to: RoleType word. The player, as (player ...) or as a word.

Notes:

- Without a word it asks whether everything is hidden. A place of which only What is hidden is not.
- With a place and a player that never change, such as at:5 to:P1, it is worked out once before the game and is always false, here as in Java. Use (is In 5 (sites Hidden What to:P1)).

Examples, as condition:

    (is Hidden What at:(to) to:Mover)
    (is Hidden at:(to) to:Next)

## set Hidden (effect)

Gives: effect. Games: 17 (2 only with an option), such as puzzle/planning/Monty Hall Problem, dominoes/Block, board/space/territory/Phantom Go.

Hides places from a player, or shows them again. In (then ...) and other effects.

Form: `(set Hidden [<dataType> | {<dataTypes> ..}] [<type>] at:<at> | <region> [level:<level>] [<value>] to:<to> [(then ...)])`

- dataType: What | Who | State | Count | Rotation | Value. The one thing that is hidden. Default: everything.
- dataTypes: list of What | Who | State | Count | Rotation | Value. Several things that are hidden.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- region: sites. Several places.
- level: number. The place in the stack, from the bottom. Default: 0.
- value: condition. False shows it again. Default: True.
- to: (player ...). The player who cannot see it, as (player ...) or as a word. All, Enemy and the like stand for several.
- to: RoleType word. The player who cannot see it, as (player ...) or as a word. All, Enemy and the like stand for several.

Notes:

- What is hidden goes along when the piece moves: the new place is hidden and the old one is not. A piece that moves onto a hidden place, as in a capture, brings its own secrets and takes away those of the place. In games with stacks it does not go along: hide the new place again in (then ...).
- What hides which piece it is, and leaves its owner to be seen. Without a word the place looks empty to that player.
- The rules see everything. (what at:...) gives the piece also when the player to move cannot see it.

Examples, as consequence:

    (set Hidden What at:(last To) to:P2)
    (set Hidden (sites Occupied by:Mover) to:Next)
    (set Hidden at:(last From) False to:Next)
    (set Hidden {What Count} at:(last To) to:All)

## set Hidden (start rule)

Gives: start rule. Games: 13 (2 only with an option), such as puzzle/planning/Monty Hall Problem, dominoes/Block, board/race/reach/Sneakthrough.

Hides places from a player from the start.

Form: `(set Hidden [<dataType> | {<dataTypes> ..}] [<type>] at:<at> | <region> [level:<level>] [<value>] to:<to>)`

- dataType: What | Who | State | Count | Rotation | Value. The one thing that is hidden. Default: everything.
- dataTypes: list of What | Who | State | Count | Rotation | Value. Several things that are hidden.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- region: sites. Several places.
- level: number. The place in the stack, from the bottom. Default: 0.
- value: condition. False shows it again. Default: True.
- to: RoleType word. The player who cannot see it.

Notes:

- Write it after the (place ...) of the pieces.

Examples, as start rule:

    (set Hidden What at:5 to:P1)
    (set Hidden What (sites Occupied by:P1) to:P2)
    (set Hidden {What Who} (sites Top) to:P1)

## sites Hidden

Gives: sites. Games: 4 (1 only with an option), such as board/space/territory/Phantom Go, board/war/replacement/eliminate/all/Battleships, board/space/blocking/Banqi.

The places where something is hidden from a player.

Form: `(sites Hidden [<dataType>] [<type>] to:<to>)`

- dataType: What | Who | State | Count | Rotation | Value. What is asked about. Default: everything.
- type: Vertex | Edge | Cell. Default: that of the board.
- to: (player ...). The player, as (player ...) or as a word.
- to: RoleType word. The player, as (player ...) or as a word.

Examples, as sites:

    (sites Hidden to:Mover)
    (sites Hidden What to:(player (next)))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
