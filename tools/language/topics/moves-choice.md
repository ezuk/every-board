Rules about lists of moves: put them together, repeat them for places, pieces or players, or leave only some of them.

- All of several kinds: `(or {...})`.
- Compulsory captures: `(priority {captures others})`. The first list that has any move is the only one.
- Largest capture: `(max Moves ...)` or `(max Captures ...)`.
- Not into check: `(do <moves> ifAfterwards:<condition>)`. The condition is asked after the move is made.
- Roll first: `(do (roll) next:<moves>)`.
- Depending on something: `(if <condition> <moves> <other moves>)`.
- Forced passing or free passing: a player without a move passes by itself. Add `(move Pass)` to allow it always.
