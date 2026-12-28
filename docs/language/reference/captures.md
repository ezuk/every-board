# Capturing and changing pieces

Effects that take or change pieces. They stand in `(apply ...)` of a move, in `(then ...)`, or in `apply:` of a rule like `(sow ...)`. None of them is a move by itself: for a player who takes a piece off the board as a move, use `(move Remove ...)`.

Captures by surrounding are asked after the move, from the place where it ended:

```lud
(game "Small Tafl"
    (players 2)
    (equipment {
        (board (square 7))
        (piece "Hunter" Each (move Slide Orthogonal
            (then (custodial (from (last To)) Orthogonal
                (between (max 1) if:(is Enemy (who at:(between))) (apply (remove (between))))
                (to if:(is Friend (who at:(to))))
            ))
        ))
    })
    (rules
        (start { (place "Hunter1" (sites Bottom)) (place "Hunter2" (sites Top)) })
        (play (forEach Piece))
        (end (forEach Player if:(<= (count Pieces Player) 1) (result Player Loss)))
    )
)
```

## attract

Gives: effect. Games: 1, such as board/space/group/Feed the Ducks.

Pulls the pieces on the lines from a place towards it, until no gap is left between them.

Form: `(attract [<from>] [<direction>] [(then ...)])`

- from: (from ...). The place that attracts. Default: (from (last To)).
- direction: AbsoluteDirection word. The lines. Default: Adjacent, which has the diagonals on a square board of cells.

Notes:

- Only the pieces move: their state, value and direction are lost.

Example, as consequence:

    (attract (from (last To)) Diagonal)

## custodial

Gives: effect. Games: 39 (1 only with an option), such as board/war/custodial/El-Mthaltha, board/space/line/CustAndantino, board/space/pattern/Hexade.

Captures a row of pieces between the piece that just moved and another piece in line, as in Tafl games and Reversi.

Form: `(custodial [<from>] [<directions>] [<between>] [<to>] [(then ...)])`

- from: (from ...). The first end. Default: (from (last To)).
- directions: AbsoluteDirection word. The lines. Default: Adjacent, which has the diagonals on a square board of cells.
- between: (between ...). How many places can be in between, what stands on them, and what happens to each. Give both a condition and an effect.
- to: (to ...). What has to be at the other end.

Notes:

- Always write the conditions with who. Without them the engine, like Java, compares the number of the place with the players, which is never what is wanted.
- The number of places in between is a range: (between (max 1) ...) for exactly one piece, as in Tafl. Without a range a whole row is taken.
- To count the edge of the board or a corner as an end, use (to if:(or (is Friend (who at:(to))) (is In (to) (sites Corners)))).
- The definition "CustodialCapture" is the usual form.

Example, as consequence:

    (custodial (from (last To)) Orthogonal (between (max 1) if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Friend (who at:(to)))))

## directional

Gives: effect. Games: 2, such as board/war/direction/linear/Fanorona, board/war/direction/linear/Vela.

Does something to every piece in line behind a place, without gaps, as in the approach and withdrawal of Fanorona.

Form: `(directional [<from>] [<directions>] [<to>] [(then ...)])`

- from: (from ...). Where the line starts. Its first place is the one after it. Default: (from (last To)).
- directions: directions. The directions of the line. Default: the direction of the last move.
- to: (to ...). Which pieces belong to the line and what happens to each. Give both a condition and an effect.

Notes:

- Without an effect nothing is removed: the default of Java names the wrong place.
- A (then ...) inside it is never done, here as in Java. Put what follows next to it: (then (and (directional ...) (moveAgain))).

Example, as consequence:

    (directional (from (last To)) (to if:(is Enemy (who at:(to))) (apply (remove (to)))))

## enclose

Gives: effect. Games: 15, such as experimental/YavaGo, board/space/line/Pentalath, board/space/blocking/NoGo.

Captures groups next to a place that have no empty place beside them, as in Go. The edge of the board closes a group in as well.

Form: `(enclose [<type>] [<from>] [<directions>] [<between>] [numException:<numException>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- from: (from ...). The piece that closes them in. Default: (from (last To)).
- directions: directions. What counts as next to each other. Default: Adjacent, which has the diagonals on a square board of cells: Go needs Orthogonal.
- between: (between ...). Which pieces belong to a group, and what happens to each. Give both a condition and an effect.
- numException: number. How many free places a group may still have. Default: 0.

Notes:

- Write (is Enemy (who at:(between))) as the condition. The condition (not (is Friend (who at:(between)))) also takes empty places into the group, which changes the meaning.
- It captures around the place only. That a player may not close in the own group needs a rule of its own: (do <moves> ifAfterwards:("HasFreedom" Orthogonal)), as Go does.

Example, as consequence:

    (enclose (from (last To)) Orthogonal (between if:(is Enemy (who at:(between))) (apply (remove (between)))))

## flip

Gives: effect. Games: 4, such as board/space/territory/Reversi, board/space/line/Minefield, board/war/custodial/Ludus Latrunculorum.

Turns a piece over: its state changes from one of its two sides to the other. The piece needs (flips 0 1) or the like in the equipment. A whole stack is turned upside down.

Form: `(flip [<type>] [<loc>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- loc: number. The place of the piece. Default: (to). In (then ...) that is nothing: write (last To).

Examples, as consequence:

    (flip)
    (flip (last To))

## intervene

Gives: effect. Games: 5 (1 only with an option), such as board/war/custodial/Maak Yek, board/hunt/Shui Yen Ho-Shang, board/race/fill/Agon.

Captures the pieces on both sides of the piece that just moved in between.

Form: `(intervene [<from>] [<directions>] [<between>] [<to>] [(then ...)])`

- from: (from ...). The place in between. Default: (from (last To)).
- directions: AbsoluteDirection word. The lines. Default: Adjacent, which has the diagonals on a square board of cells.
- between: (between ...). Only its range is used: how many pieces can be on each side. Default: (exact 1).
- to: (to ...). What has to be on both sides and what happens to each piece. Give both a condition and an effect.

Notes:

- Always write the condition with who. Without one the engine, like Java, compares the number of the place with the players.

Example, as consequence:

    (intervene (from (last To)) (to if:(is Enemy (who at:(to))) (apply (remove (to)))))

## promote

Gives: effect. Games: 84, such as board/space/line/Traffic Lights, board/war/leaping/lines/Kharbaga, board/space/connection/DuploHex.

Replaces a piece by another, where it stands.

Form: `(promote [<type>] [<locationFn>] <what> [<who> | <role>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- locationFn: number. The place of the piece. Default: (to). In (then ...) that is nothing: write (last To).
- what: (piece ...). What it can become, by name without the number of the player and with a role behind it: (piece {"Queen" "Rook"}) Mover. Without a role it wants the full names.
- who: (player ...). Whose the new piece is.
- role: RoleType word. Whose the new piece is, as a word such as Mover.

Notes:

- Inside (then ...) all pieces of the list are tried in turn, so the last one stays. Name one piece there, or let the player choose with (move Promote ...).

Example, as consequence:

    (promote (last To) (piece "Queen") Mover)

## push

Gives: effect. Games: 4, such as board/space/connection/Tara, board/space/line/Pushing Me XO, experimental/Tennessee Waltz.

Moves the piece on a place one step on, and with it every piece that stands in the way, up to the first empty place.

Form: `(push [<from>] <directions> [(then ...)])`

- from: (from ...). The first piece that is pushed. Default: (from (last To)).
- directions: directions. The direction. Only the first one counts.

Notes:

- If the row reaches the edge of the board, its last piece falls off.
- Only the pieces move: their state and value are lost.

Example, as consequence:

    (push (from (last To)) E)

## remove (effect)

Gives: effect. Games: 603 (3 only with an option), such as board/war/replacement/stalemate/Clobber, board/war/replacement/eliminate/target/Capture the Queen, board/space/territory/Paintbucket.

Takes a piece off the board, or the top piece of a stack, or the whole of a pile of equal pieces. Give one place or a set of places, not both. Nothing happens on an empty place.

Form: `(remove [<type>] <site> | <sites> [level:<level>] [at:<at>] [count:<count>] [(then ...)])`

- type: Vertex | Edge | Cell. Default: that of the board.
- site: number. The place of the piece.
- sites: sites. The places. Each loses its piece, its pile or the top of its stack.
- level: number. Which piece of a stack, counted from 0 at the bottom. Default: the top one.
- at: StartOfTurn | EndOfTurn. Whether the piece goes at once or at the end or start of the turn. EndOfTurn is the way of International Draughts, where captured pieces stay until the last jump. Default: at once.
- count: number. How many pieces from the top of a stack. On a pile it does nothing: the whole pile goes. Default: 1.

Notes:

- In (apply ...) of a to part it is (remove (to)), of a between part (remove (between)), in (then ...) usually (remove (last To)) or a set of places.
- To take some pieces of a pile, move them away with (fromTo ... count:) or give the place a new number, (set Count at:(last To) (- (count at:(last To)) 1)).

Examples, as consequence:

    (remove (last To))
    (remove (sites Around (last To)))
    (remove (last To) at:EndOfTurn)

## surround

Gives: effect. Games: 15 (2 only with an option), such as board/space/blocking/Susan, board/space/line/Dai Hasami Shogi, board/war/replacement/checkmate/shogi/Hasami Shogi.

Captures pieces next to a place that are surrounded on all sides.

Form: `(surround [<from>] [<relation>] [<between>] [<to>] [except:<except>] [with:<with>] [(then ...)])`

- from: (from ...). One of the surrounding pieces. Default: (from (from)).
- relation: Orthogonal | Diagonal | OffDiagonal | Adjacent | All. Which neighbours have to be occupied. Default: Adjacent, which has the diagonals on a square board of cells.
- between: (between ...). Which pieces can be captured and what happens to them. Give both a condition and an effect.
- to: (to ...). What the surrounding pieces have to be. The edge of the board counts as one.
- except: number. How many sides may be open. Default: 0.
- with: (piece ...). A piece that has to be among the surrounding ones.

Notes:

- Name the from part: (from (last To)) in a (then ...).
- Always write the conditions with who. Without them the engine, like Java, compares the number of the place with the players.
- A (then ...) inside it is never done, here as in Java.

Example, as consequence:

    (surround (from (last To)) Orthogonal (between if:(is Enemy (who at:(between))) (apply (remove (between)))) (to if:(is Friend (who at:(to)))))

## take Control

Gives: effect. Games: 2 (1 only with an option), such as board/war/replacement/eliminate/target/Mini Wars.

Gives pieces of one player to another. The other player needs a piece of the same name.

Form: `(take Control of:<of> by:<by> [at:<at> | to:<to>] [<type>] [(then ...)])`

- of: RoleType word. Whose pieces.
- of: number. Whose pieces. Not in this version.
- by: RoleType word. Who gets them.
- by: number. Who gets them.
- at: number. Only the piece on this place.
- to: sites. Only the pieces on these places.
- type: Vertex | Edge | Cell. Default: that of the board.

Notes:

- Of and by are one player each: Next, P2. With Enemy nothing changes, without a message.

Example, as consequence:

    (take Control of:Next by:Mover at:(last To))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
