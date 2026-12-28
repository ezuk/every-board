Numbers that name a place, a player or a piece, and numbers that the game remembers.

Which place a rule is at depends on where it stands. `(from)`, `(between)` and `(to)`: the move that is being worked out. `(site)`: the place of `(forEach Site ...)`, `(forEach <sites> if:...)`, `(all Sites ...)`. `(player)`: the player of `(forEach Player ...)`. `(value)`: the number of `(forEach Value ...)`. `(level)`: the level of `(forEach Level ...)`. `(last To)`: the end of the last move. Outside of their rule they are -1 or left over from another, so do not use them there.

What a game has to remember: `(state at:...)` and `(value Piece at:...)` on a piece, `(value Player ...)` and `(score ...)` for a player, `(var "Name")` and `(values Remembered "Name")` for all.
