# What a player does: (move ...)

These rules make the moves that a player can choose from. They stand in `(play ...)` or in a piece, where `(forEach Piece)` asks for them. In a piece, the start is the place of the piece and need not be written.

What happens besides the move itself goes into `(apply ...)` of a part, for what belongs to the move such as a capture, or into `(then ...)`, for what follows. The same names without `move`, such as `(remove ...)` or `(hop ...)`, are effects: see captures.md and effects-moving.md.

Say where a move may end. A step or hop without a condition goes onto any place, also one that is taken: write `(to if:(is Empty (to)))`. A slide goes over empty places by itself, and `(to if:(is Enemy (who at:(to))) (apply (remove (to))))` lets it end on an enemy as well. A capture has to be said: a piece that lands on another without `(apply (remove (to)))` replaces it all the same, except in a game with stacks (stacks.md), where it then lies on top.

```lud
(game "Small Chess"
    (players {(player N) (player S)})
    (equipment {
        (board (square 5))
        (piece "Pawn" Each
            (or
                (move Step Forward (to if:(is Empty (to))))
                (move Step (directions {FR FL}) (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
            )
        )
        (piece "Rook" Each (move Slide Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to))))))
        (piece "King" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))
    })
    (rules
        (start {
            (place "Pawn1" (sites Row 1)) (place "Pawn2" (sites Row 3))
            (place "Rook1" {"A1" "E1"}) (place "Rook2" {"A5" "E5"})
            (place "King1" {"C1"}) (place "King2" {"C5"})
        })
        (play (forEach Piece))
        (end {
            (if (no Pieces Next "King") (result Mover Win))
            (if (no Moves Next) (result Mover Draw))
        })
    )
)
```

## move

Gives: moves. Games: 530 (3 only with an option), such as board/space/line/Selbia, board/space/connection/Chameleon, board/space/pattern/Spyramid.

Moves a piece from one place to another, wherever both are: board, hand or dice hand. The from part and the to part each give one place or a set of places, and every pair that passes the conditions is a choice.

Form: `(move <from> <to> [count:<count>] [copy:<copy>] [stack:<stack>] [<mover>] [(then ...)])`

- from: (from ...). Where a piece can come from. Places without a piece give no choice.
- to: (to ...). Where it can go. Without a condition a piece can also go on top of what is there, which it replaces.
- count: number. How many pieces of a pile move at once. Default: 1.
- copy: condition. True to leave the piece where it is and put a copy at the other place. Default: False.
- stack: true or false. True to move the whole stack. Default: False.
- mover: RoleType word. Who makes the move. Default: the player to move.

Notes:

- A replaced piece is gone without having been captured. For a capture write (to ... if:... (apply (remove (to)))).
- Use (from (handSite Mover)) for a hand with one place and (from (sites Hand Mover)) for a hand with several.

Examples, as moves:

    (move (from (last To)) (to (last From)))
    (move (from (handSite Mover)) (to (sites Empty)))
    (move (from (sites Occupied by:Mover)) (to (sites Empty)))
    (move (from (handSite Mover)) (to (sites Empty)) copy:True)

## move Add

Gives: moves. Games: 247 (1 only with an option), such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Gomoku.

Puts a new piece on the board. Without a piece it is the first piece of the player to move. Pieces that a player has in a hand are moved with (move (from (handSite Mover)) ...) instead, which takes them out of the hand.

Form: `(move Add [<what>] <to> [count:<count>] [stack:<stack>] [(then ...)])`

- what: (piece ...). The piece. Default: the piece whose number is that of the player to move.
- to: (to ...). Where it can go.
- count: number. How many pieces go there. Default: 1.
- stack: true or false. Changes nothing. Default: False.

Notes:

- A place can be occupied unless the to part says (sites Empty). Outside games of stacks the new piece then replaces the old one.
- With several pieces and a set of places, every pair is a choice.
- In a game with dice they are numbered before the pieces, so the default piece is then a die. Name the piece: (piece (id "Disc" Mover)).

Examples, as moves:

    (move Add (to (sites Empty)))
    (move Add (piece "Dot0") (to (sites Around (last To)) if:(is Empty (to))))
    (move Add (piece {"Disc1" "King1"}) (to (sites Empty)))

## move Bet

Gives: moves. Games: 2, such as math/hand/Morra, board/war/replacement/checkmate/chess/Acedrex de los Cuatros Tiempos.

Lets the player name a number, such as a guess or a stake. (amount Mover) is that number afterwards.

Form: `(move Bet [<who> | <role>] <range> [(then ...)])`

- who: (player ...). Whose number it is.
- role: RoleType word. Whose number it is, as a word such as Mover.
- range: range. The numbers to choose from. (max 5) begins at -1: write (range 0 5).

Example, as moves:

    (move Bet P1 (range 0 5))

## move Claim

Gives: moves. Games: 3, such as experimental/graph_theory/Onek Rong, experimental/Windflowers, board/space/connection/Fractal.

Takes a place, such as an edge between two points, by putting a piece of the player there. It does not ask whether the place is taken: say so with (sites Empty Edge).

Form: `(move Claim [<what>] <to> [count:<count>] [stack:<stack>] [(then ...)])`

- what: (piece ...). The piece that marks the claim. Default: the piece whose number is that of the player to move.
- to: (to ...). What can be claimed.
- count: number. Changes nothing in Java. Not in this version.
- stack: true or false. Changes nothing in Java. Not in this version.

Notes:

- What happens in (then ...) is worked out at the moment of the claim, before the piece is there.
- In a game with dice they are numbered before the pieces, so the default piece is then a die. Name the piece: (piece (id "Disc" Mover)).

Examples, as moves:

    (move Claim (to Edge (sites Empty Edge)))
    (move Claim (to Cell (sites Empty)))

## move Hop

Gives: moves. Games: 264 (1 only with an option), such as experimental/HopThrough, board/space/group/Groups, board/war/leaping/lines/Terhuchu (Small).

Jumps in a straight line over a piece, or a row of pieces, and lands behind it, as in Draughts.

Form: `(move Hop [<from>] [<directions>] [<between>] <to> [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- directions: directions. The directions of the move. Default: Adjacent.
- between: (between ...). What it can jump over, how many of them, how far away, and what happens to them. Default: any one place, empty or not.
- to: (to ...). Where it can land.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- Give the between part a condition. A (between ...) without if: never jumps, while a hop without any between part jumps over empty places too.
- Jumping does not capture. Write (apply (remove (between))) in the between part.
- (between before:3 after:2 (range 1 4) if:...) allows up to 3 empty places before the row, 1 to 4 pieces in it and up to 2 more places behind it.
- The row begins next to the piece, has no gap, and the piece lands right behind it, unless before: and after: say otherwise. With (exact 3) a row of two or four gives no jump, and with (range 1 3) every row of one to three does. Several (move Hop ...) in an (or ...) allow certain lengths only, such as one, three and five.
- To jump again with the same piece: (then (if (can Move (hop (from (last To)) ...)) (moveAgain))), and let the next move be (hop (from (last To)) ...) while (is Mover (prev)). The definition "HopSequenceCapture" has all of that.

Examples, as moves:

    (move Hop (from (last To)) (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Empty (to))))
    (move Hop (from (last To)) Orthogonal (between if:(is Occupied (between))) (to if:(is Empty (to))))

## move Leap

Gives: moves. Games: 116 (1 only with an option), such as board/race/fill/Aralzaa, board/race/reach/Jeson Mor, puzzle/planning/Knight's Tour.

Moves a piece along a path of single steps and turns, like the knight of chess, without looking at what stands on the way.

Form: `(move Leap [<from>] {{<walk> ..} ..} [forward:<forward>] [rotations:<rotations>] <to> [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- walk: list of lists of F | L | R. The paths. F is a step ahead, L and R are turns to the left and right. {F F L F} is the knight of chess to one side.
- forward: condition. True to keep only the ends that lie ahead of the piece. Default: False.
- rotations: condition. True to try each path from every orthogonal direction. Default: True.
- to: (to ...). Which ends are allowed. The condition is needed.

Notes:

- {{F F L F} {F F R F}} gives all eight moves of a knight. The definition "KnightWalk" stands for it.
- The path has to stay on the board all the way.
- forward:True needs a piece that faces one of the eight main directions.

Example, as moves:

    (move Leap (from (last To)) {{F F L F} {F F R F}} (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))

## move Pass

Gives: moves. Games: 224 (9 only with an option), such as board/space/line/Tic-Tac-Die, board/space/blocking/L Game, board/space/territory/Weiqi.

Lets the player do nothing. It is a choice among others inside (or ...), or the only one in the third place of an (if ...).

Form: `(move Pass [(then ...)])`

Notes:

- When a player has no move at all, the game itself passes for the player. No rule is needed for that. (no Moves Next) in the end rules sees it.
- (all Passed) is true when every player passed in turn.

Example, as moves:

    (move Pass)

## move Promote

Gives: moves. Games: 65, such as board/war/replacement/checkmate/chess/Viking Chess, board/war/replacement/checkmate/chaturanga/Chaturanga, board/war/replacement/eliminate/target/Let's Catch the Lion.

Replaces a piece by another one of the player's choice, where it stands.

Form: `(move Promote [<type>] [<locationFn>] <what> [<who> | <role>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- locationFn: number. The place of the piece. Default: (to). In (then ...) that is nothing: write (last To).
- what: (piece ...). What it can become, by name without the number of the player and with a role behind it: (piece {"Queen" "Rook"}) Mover. Without a role it wants the full names.
- who: (player ...). Whose the new piece is.
- role: RoleType word. Whose the new piece is, as a word such as Mover.

Notes:

- It is a turn of its own. The usual way: the move ends with (then (if (is In (last To) (sites Mover "Promotion")) (moveAgain))), and the play is (if (is Mover (prev)) (move Promote ...) (forEach Piece)). When there is nothing to choose, (promote ...) as an effect is simpler.

Example, as moves:

    (move Promote (last To) (piece {"Queen" "Knight" "Bishop" "Rook"}) Mover)

## move Propose

Gives: moves. Games: 14 (2 only with an option), such as board/war/replacement/eliminate/all/Surakarta, board/sow/two_rows/Enindji, board/space/group/Abrobad.

Makes a proposal to the other players, such as ending the game or swapping sides. They answer with (move Vote ...), and rules can ask (is Proposed ...) and (is Decided ...).

Form: `(move Propose [<message> | {<messages> ..}] [(then ...)])`

- message: text. What is proposed.
- messages: list of texts. Several proposals to choose from.

Notes:

- The text has to be asked for somewhere in the rules, such as in (is Proposed "End") or (move Vote "End"), or the file is refused.
- A proposal is not a vote. Let its player vote as well: (move Propose "End" (then (moveAgain))), and (if (is Proposed "End") (or (move Vote "End") (move Vote "No")) ...) in the play.

Examples, as moves:

    (move Propose "End")
    (move Propose "End" (then (moveAgain)))

## move Remove

Gives: moves. Games: 178 (2 only with an option), such as experimental/graph_theory/Nedilmarth, board/space/territory/BlooGo, math/nim/Chomp.

Takes a piece off the board, or the top piece of a stack, or the whole of a pile of equal pieces. Give one place or a set of places, not both.

Form: `(move Remove [<type>] [<site> | <sites>] [level:<level>] [at:<at>] [count:<count>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- site: number. The place of the piece.
- sites: sites. The places to choose from. Those without a piece give no choice.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.
- at: StartOfTurn | EndOfTurn. Whether the piece goes at once or at the end or start of the turn. Default: at once.
- count: number. How many pieces from the top of a stack. On a pile it does nothing: the whole pile goes. Default: 1.

Notes:

- This is a move of its own. A piece that is captured by another move goes in the (apply ...) or (then ...) of that move, as (remove ...).
- To let a player take some pieces of a pile, as in Nim, use (move Select ...) and set the number in its (then ...), or (move ... count:) into a hand.

Examples, as moves:

    (move Remove (sites Occupied by:Next))
    (move Remove (forEach (sites Occupied by:Next) if:(not (is Line 3 through:(site)))))

## move Select

Gives: moves. Games: 317 (4 only with an option), such as board/space/territory/Paintbucket, board/sow/two_rows/Waurie, board/space/line/Traffic Lights.

Lets the player choose a place, or one place and then another, without changing anything there. What the choice does is written in (then ...), with (last From) and (last To) for the chosen places.

Form: `(move Select <from> [<to>] [<mover>] [(then ...)])`

- from: (from ...). The place to choose. Default: (from).
- to: (to ...). A second place to choose, with (to) for it in its condition.
- mover: RoleType word. Who makes the choice. Default: the player to move.

Notes:

- Without a second place both (last From) and (last To) are the chosen place.
- This is how moves of sowing games start: (move Select (from (sites Mover) if:(< 0 (count at:(from)))) (then (sow))).
- In the condition of the from part both (from) and (to) are the place.

Examples, as moves:

    (move Select (from (sites Occupied by:Mover)) (then (remove (last To))))
    (move Select (from (sites Occupied by:Mover)) (to (sites Occupied by:Next)) (then (swap Pieces)))

## move Set

Gives: moves. Games: 6, such as board/space/connection/Coil, board/war/replacement/eliminate/target/Ploy, math/So Long Sucker.

Lets the player choose who is next, or turn a piece.

Form 1: `(move Set TrumpSuit <suit> | <suits> [(then ...)])` The player chooses the trump suit.

- suit: number. The suit.
- suits: (difference ...). The suits to choose from.

Form 2: `(move Set NextPlayer [<who> | <nextPlayers>] [(then ...)])` The player chooses who is next.

- who: (player ...). The player who is next.
- nextPlayers: list of numbers. The players to choose from.

Form 3: `(move Set Rotation [<to>] [{<directions> ..} | <direction>] [previous:<previous>] [next:<next>] [(then ...)])` The player turns a piece.

- to: (to ...). The piece that is turned. Default: (to (from)).
- directions: list of numbers. The directions the piece can be turned to, as numbers.
- direction: number. The direction the piece is turned to, as a number.
- previous: condition. True if the piece can turn one step back. Default: True.
- next: condition. True if the piece can turn one step on. Default: True.

Notes:

- Rotations are numbers from 0. How many there are depends on the board: 4 around a square with orthogonal directions only, 8 with diagonals, 6 on hexagons.
- (move Set Rotation) without anything else gives two choices: one step on and one step back. With a direction written, as in (move Set Rotation (to (last To)) 3 previous:False next:False), those two come on top unless they are turned off.

Examples, as moves:

    (move Set NextPlayer (player (mover)))
    (move Set Rotation)
    (move Set Rotation (to (last To)) next:False)

Not in this version, as moves:

    (move Set TrumpSuit (card Suit at:(handSite Shared)))

## move Shoot

Gives: moves. Games: 3, such as board/space/blocking/Amazons, board/space/blocking/Agapi, board/space/blocking/Hex Amazons.

Puts a new piece on a place that lies in a straight line from another, with only empty places between them, like the arrows of Amazons.

Form: `(move Shoot <what> [<from>] [<direction>] [<between>] [<to>] [(then ...)])`

- what: (piece ...). The piece that is shot.
- from: (from ...). Where the shot starts. Default: the place where the last move ended, (last To).
- direction: AbsoluteDirection word. Default: Adjacent, which has the diagonals on a square board of cells.
- between: (between ...). Has no effect, neither here nor in Java.
- to: (to ...). Which places the shot can pass and hit. It ends before the first that is not allowed. Default: empty places.

Examples, as moves:

    (move Shoot (piece "Dot0"))
    (move Shoot (piece "Dot0") Orthogonal (to if:(is Empty (to))))

## move Slide

Gives: moves. Games: 234 (5 only with an option), such as board/space/blocking/T'uk T'uk, board/space/line/Queen's Four, board/war/replacement/eliminate/target/Capture the Queen.

Moves a piece any number of places in a straight line, like a rook or a bishop, or along a track. It passes empty places only, unless the between part says otherwise.

Form: `(move Slide [<from>] [<track>] [<directions>] [<between>] [<to>] [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. One place, not a set. Default: the place of the piece in hand, (from).
- track: text. The track to follow instead of lines. "AllTracks" stands for every track.
- directions: directions. The directions of the move. Default: Adjacent.
- between: (between ...). Which places it can pass, how far it goes, and what happens on the way. Default: any distance over empty places.
- to: (to ...). A place where the slide can end by its condition, on top of the places it passes.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- The condition of the to part is about the place where the slide stops, not about every place it can reach. (to if:(is Enemy (who at:(to))) (apply (remove (to)))) means: all empty places on the way, and the first enemy.
- The slide stops at the first place that passes that condition. (to if:(is Empty (to))) and (to if:(not (is Friend (who at:(to))))) therefore let it go only one step where the way is free. Leave the to part out for a slide over empty places.
- To allow only some of the empty places as an end, put the condition into the apply part: (to (apply if:(is In (to) (sites Top)))).
- The distance is a range of the between part: (between (exact 2)), (between (max 3)).
- On a track of "AllTracks" the piece has to have gone round a bend before it can stop, as in Surakarta.

Examples, as moves:

    (move Slide (from (last To)))
    (move Slide (from (last To)) Orthogonal (to if:(is Enemy (who at:(to))) (apply (remove (to)))))
    (move Slide (from (last To)) Diagonal (between (max 3)))

## move Step

Gives: moves. Games: 501 (2 only with an option), such as board/space/blocking/Tugul Shodra, board/space/line/Shisima, board/race/fill/O-Pat-Kono.

Moves a piece to a place next to it. A place is next to another when a direction leads there in one step.

Form: `(move Step [<from>] [<directions>] <to> [stack:<stack>] [(then ...)])`

- from: (from ...). The piece that moves. Default: the place of the piece in hand, (from).
- directions: directions. The directions of the move. Default: Adjacent.
- to: (to ...). Which neighbours are allowed, and what happens there.
- stack: true or false. True to move the whole stack. Default: False.

Notes:

- Always give a condition: (to if:(is Empty (to))) for an empty place, (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))) to capture as well. Without a condition a piece steps on top of its friends and replaces them.
- The from part has to be one place, such as (from (last To)) or (from (from)). With a set of places, such as (from (sites Occupied by:Mover)), there are no moves at all: use (forEach Piece) or (forEach Site ...).
- Forward and the like follow the direction that the piece or its player faces: (piece "Pawn" P1 N ...), (player N).

Examples, as moves:

    (move Step (from (last To)) (to if:(is Empty (to))))
    (move Step (from (last To)) Orthogonal (to if:(is Empty (to))))
    (move Step (from (last To)) (directions {FR FL}) (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))

## move Swap

Gives: moves. Games: 10 (1 only with an option), such as board/space/group/Omny, board/space/territory/Paintscape, board/sow/two_rows/Li'b al-'Aqil.

Swaps two players, or the pieces of two places.

Form 1: `(move Swap Players <player1> <role1> <player2> <role2> [(then ...)])` Two players change sides: each has the pieces that the other had.

- player1: number. The first player, as a number.
- role1: RoleType word. The first player, as a word.
- player2: number. The second player, as a number.
- role2: RoleType word. The second player, as a word.

Form 2: `(move Swap Pieces [<locA>] [<locB>] [(then ...)])` Two pieces change places.

- locA: number. The first place. Default: (last From).
- locB: number. The second place. Default: (last To).

Notes:

- For the usual rule that the second player may take over the first move, write (meta (swap)) instead.

Examples, as moves:

    (move Swap Players P1 P2)
    (move Swap Pieces (last To) (last From))

## move Vote

Gives: moves. Games: 9, such as board/war/replacement/eliminate/all/Surakarta, board/sow/two_rows/Enindji, board/race/fill/Suffragetto.

Votes for a proposal of another player, or for something else. The votes are counted when there are as many of them as players.

Form: `(move Vote [<message> | {<messages> ..}] [(then ...)])`

- message: text. What the vote is for.
- messages: list of texts. Several things to choose from.

Notes:

- Every text has to be asked for somewhere in the rules, such as in (is Decided "End"), or the file is refused.
- If more than half of the votes are for the same text, (is Decided ...) is true for it from then on. In any case the proposals and votes are cleared.

Examples, as moves:

    (move Vote "End")
    (move Vote {"End" "Draw"})

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
