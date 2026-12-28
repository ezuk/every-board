# Setting up

Start rules stand in `(start {...})` before the play and are done once, in order. Pieces are named with the number of their player: "Pawn1", "Pawn2". Without start rules the board is empty.

A piece can only stand in a hand that the equipment has. To give each player pieces to bring in, write `(hand Each)` and `(place "Stone1" "Hand1" count:9)`, or let `(move Add ...)` take new pieces out of nowhere.

## count (piece to place)

Gives: piece to place. Games: 1, such as board/war/replacement/checkmate/chess/Chex.

A piece with a number, for a list in (place Random ...).

Form: `(count <item> <count>)`

- item: text. The name of the piece.
- count: number. How many.

Example, as piece to place:

    (count "Pawn1" 8)

## forEach (start rule)

Gives: start rule. Games: 1 (1 only with an option).

Does a start rule once for each player of a list.

Form: `(forEach <players> <startingRule>)`

- players: list of numbers. The players.
- startingRule: start rule. The rule, with Player or (player) for the player.

Example, as start rule:

    (forEach (players All) (set Score Player 10))

## forEach Player (start rule)

Gives: start rule. No game uses it.

Does a start rule once for each player.

Form: `(forEach Player <startingRule>)`

- startingRule: start rule. The rule, with Player or (player) for the player.

Example, as start rule:

    (forEach Player (set Score Player 10))

## forEach Site (start rule)

Gives: start rule. Games: 2 (1 only with an option), such as board/war/leaping/orthogonal/Chameleons.

Does a start rule once for each place of a set.

Form: `(forEach Site <regionFn> [if:<if>] <startingRule>)`

- regionFn: sites. The places.
- if: condition. Only places that pass this condition, with (site) for the place.
- startingRule: start rule. The rule, with (site) for the place.

Example, as start rule:

    (forEach Site (sites Top) if:(is Even (site)) (place "Pawn1" (site)))

## forEach Team (start rule)

Gives: start rule. Games: 1 (1 only with an option).

Does a start rule once for each team.

Form: `(forEach Team <startingRule>)`

- startingRule: start rule. The rule, with (team) for the players of the team.

Example, as start rule:

    (forEach Team (forEach (team) (set Hidden What at:1 to:Player)))

## forEach Value (start rule)

Gives: start rule. Games: 3, such as board/sow/two_rows/Galatjang, board/war/replacement/checkmate/chess/Chex, experimental/Zombego.

Does a start rule once for each number from one to another.

Form: `(forEach Value min:<min> max:<max> <startingRule>)`

- min: number. The first number.
- max: number. The last number.
- startingRule: start rule. The rule, with (value) for the number.

Example, as start rule:

    (forEach Value min:0 max:3 (place "Pawn1" (value)))

## place

Gives: start rule. Games: 721 (5 only with an option), such as board/space/blocking/T'uk T'uk, board/space/line/Selbia, board/race/fill/O-Pat-Kono.

Puts pieces on the board or in the hands at the start.

Form 1: `(place <item> [<container>] [<type>] [<loc>] [coord:<coord>] [count:<count>] [state:<state>] [rotation:<rotation>] [value:<value>])` On one place.

- item: text. The name of the piece, with the number of its player.
- container: text. "Hand" to put it in the hand of each player.
- type: Vertex | Edge | Cell. Default: that of the board.
- loc: number. The place, by number.
- coord: text. The place, by name.
- count: number. How many go on the place, as a pile. Default: 1.
- state: number. The state of the piece. Default: 0.
- rotation: number. The rotation of the piece. Default: 0.
- value: number. The value of the piece. Default: 0.

Form 2: `(place <item> [<type>] [{<locs> ..}] [<region>] [{<coords> ..}] [counts:{<counts> ..}] [state:<state>] [rotation:<rotation>] [value:<value>])` On several places.

- item: text. The name of the piece, with the number of its player.
- type: Vertex | Edge | Cell. Default: that of the board.
- locs: list of numbers. The places, by number.
- region: sites. The places, as a set.
- coords: list of texts. The places, by name.
- counts: list of numbers. One number, in braces, for the pile on every place.
- state: number. The state of the piece. Default: 0.
- rotation: number. The rotation of the piece. Default: 0.
- value: number. The value of the piece. Default: 0.

Notes:

- The name has the number of the player at its end: "Disc1" and "Disc2" for (piece "Disc" Each), "King1" for (piece "King" P1). A Neutral piece ends in 0: "Dot0". A Shared piece has no number, and neither have the pieces of a game for one player.
- For the hands leave the number out: (place "Disc" "Hand" count:9) gives every player nine of their own. (place "Disc1" "Hand1" ...) puts the wrong piece there if anything else comes before the discs in the equipment, here as in Java. For one hand, a Shared piece or a game for one player write (place "Ball" (handSite Shared) count:9).
- One place by name needs coord: in front, several places in braces do not.

Examples, as start rule:

    (place "Pawn1" (sites Row 1))
    (place "Pawn1" {"A2" "B2"})
    (place "King1" coord:"E1")
    (place "Pawn1" 0)
    (place "Pawn" "Hand" count:8)
    (place "Pawn1" (handSite P1) count:3)

## place Random

Gives: start rule. Games: 18 (1 only with an option), such as puzzle/planning/N Puzzles, board/space/blocking/Shut Off His Lights, board/space/territory/Inkblots.

Puts pieces on places that are drawn by chance.

Form 1: `(place Random [<region>] {<item> ..} [count:<count>] [state:<state>] [value:<value>] [<type>])` Single pieces on empty places.

- region: sites. The places to draw from. Default: all places of the board.
- item: list of texts. The names of the pieces.
- count: number. How many of each. Default: 1.
- state: number. The state of the pieces. Default: 0.
- value: number. The value of the pieces. Default: 0.
- type: Vertex | Edge | Cell. Default: that of the board.

Form 2: `(place Random {<pieces> ..} [count:{<count> ..}] [state:<state>] [value:<value>] <where> [<type>])` One stack, in an order drawn by chance.

- pieces: list of texts. The names of the pieces of the stack.
- count: list of numbers. How many of each. Default: 1.
- state: number. The state of the pieces. Default: 0.
- value: number. The value of the pieces. Default: 0.
- where: number. The place of the stack.
- type: Vertex | Edge | Cell. Default: that of the board.

Form 3: `(place Random {<items> ..} <where> [<type>])` One stack, with a number for each kind of piece.

- items: list of (count ...). The pieces with a number for each.
- where: number. The place of the stack.
- type: Vertex | Edge | Cell. Default: that of the board.

Examples, as start rule:

    (place Random {"Pawn1" "Pawn2"} count:4)
    (place Random (sites Top) {"Pawn2"} count:3)
    (place Random {(count "Pawn1" 4) (count "Pawn2" 4)} 5)

## set (start rule)

Gives: start rule. Games: 15 (2 only with an option), such as experimental/graph_theory/Nedilmarth, math/graph/Wagner, puzzle/planning/Maze.

Puts the first piece of a player on places, without naming the piece.

Form 1: `(set <role> [<type>] [<loc>] [coord:<coord>])` On one place.

- role: RoleType word. The player.
- type: Vertex | Edge | Cell. Default: that of the board.
- loc: number. The place, by number.
- coord: text. The place, by name.

Form 2: `(set <role> [<type>] [{<locs> ..}] [<region>] [{<coords> ..}])` On several places.

- role: RoleType word. The player.
- type: Vertex | Edge | Cell. Default: that of the board.
- locs: list of numbers. The places, by number.
- region: sites. The places, as a set.
- coords: list of texts. The places, by name.

Notes:

- It takes the piece with the number of the player, counting pieces in the order of the equipment and dice first. (place "Disc1" ...) says it more clearly.

Examples, as start rule:

    (set P1 (sites Top))
    (set P1 Vertex 5)

## set Amount

Gives: start rule. No game uses it.

Gives players an amount to bet with.

Form: `(set Amount [<role>] <value>)`

- role: RoleType word. The player. Default: all of them.
- value: number. The amount.

Example, as start rule:

    (set Amount 5000)

## set Cost

Gives: start rule. Games: 4, such as experimental/graph_theory/Ciri Amber, experimental/graph_theory/Onek Rong, experimental/graph_theory/OddEvenTree.

Gives places a cost, which (cost ...) reads.

Form: `(set Cost <value> [<type>] at:<at> | to:<to>)`

- value: number. The cost.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- to: sites. Several places.

Example, as start rule:

    (set Cost 5 Vertex at:10)

## set Count (start rule)

Gives: start rule. Games: 205, such as board/sow/two_rows/Waurie, puzzle/planning/Chuka, board/race/fill/Lelac.

Puts the same number of pieces on places, as seeds in the holes of a Mancala board.

Form: `(set Count <value> [<type>] at:<at> | to:<to>)`

- value: number. How many.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- to: sites. Several places.

Notes:

- The pieces are of the last kind in the equipment. It is meant for games with one kind of piece, such as (piece "Seed" Shared).

Examples, as start rule:

    (set Count 4 to:(sites Track))
    (set Count 5 at:10)

## set Phase

Gives: start rule. No game uses it.

Gives a place another colour of the board, which (phase of:...) reads.

Form: `(set Phase <value> [<type>] at:<at> | to:<to>)`

- value: number. The colour, as a number.
- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. One place.
- to: sites. Several places.

Notes:

- (sites Phase ...), and (phase of:...) with a place that never changes in a comparison, such as (= (phase of:3) 1), are worked out before the setup and keep the colours of the board, here as in Java.

Example, as start rule:

    (set Phase 1 Cell at:3)

## set RememberValue

Gives: start rule. Games: 47, such as board/sow/two_rows/Khrour, board/sow/three_rows/Selus (Massawa), experimental/Hordes Realm.

Stores numbers that (values Remembered ...) gives back.

Form: `(set RememberValue [<name>] <value> | <regionValue> [unique:<unique>])`

- name: text. A name for the list.
- value: number. One number.
- regionValue: sites. Places, whose numbers are stored.
- unique: condition. True to leave out numbers that are stored already. Default: False.

Example, as start rule:

    (set RememberValue 5)

## set Score (start rule)

Gives: start rule. Games: 40 (1 only with an option), such as board/war/leaping/diagonal/Alquerkonane, experimental/Ecosys, experimental/graph_theory/OddEvenTree.

Gives players a score to start with.

Form: `(set Score [<role>] <value>)`

- role: RoleType word. The player. It has to be given: Each for all of them.
- value: number. The score.

Examples, as start rule:

    (set Score P1 10)
    (set Score Each 25)

## set Team (start rule)

Gives: start rule. Games: 28 (1 only with an option), such as board/race/reach/Setichch, board/war/custodial/Awithlaknakwe, board/race/escape/Kawade Kelia.

Makes a team.

Form: `(set Team <index> {<roles> ..})`

- index: number. The number of the team, from 1.
- roles: list of RoleType words. Its players.

Notes:

- Every team needs a rule of its own: (set Team 1 {P1 P3}) (set Team 2 {P2 P4}).

Example, as start rule:

    (set Team 1 {P1 P3})

## start

Gives: start. Games: 1114 (6 only with an option), such as board/space/blocking/T'uk T'uk, board/space/line/Selbia, experimental/graph_theory/Nedilmarth.

Says how the game is set up: which pieces stand where, first scores, teams, values. The rules are done one after the other.

Form: `(start {<rules> ..} | <rule>)`

- rules: list of start rules. The rules, in order.
- rule: start rule. One rule.

Notes:

- Without it the board starts empty.

Examples, as start:

    (start {(place "Pawn1" (sites Bottom)) (place "Pawn2" (sites Top)) (place "Disc" "Hand" count:5)})
    (start (set Count 4 to:(sites Track)))

## split Deck

Gives: start rule. Not in this version: a file that uses it is refused.

Shares out a deck of cards.

Form: `(split Deck)`

Not in this version, as start rule:

    (split Deck)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
