# Numbers: arithmetic, lists and ranges

Calculating with numbers, lists of numbers and ranges. Signs stand in front: `(+ 1 2)`, `(- (count Rows) 1)`. They have names too, which mean the same: `add`, `sub`, `mul`, `div`, `mod`, `pow`. All numbers in the rules are whole; `(/ 7 2)` is 3. Decimal numbers are only for shapes and looks.

## %

Gives: number. Games: 36 (2 only with an option), such as board/space/line/Tic Tactics, board/space/group/Omega, math/Aksadyuta.

What is left when a number is divided by another.

Form: `(% <value> <modulo>)`

- value: number. The number.
- modulo: number. The number to divide by.

Notes:

- For a negative number the answer is negative or 0.

Example, as number:

    (% (count Moves) 3)

## * (decimal number)

Gives: decimal number. Games: 7, such as board/war/leaping/orthogonal/Laram Wali, board/space/pattern/Archworm, board/race/reach/There and Back.

The product of decimal numbers.

Form 1: `(* <a> <b>)` To multiply two values.

- a: decimal number. The first value.
- b: decimal number. The second value.

Form 2: `(* {<list> ..})` To multiply all the values of a list.

- list: list of decimal numbers. The list of the values.

Examples, as decimal number:

    (* 5.5 2.32)
    (* {10.1 2.8 5.1})

## * (number)

Gives: number. Games: 131 (5 only with an option), such as board/space/group/Spao, board/space/blocking/Bamboo, board/space/line/Andantino.

The product of numbers.

Form 1: `(* <a> <b>)` Two numbers.

- a: number. The first value.
- b: number. The second value.

Form 2: `(* {<list> ..} | <array>)` Any number of them, in braces or as a list.

- list: list of numbers. The list of the values.
- array: list of numbers. A list of numbers.

Examples, as number:

    (* (mover) (next))
    (* { (mover) (next) (prev) })

## + (decimal number)

Gives: decimal number. Games: 1, such as experimental/Mutant Y^3.

The sum of decimal numbers.

Form 1: `(+ <a> <b>)` To add two values.

- a: decimal number. The first value.
- b: decimal number. The second value.

Form 2: `(+ {<list> ..})` To add all the values of a list.

- list: list of decimal numbers. The list of the values.

Examples, as decimal number:

    (+ 5.5 2.32)
    (+ {10.1 2.8 5.1})

## + (number)

Gives: number. Games: 292 (6 only with an option), such as board/space/line/Tic Tactics, board/space/group/Odd, board/space/territory/Weiqi.

The sum of numbers.

Form 1: `(+ <a> <b>)` Two numbers.

- a: number. The first value.
- b: number. The second value.

Form 2: `(+ {<list> ..} | <array>)` Any number of them, in braces or as a list.

- list: list of numbers. The list of the values.
- array: list of numbers. A list of numbers, such as (sizes Group ...) or (results ...).

Examples, as number:

    (+ (count Pieces Mover) 2)
    (+ {1 2 (mover)})
    (+ (results from:(sites Occupied by:Mover) to:0 (count at:(from))))

## - (decimal number)

Gives: decimal number. Games: 30, such as board/space/group/Make Muster, board/hunt/Refskak, board/war/leaping/orthogonal/Laram Wali.

The first decimal number minus the second.

Form: `(- <valueA> <valueB>)`

- valueA: decimal number. The value A.
- valueB: decimal number. The value B.

Example, as decimal number:

    (- 5.6 1.1)

## - (number)

Gives: number. Games: 318 (10 only with an option), such as board/space/line/Spline, puzzle/planning/Buttons And Lights, board/war/leaping/lines/Nei-Pat-Kono.

The first number minus the second, or minus one number.

Form: `(- [<valueA>] <valueB>)`

- valueA: number. The first number. Default: 0.
- valueB: number. The second number.

Examples, as number:

    (- 1)
    (- (count Pieces Mover) (count Pieces Next))

## / (decimal number)

Gives: decimal number. Games: 28, such as board/hunt/Refskak, board/war/leaping/orthogonal/Laram Wali, board/race/escape/Barjis.

The first decimal number divided by the second.

Form: `(/ <a> <b>)`

- a: decimal number. The first value.
- b: decimal number. The second value.

Example, as decimal number:

    (/ 5.5 2.32)

## / (number)

Gives: number. Games: 47 (3 only with an option), such as puzzle/deduction/Takuzu, board/war/leaping/lines/Nei-Pat-Kono, board/space/line/All Queens Chess.

The first number divided by the second, without what comes after the point.

Form: `(/ <a> <b>)`

- a: number. The first number.
- b: number. The second number. If it is 0 the game stops with an error.

Example, as number:

    (/ (count Pieces Mover) 2)

## ^ (number)

Gives: number. Games: 6 (1 only with an option), such as board/space/group/Omega, board/war/replacement/eliminate/all/Catapult, puzzle/planning/Minesweeper.

The first number to the power of the second.

Form: `(^ <a> <b>)`

- a: number. The value.
- b: number. The power.

Example, as number:

    (^ (value Piece at:(last To)) 2)

## abs (number)

Gives: number. Games: 4, such as puzzle/planning/Buttons And Lights, board/sow/two_rows/Khutka Boia, board/race/reach/Chong (Sakhalin).

A number without its minus sign.

Form: `(abs <value>)`

- value: number. The value.

Example, as number:

    (abs (value Piece at:(to)))

## array

Gives: list of numbers. Games: 50 (3 only with an option), such as board/space/group/Spao, board/space/connection/Spought, board/space/territory/Lava.

A list of numbers: written out, or the places of a set.

Form 1: `(array <region>)` From a set of places.

- region: sites. The places, in the order of their numbers.

Form 2: `(array {<ints> ..})` From numbers in braces.

- ints: list of numbers. The numbers.

Notes:

- Where a list of numbers is wanted, braces alone are often not enough: write (array {1 2 3}).

Examples, as list of numbers:

    (array (sites Board))
    (array {5 3 2})

## difference (list of numbers)

Gives: list of numbers. Games: 13, such as board/space/group/Product, board/race/reach/Stairs, experimental/Windflowers.

A list without the numbers of another list, or without one number.

Form: `(difference <source> <subtraction> | <intToRemove>)`

- source: list of numbers. The list.
- subtraction: list of numbers. The numbers to leave out.
- intToRemove: number. The number to leave out.

Notes:

- Each number to leave out takes away one of its kind: {1 1 2} without {1} is {1 2}.

Example, as list of numbers:

    (difference (values Remembered) 2)

## exact

Gives: range. Games: 94 (5 only with an option), such as math/graph/Sim, board/war/replacement/eliminate/all/Toono, board/war/leaping/orthogonal/Caturvimsatikosthakatmiki Krida.

A range of one number: exactly so many.

Form: `(exact <value>)`

- value: number. The number.

Example, as range:

    (exact 4)

## if (list of numbers)

Gives: list of numbers. Games: 3, such as board/sow/two_rows/Adjiboto, board/war/replacement/eliminate/all/Deleb, board/race/reach/Li'b el-Merafib.

One list or another, depending on a condition.

Form: `(if <cond> <ok> [<notOk>])`

- cond: condition. The condition.
- ok: list of numbers. The list if it is true.
- notOk: list of numbers. The list if it is not. Default: an empty list.

Example, as list of numbers:

    (if (is Mover P1) (values Remembered "RememberedP1") (values Remembered "RememberedP2"))

## if (number)

Gives: number. Games: 217 (3 only with an option), such as board/space/line/Tic-Tac-Die, board/war/leaping/orthogonal/Laram Wali, board/space/territory/Trike.

One number or another, depending on a condition.

Form: `(if <cond> <valueA> <valueB>)`

- cond: condition. The condition.
- valueA: number. The number if it is true.
- valueB: number. The number if it is not.

Example, as number:

    (if (is Mover P1) 1 2)

## intersection (list of numbers)

Gives: list of numbers. Games: 4, such as board/space/group/Catchup, puzzle/planning/Wumpus World, experimental/Tri-It-Out.

The numbers that all of the lists have.

Form 1: `(intersection <array1> <array2>)` Two lists.

- array1: list of numbers. The first array.
- array2: list of numbers. The second array.

Form 2: `(intersection {<arrays> ..})` Any number of lists, in braces.

- arrays: list of lists of numbers. The different arrays.

Examples, as list of numbers:

    (intersection (values Remembered "Earth") (values Remembered "Sea"))
    (intersection {(values Remembered "Earth") (values Remembered "Sea") (values Remembered "Sky")})

## max (number)

Gives: number. Games: 39 (2 only with an option), such as board/space/blocking/Bamboo, board/space/group/Product, board/space/territory/Lava.

The largest of some numbers.

Form 1: `(max <valueA> <valueB>)` Of two numbers.

- valueA: number. The first value.
- valueB: number. The second value.

Form 2: `(max <array>)` Of a list.

- array: list of numbers. The list. For an empty one the answer is -1.

Examples, as number:

    (max (mover) (next))
    (max (sizes Group Orthogonal Mover))

## max (range)

Gives: range. Games: 37, such as board/war/custodial/El-Mthaltha, board/hunt/Koti Keliya, math/graph/Hamiltonian Maze.

A range up to a number: at most so many.

Form: `(max <max>)`

- max: number. The largest number.

Notes:

- Its smallest number is -1. (sites Distance ...) finds nothing with it: write (range 0 3) or (range 1 3) there.

Example, as range:

    (max 4)

## min (number)

Gives: number. Games: 36 (3 only with an option), such as board/space/territory/Lava, board/race/reach/Tourne-Case, board/hunt/Len Cua Kin Ngoa.

The smallest of some numbers.

Form 1: `(min <valueA> <valueB>)` Of two numbers.

- valueA: number. The first value.
- valueB: number. The second value.

Form 2: `(min <array>)` Of a list.

- array: list of numbers. The list. For an empty one the answer is -1.

Examples, as number:

    (min (mover) (next))
    (min (sizes Group Orthogonal Mover))

## min (range)

Gives: range. Games: 8 (1 only with an option), such as experimental/Conflagration and Keep-a-riding, board/war/replacement/checkmate/chaturanga/Shatranj al-Kabir, board/war/replacement/checkmate/shogi/Dai Seireigi.

A range from a number on: at least so many.

Form: `(min <min>)`

- min: number. The smallest number.

Example, as range:

    (min 4)

## range

Gives: range. Games: 67 (2 only with an option), such as puzzle/deduction/Latin Square, puzzle/planning/Lights Out, board/war/leaping/orthogonal/T'oki.

A range of numbers, the ends included.

Form: `(range <min> [<max>])`

- min: number. The smallest number.
- max: number. The largest number. Default: the smallest one.

Notes:

- A range between two dots, such as {3..6}, is something else: it is replaced by the numbers 3 4 5 6 when the file is read.

Example, as range:

    (range (from) (to))

## results

Gives: list of numbers. Games: 46 (1 only with an option), such as board/space/blocking/Bamboo, puzzle/deduction/Anti-Knight Sudoku, board/space/connection/Gyre.

A list of numbers, worked out for each pair of places with (from) and (to) for them.

Form: `(results from:<from> to:<to> <function>)`

- from: number. The place or places for (from).
- from: sites. The place or places for (from).
- to: number. The place or places for (to).
- to: sites. The place or places for (to).
- function: number. The number for each pair.

Notes:

- With one from: place it is the way to add something up over places: (+ (results from:0 to:(sites Occupied by:Mover) (row of:(to)))).

Example, as list of numbers:

    (results from:(last To) to:(sites Around (last To)) (who at:(to)))

## team

Gives: list of numbers. Games: 1 (1 only with an option).

The numbers of the players of the team that (forEach Team ...) is at.

Form: `(team)`

Example, as list of numbers:

    (team)

## union (list of numbers)

Gives: list of numbers. Games: 6, such as board/space/group/Catchup, board/sow/two_rows/Bosh, board/space/territory/Bug.

The numbers of several lists in one: those of the first and then the ones of the others that are not in it yet.

Form 1: `(union <array1> <array2>)` Two lists.

- array1: list of numbers. The first array.
- array2: list of numbers. The second array.

Form 2: `(union {<arrays> ..})` Any number of lists, in braces.

- arrays: list of lists of numbers. The different arrays.

Examples, as list of numbers:

    (union (values Remembered "Forest") (values Remembered "Sea"))
    (union {(values Remembered "Forest") (values Remembered "Sea") (values Remembered "Sky")})

## values Remembered

Gives: list of numbers. Games: 105 (1 only with an option), such as board/space/territory/Compart, board/hunt/Asalto, board/war/leaping/orthogonal/Kanguruh.

The numbers that (remember Value ...) stored, as a list.

Form: `(values Remembered [<name>])`

- name: text. The name they were stored under. Default: the list without a name.

Example, as list of numbers:

    (values Remembered)

## ^ (decimal number)

Gives: decimal number. Not in this version: a file that uses it is refused.

The first decimal number to the power of the second.

Form: `(^ <a> <b>)`

- a: decimal number. The first value.
- b: decimal number. The second value.

Not in this version, as decimal number:

    (^ 5.5 2.32)

## abs (decimal number)

Gives: decimal number. Not in this version: a file that uses it is refused.

A decimal number without its minus sign.

Form: `(abs <value>)`

- value: decimal number. The value.

Not in this version, as decimal number:

    (abs (- 8.2 5.1))

## cos

Gives: decimal number. Not in this version: a file that uses it is refused.

The cosine of a decimal number.

Form: `(cos <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (cos 5.5)

## exp

Gives: decimal number. Not in this version: a file that uses it is refused.

The exponential of a decimal number.

Form: `(exp <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (exp 5.5)

## log

Gives: decimal number. Not in this version: a file that uses it is refused.

The natural logarithm of a decimal number.

Form: `(log <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (log 5.5)

## log10

Gives: decimal number. Not in this version: a file that uses it is refused.

The logarithm of a decimal number to the base 10.

Form: `(log10 <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (log10 5.5)

## max (decimal number)

Gives: decimal number. Not in this version: a file that uses it is refused.

The largest of some decimal numbers.

Form 1: `(max <a> <b>)` To get the maximum value between two.

- a: decimal number. The first value.
- b: decimal number. The second value.

Form 2: `(max {<list> ..})` To get the maximum value in a list.

- list: list of decimal numbers. The list of the values.

Not in this version, as decimal number:

    (max 5.5 2.32)
    (max {10.1 2.8 5.1})

## min (decimal number)

Gives: decimal number. Not in this version: a file that uses it is refused.

The smallest of some decimal numbers.

Form 1: `(min <a> <b>)` To get the minimum value between two.

- a: decimal number. The first value.
- b: decimal number. The second value.

Form 2: `(min {<list> ..})` To get the minimum value in a list.

- list: list of decimal numbers. The list of the values.

Not in this version, as decimal number:

    (min 5.5 2.32)
    (min {10.1 2.8 5.1})

## sin

Gives: decimal number. Not in this version: a file that uses it is refused.

The sine of a decimal number.

Form: `(sin <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (sin 5.5)

## sqrt

Gives: decimal number. Not in this version: a file that uses it is refused.

The square root of a decimal number.

Form: `(sqrt <a>)`

- a: decimal number. The first value.

Not in this version, as decimal number:

    (sqrt 5.5)

## tan

Gives: decimal number. Not in this version: a file that uses it is refused.

The tangent of a decimal number.

Form: `(tan <a>)`

- a: decimal number. The value.

Not in this version, as decimal number:

    (tan 5.5)

## toFloat

Gives: decimal number. Not in this version: a file that uses it is refused.

Turns a condition or number into a decimal number.

Form: `(toFloat <condition> | <number>)`

- condition: condition. The boolean function.
- number: number. The int function.

Not in this version, as decimal number:

    (toFloat (is Full))
    (toFloat (count Moves))

## toInt

Gives: number. Not in this version: a file that uses it is refused.

Turns a condition or decimal number into a number.

Form: `(toInt <condition> | <floatFn>)`

- condition: condition. The boolean function.
- floatFn: decimal number. The float function.

Not in this version, as number:

    (toInt (is Full))
    (toInt (sqrt 2))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
