What happens when a piece lands on another depends on the game as a whole:

- Usually it replaces the other one, whoever owns it.
- In a game with stacks it lies on top, and the other one stays below, so every capture needs its `(apply (remove (to)))`. One of these anywhere in the rules makes a game one with stacks: `stack:True`, `(place Stack ...)`, `(size Stack ...)`, `(count Stack ...)`, `(topLevel ...)`, `(level)`, `(where Level ...)`, `top:` in `(forEach Piece ...)` even as `top:False`, `level:` in the `(from ...)` of `(fromTo ...)` or in the `(to ...)` of `(add ...)`, and `largeStack:True` of a board. `level:` elsewhere, `byLevel:` and `(sites Occupied ... top:)` do not.
- In a game with a `(hand ...)`, `(sow ...)`, `(count at:...)`, or a `count:` above 1 where pieces are placed, pieces of the same kind and owner that meet become a pile. `(count at:...)` is their number, and a move takes one of them. A different piece is still replaced.

In a stack the bottom piece is level 0. Without a level `(who at:...)`, `(state at:...)` and `(remove ...)` mean the top piece, but `(what at:...)` the bottom one: write `(what at:... level:(topLevel at:...))`. With `stack:True` a move takes the whole stack.

```lud
(game "Towers"
    (players 2)
    (equipment {
        (board (square 5))
        (piece "Disc" Each (move Step Orthogonal (to if:(is Occupied (to))) stack:True))
    })
    (rules
        (start { (place Stack "Disc1" (sites Phase 0) count:1) (place Stack "Disc2" (sites Phase 1) count:1) })
        (play (forEach Piece top:True))
        (end (if (no Moves Next) (byScore {
            (score P1 (count Sites in:(sites Occupied by:P1)))
            (score P2 (count Sites in:(sites Occupied by:P2)))
        })))
    )
)
```

A large piece is made with `(tile ...)` and covers several places with one piece. Boards with `pyramidal:True` let balls lie on balls.
