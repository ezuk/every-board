# Moving and placing as an effect

The moves of moves.md without the word `move`. The player does not choose them. In `(then ...)` and `(apply ...)` all of them happen. In `(can Move ...)` they only answer whether there is one.

## add (effect)

Gives: effect. Games: 137 (1 only with an option), such as board/space/blocking/Slimetrail, board/space/territory/Paintbucket, puzzle/planning/Knight's Tour.

Puts a new piece on the board, as (move Add ...) does, without a choice of the player.

Form: `(add [<what>] <to> [count:<count>] [stack:<stack>] [(then ...)])`

- what: (piece ...). The piece. Default: the piece whose number is that of the player to move.
- to: (to ...). Where it can go.
- count: number. How many pieces go there. Default: 1.
- stack: true or false. Changes nothing. Default: False.

Notes:

- In (then ...) every move that it finds is done: (then (add (to (sites Empty)))) fills the board.
- In (then ...) the piece without a name is that of the player who just moved.

Examples, as consequence:

    (add (to (sites Empty)))
    (add (piece "Dot0") (to (sites Around (last To)) if:(is Empty (to))))
    (add (piece {"Disc1" "King1"}) (to (sites Empty)))

## claim

Gives: effect. Games: 4, such as math/graph/Dots and Boxes, board/space/territory/Pula, board/space/connection/ConHex.

Takes a place for the player, as (move Claim ...) does, without a choice of the player.

Form: `(claim [<what>] <to> [(then ...)])`

- what: (piece ...). The piece that marks the claim. Default: the piece whose number is that of the player to move.
- to: (to ...). What can be claimed.

Example, as consequence:

    (claim (to Cell (last To)) (then (and (addScore Mover 1) (moveAgain))))

## fromTo

Gives: effect. Games: 325 (2 only with an option), such as board/sow/two_rows/Wari, board/space/territory/Lava, board/space/group/Adere.

Moves a piece from one place to another, wherever both are, without a choice of the player. It sends a captured piece to a hand, for example.

Form: `(fromTo <from> <to> [count:<count>] [copy:<copy>] [stack:<stack>] [<mover>] [(then ...)])`

- from: (from ...). Where a piece can come from. Places without a piece give no choice.
- to: (to ...). Where it can go. Without a condition a piece can also go on top of what is there, which it replaces.
- count: number. How many pieces of a pile move at once. Default: 1.
- copy: condition. True to leave the piece where it is and put a copy at the other place. Default: False.
- stack: true or false. True to move the whole stack. Default: False.
- mover: RoleType word. Who makes the move. Default: the player to move.

Notes:

- (fromTo (from (to)) (to (handSite Next))) in the apply part of a move takes the piece there prisoner.

Examples, as consequence:

    (fromTo (from (last To)) (to (last From)))
    (fromTo (from (last To)) (to (handSite Mover)))
    (fromTo (from (last To)) (to (sites Empty)) copy:True)

## hop

Gives: effect. Games: 67 (8 only with an option), such as board/war/leaping/lines/Sumi Naga Game (War), board/hunt/Kaooa, board/war/leaping/orthogonal/Zuz Mel (5x5).

The jumps of (move Hop ...) where no player chooses, mostly inside (can Move ...) to see whether a piece can jump on.

Form: `(hop [<from>] [<directions>] [<between>] <to> [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- directions: directions. The directions of the move. Default: Adjacent.
- between: (between ...). What it can jump over, how many of them, how far away, and what happens to them. Default: any one place, empty or not.
- to: (to ...). Where it can land.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- Everything said about (move Hop ...) holds.

Examples, as consequence:

    (hop (from (last To)) (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Empty (to))))
    (hop (from (last To)) Orthogonal (between if:(is Occupied (between))) (to if:(is Empty (to))))

## leap

Gives: effect. Games: 2, such as experimental/N-Mesh, board/race/reach/Football Chess.

The leaps of (move Leap ...) where no player chooses, such as inside (can Move ...).

Form: `(leap [<from>] {{<walk> ..} ..} [forward:<forward>] [rotations:<rotations>] <to> [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- walk: list of lists of F | L | R. The paths. F is a step ahead, L and R are turns to the left and right. {F F L F} is the knight of chess to one side.
- forward: condition. True to keep only the ends that lie ahead of the piece. Default: False.
- rotations: condition. True to try each path from every orthogonal direction. Default: True.
- to: (to ...). Which ends are allowed. The condition is needed.

Notes:

- Everything said about (move Leap ...) holds.

Example, as consequence:

    (leap (from (last To)) {{F F L F} {F F R F}} (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))

## pass

Gives: effect. Games: 4, such as board/sow/two_rows/Duene, board/space/territory/Tumbleweed, board/war/replacement/eliminate/target/Kriegsspiel.

Does nothing. It fills a place where an effect is needed.

Form: `(pass [(then ...)])`

Example, as consequence:

    (pass)

## select

Gives: effect. Games: 5 (1 only with an option), such as experimental/Hops-a-Daisy Generalized, board/space/territory/Bug, experimental/Tennessee Waltz.

The choices of (move Select ...) where no player chooses, such as inside (can Move ...).

Form: `(select <from> [<to>] [<mover>] [(then ...)])`

- from: (from ...). The place to choose. Default: (from).
- to: (to ...). A second place to choose, with (to) for it in its condition.
- mover: RoleType word. Who makes the choice. Default: the player to move.

Examples, as consequence:

    (select (from (sites Occupied by:Mover)) (then (remove (last To))))
    (select (from (sites Occupied by:Mover)) (to (sites Occupied by:Next)) (then (swap Pieces)))

## shoot

Gives: effect. No game uses it.

The shots of (move Shoot ...) where no player chooses.

Form: `(shoot <what> [<from>] [<direction>] [<between>] [<to>] [(then ...)])`

- what: (piece ...). The piece that is shot.
- from: (from ...). Where the shot starts. Default: the place where the last move ended, (last To).
- direction: AbsoluteDirection word. Default: Adjacent, which has the diagonals on a square board of cells.
- between: (between ...). Has no effect, neither here nor in Java.
- to: (to ...). Which places the shot can pass and hit. It ends before the first that is not allowed. Default: empty places.

Examples, as consequence:

    (shoot (piece "Dot0"))
    (shoot (piece "Dot0") Orthogonal (to if:(is Empty (to))))

## slide

Gives: effect. Games: 27 (1 only with an option), such as board/war/replacement/eliminate/target/Shogun, board/space/line/Boop, board/war/replacement/checkmate/chess/Scachs.

The slides of (move Slide ...) where no player chooses, such as inside (can Move ...) or (sites To ...).

Form: `(slide [<from>] [<track>] [<directions>] [<between>] [<to>] [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- track: text. The track to follow instead of lines. "AllTracks" stands for every track.
- directions: directions. The directions of the move. Default: Adjacent.
- between: (between ...). Which places it can pass, how far it goes, and what happens on the way. Default: any distance over empty places.
- to: (to ...). A place where the slide can end by its condition, on top of the places it passes.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- Everything said about (move Slide ...) holds.

Examples, as consequence:

    (slide (from (last To)))
    (slide (from (last To)) Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
    (slide (from (last To)) Diagonal (between (max 3)))

## step

Gives: effect. Games: 42 (3 only with an option), such as board/space/blocking/Claustro, experimental/Conflagration and Keep-a-riding, board/hunt/Go with the Floe.

The steps of (move Step ...) where no player chooses, such as inside (can Move ...) or (then ...).

Form: `(step [<from>] [<directions>] <to> [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. Default: the place of the piece in hand, (from).
- directions: directions. The directions of the move. Default: Adjacent.
- to: (to ...). Which neighbours are allowed, and what happens there.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- Everything said about (move Step ...) holds.
- In (then ...) every step that it finds is done, one after the other.

Examples, as consequence:

    (step (from (last To)) (to if:(is Empty (to))))
    (step (from (last To)) Orthogonal (to if:(is Empty (to))))
    (step (from (last To)) (directions {FR FL}) (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
