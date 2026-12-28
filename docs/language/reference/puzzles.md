# Puzzles

A puzzle for one player, in which every place gets a value and all rules have to hold at the end. Its play is `(play (satisfy {...}))`. A puzzle with moves, such as peg solitaire, is an ordinary game for one player.

```lud
(game "Small Sudoku"
    (players 1)
    (equipment {
        (board (square 4) (values Cell (range 1 4)))
        (regions {Columns Rows})
        (regions { (sites {0 1 4 5}) (sites {2 3 6 7}) (sites {8 9 12 13}) (sites {10 11 14 15}) })
    })
    (rules
        (start (set { {0 1} {6 2} {9 3} {15 4} }))
        (play (satisfy (all Different)))
        (end (if (is Solved) (result P1 Win)))
    )
)
(metadata (graphics { (board Style Sudoku) }))
```

## all Different (rule of a puzzle)

Gives: rule of a puzzle. Games: 14, such as puzzle/deduction/Latin Square, puzzle/deduction/Magic Square, puzzle/deduction/N Queens.

No value is there twice in a region.

Form: `(all Different [<type>] [<region>] [except:<except> | excepts:{<excepts> ..}])`

- type: Vertex | Edge | Cell. Type of graph elements to return. Default: Cell.
- region: sites. The places. Default: each region of the equipment by itself.
- except: number. A value that can be there more than once.
- excepts: list of numbers. Several such values.

Notes:

- With (regions {Columns Rows}) and without a region it is about each row and each column.
- 0 is not allowed unless it is an exception.

Examples, as rule of a puzzle:

    (all Different)
    (all Different (sites Board))
    (all Different except:0)

## forAll

Gives: rule of a puzzle. Games: 5, such as puzzle/deduction/Futoshiki, puzzle/deduction/Sudoku Mine, puzzle/deduction/Squaro.

A rule that has to hold for every place, or for every hint.

Form: `(forAll <type> <constraint>)`

- type: Cell | Edge | Vertex | Hint. What it goes through.
- constraint: condition. The rule. (from) is the place; with Hint it is the first place of the hint, (to) the second, and (hint) its number.

Example, as rule of a puzzle:

    (forAll Hint (is Count (sites Around (from) includeSelf:True) of:1 (hint) ) )

## hint (hint)

Gives: hint. Games: 7, such as puzzle/deduction/Futoshiki, puzzle/deduction/Sudoku Mine, puzzle/deduction/Squaro.

One hint: a number for a place or for a group of places.

Form 1: `(hint {<region> ..} [<hint>])` For a group.

- region: list of whole numbers. The places.
- hint: whole number. The number. Default: 0.

Form 2: `(hint <site> [<hint>])` For one place.

- site: whole number. The place.
- hint: whole number. The number. Default: 0.

Examples, as hint:

    (hint {0 1 2 3 4 5} 1)
    (hint 1 1)

## hint (number)

Gives: number. Games: 6, such as puzzle/deduction/Sudoku Mine, puzzle/deduction/Squaro, puzzle/deduction/Killer Sudoku.

The number of the hint that (forAll Hint ...) is at.

Form: `(hint [<type>] [at:<at>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- at: number. A place whose hint is wanted.

Example, as number:

    (hint)

## hints

Gives: equipment. Games: 7, such as puzzle/deduction/Futoshiki, puzzle/deduction/Sudoku Mine, puzzle/deduction/Squaro.

The numbers that a puzzle shows, and the places they are about.

Form: `(hints [<label>] {<records> ..} [<type>])`

- label: text. A name.
- records: list of (hint ...). The hints.
- type: Vertex | Edge | Cell. The kind of place that shows them. Default: that of the board.

Examples, as equipment:

    (hints { (hint {0 1 5} 6) (hint {2 3 4} 9) })
    (hints { (hint 0 3) (hint 7 1) } Cell)

## is Count

Gives: rule of a puzzle. Games: 5, such as puzzle/deduction/N Queens, puzzle/deduction/Sudoku Mine, puzzle/deduction/Squaro.

A region has a number of places with a value.

Form: `(is Count [<type>] [<region>] [of:<of>] [<nameRegion>] <result>)`

- type: Vertex | Edge | Cell. The graph element of the region. Default: that of the board.
- region: sites. The places. Without them the rule can never hold.
- of: number. The value that is counted. Default: 1.
- nameRegion: text. The name of a region. Not in this version.
- result: number. How many there have to be.

Notes:

- Places without a value are no fault: there must not be more than the number.

Example, as rule of a puzzle:

    (is Count (sites All) of:1 8)

## is Solved

Gives: condition. Games: 19, such as puzzle/deduction/Latin Square, puzzle/deduction/Magic Square, puzzle/deduction/N Queens.

Whether every place that a rule names has a value and all rules of (satisfy ...) hold. For the end rules of a puzzle.

Form: `(is Solved)`

Notes:

- (end (if (is Solved) (result P1 Win))) is the usual end. It cannot stand in (satisfy ...).

Example, as condition for the end of a puzzle:

    (is Solved)

## is Sum

Gives: rule of a puzzle. Games: 6, such as puzzle/deduction/Magic Square, puzzle/deduction/Takuzu, puzzle/deduction/Magic Hexagon.

The values of a region add up to a number.

Form: `(is Sum [<type>] [<region>] [of:<of>] [<nameRegion>] <result>)`

- type: Vertex | Edge | Cell. The graph element of the region. Default: that of the board.
- region: sites. The places. Default: each region of the equipment by itself.
- of: number. A kind of piece. Not in this version.
- nameRegion: text. The name of the regions that count. Default: all.
- result: number. The sum.

Notes:

- Values that are not there yet are no fault: the sum so far must not be larger.

Examples, as rule of a puzzle:

    (is Sum 5)
    (is Sum (sites Row 0) 5)

## is Unique

Gives: rule of a puzzle. Games: 1, such as puzzle/deduction/Takuzu.

No two rows, or no two columns, are the same. For regions that are named by a word, such as (regions {Rows Columns}).

Form: `(is Unique [<type>])`

- type: Vertex | Edge | Cell. Default: Cell.

Example, as rule of a puzzle:

    (is Unique)

## satisfy

Gives: moves. Games: 19, such as puzzle/deduction/Latin Square, puzzle/deduction/Magic Square, puzzle/deduction/N Queens.

The play of a puzzle: the player gives values to places, and no rule of the puzzle may be broken by the values that are there.

Form: `(satisfy <constraint> | {<constraints> ..})`

- constraint: condition. One rule.
- constraints: list of conditions. The rules. All have to hold.

Notes:

- The places and their values are those of (values ...) in the board. A place without a value is empty. A value can be taken back.
- Only places that a rule names can get a value. (all Different ...), (is Sum ...), (is Unique) and (forAll ...) name theirs if they stand by themselves in (satisfy ...). (is Count ...), comparisons, and whatever is inside (and ...), (or ...), (not ...) or (if ...) name none: add (forAll Cell True) to have every place.
- Only choices that break no rule are offered. That does not mean that they lead to the solution.
- The rules can be those of this file and ordinary conditions, with (and ...), (or ...), (not ...), (if ...) and comparisons.

Examples, as moves of a puzzle:

    (satisfy (all Different))
    (satisfy { (all Different) (is Sum 15) })

## set (start rule of a puzzle)

Gives: start rule of a puzzle. Games: 9, such as puzzle/deduction/Sudoku, puzzle/deduction/Futoshiki, puzzle/deduction/Takuzu.

The values that are there from the start and cannot be changed.

Form: `(set [<type>] {{<pairs> ..} ..})`

- type: Vertex | Edge | Cell. The kind of place. Default: Cell.
- pairs: list of lists of whole numbers. The places with their values, each as {place value}.

Example, as start rule of a puzzle:

    (set { {1 9} {6 4} {11 8} {12 5} {16 1} {20 1} {25 6} {26 8} {30 1} {34 3} {40 4} {41 5} {42 7} {46 5} {50 7} {55 7} {58 9} {60 2} {65 3} {66 6} {72 8} })

## sites Hint

Gives: sites. Not in this version: a file that uses it is refused.

The places of the hint that (forAll Hint ...) is at.

Form: `(sites Hint [<type>])`

- type: Vertex | Edge | Cell. Default: that of the board.

Not in this version, as sites:

    (sites Hint)

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
