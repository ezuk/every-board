# The syntax of a .lud file

How a file is written, apart from what the words mean. The words are in `reference/`. Everything here was tried with the engine of Every Board, which reads files as Ludii 1.3.14 does.

## A whole file

A file has one `(game ...)` or one `(match ...)`. Beside it may stand, in any order, `(define ...)`, `(option ...)`, one `(rulesets ...)` and one `(metadata ...)`. The usual order is: definitions, game, options, rulesets, metadata.

```lud
(define "WinWithLine" (if (is Line #1) (result Mover Win)))

(game "Example"
    (players 2)
    (equipment {
        (board (square <Size:num>))
        (piece "Disc" Each)
    })
    (rules
        (play (move Add (to (sites Empty))))
        (end ("WinWithLine" 3))
    )
)

(option "Size" <Size> args:{ <num> } {
    (item "3 x 3" <3> "Three rows of three.")*
    (item "5 x 5" <5> "Five rows of five.")
})

(metadata
    (info { (description "Three in a row wins.") })
    (graphics { (board Style ConnectiveGoal) })
)
```

- The parts of `(game ...)` come in this order: name, players, mode, equipment, rules. The mode may be left out, the others not.
- The parts of `(rules ...)`: meta, start, play, phases, end. All but the end rules may be left out where phases have them.
- The parts of `(metadata ...)`: info, graphics.
- Text that is outside every bracket is ignored. A second game in the file is ignored as well.
- Spaces and line ends only separate. `(  sites   Empty  )` is `(sites Empty)`.

## Pieces of text

- Comment: from `//` to the end of the line. There are no other comments.
- Rule: `(name argument argument ...)`. The name follows the bracket and begins with a small letter: `(piece ...)`, not `(Piece ...)`.
- List: `{item item ...}`, separated by spaces, without commas. `{}` is an empty list.
- Text: `"..."`. No round, curly or angle brackets inside, except in the metadata. Only the metadata may have `\"` for a quote. Single quotes do not exist.
- Whole number: `3`, `-3`. `(- 3)` and `(- 5 2)` are rules, with a space after the minus.
- Decimal number: `1.5` or `.5`. Only a few rules about shapes and looks take one. `3.0` is not a whole number.
- Yes or no: `True`, `False`.
- Fixed word: `Mover`, `Orthogonal`. Written as the reference has it. `Off`, `End`, `Undefined` and `Infinity` are numbers.
- Square brackets `[...]` mark gaps in the rules of lost games. A file with them is refused.

## Names

- What a player is not meant to see is still a name: pieces, tracks, regions, phases, variables, definitions. A name is always in quotes, in capitals and small letters exactly as it was given.
- `(piece "Disc" Each)` makes "Disc1" and "Disc2" for two players. `(piece "Disc" P1)` makes "Disc1", and `(piece "Ball" Neutral)` "Ball0". A `Shared` piece keeps its name, and so do all pieces but the neutral ones in a game for one player. Start rules, `(id ...)` with one argument and `(piece ...)` inside a move want the name with the number. Rules that take an owner as well want it without, as in `(id "Disc" P1)` and `(promote (last To) (piece "King") Mover)`. In a move the wrong one means that the move does not exist, and nothing tells you.
- A cell or point has a coordinate, a letter for the column and a number for the row, as in `"A1"`. `"a1"` is no coordinate.
- A quoted text that names nothing in the game is an error, "Nothing in this game is called ...". But a coordinate that is not on the board is dropped without a word: `(sites {"A1" "Z9"})` is one place.

## Ranges

- `{0..5}` is `{0 1 2 3 4 5}` and `{5..0}` is `{5 4 3 2 1 0}`. No spaces around the dots. `{3..3}` gives 3 twice, which harms nothing in a set of places.
- `{"A1".."C2"}` is every coordinate from A to C and from 1 to 2. The first has to be the smaller one in both: `"C2".."A1"` is nothing.
- Two ranges of coordinates in one list need two spaces between them, else the second is not read: `{"A1".."A3"  "C1".."C3"}`.
- Ranges are written out before anything is read, so they also stand between single items: `{0 3..5 "A7"}`.

## How arguments find their place

A rule has one or more forms. The reference writes a form like this:

    (is Line [<kind of place>] <length> [<direction>] [through:<through> | throughAny:<throughAny>] [<owner> | what:<what> | whats:{<whats> ..}] [exact:<exact>] ...)

- `<x>` is an argument by its place. `[ ]` may be left out. `a | b` is one or the other. `{<x> ..}` is a list in braces.
- `x:<y>` has a label, which has to be written: `exact:True`. No space before the colon.
- **Arguments come in the order of the form, those with a label as well.** `(is Line 3 Orthogonal exact:True)` is right, `(is Line 3 exact:True Orthogonal)` is an error.
- A word at the start of a form that is not in angle brackets, like `Line`, chooses the form and has to be there.
- Where a form wants a list, braces are needed even for one item: `(equipment {(board (square 3))})`. The end rules, the info and the graphics take one item without braces as well, and `(or a b)`, `(and a b)` and the like take two without braces; three need a list, `(or {a b c})`.
- Where a form wants one item, a list is an error. A list of moves is `(or {...})`, a list of places `(sites {...})`, a list of numbers `(array {...})`.
- Which arguments go together decides the form: `(is In <place> <places>)` and `(is In {<places> ..} <places>)` are two forms of one rule.
- The same name can be several rules. `(if ...)` is a condition, a number, a set of places, moves or an end rule, depending on where it stands. The reference has an entry for each, such as `if (number)`.

## Definitions

`(define "Name" text)` gives a name to a piece of text. `("Name" argument ...)` stands for it, and so does `"Name"` without arguments. This happens before the rules are read, as if you had typed the text yourself. So a definition can hold anything: a rule, a list, a number, a single word, several arguments in a row.

```lud
(define "Capture" (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))
(define "Walk" (move Step #1 "Capture" #2))
(define "FirstRow" {"A1".."E1"})

(game "Example"
    ("TwoPlayersNorthSouth")
    (equipment {
        (board (square 5))
        (piece "Pawn" Each ("Walk" Forwards))
        (piece "King" Each ("Walk"))
        (piece "Fox" Each ("Walk" ~ (then (if (is In (last To) (sites Centre)) (moveAgain)))))
    })
    (rules
        (start {
            (place "Pawn1" (sites "FirstRow"))
            (place "Pawn2" (sites Top))
            (place "King1" {"C2"}) (place "King2" {"C4"})
            (place "Fox1" {"A2"}) (place "Fox2" {"E4"})
        })
        (play (forEach Piece))
        (end (if (no Pieces Next) (result Mover Win)))
    )
)
```

- `#1`, `#2` and so on in the text are the arguments of the call. An argument is one word, one number, one text or one thing in brackets, with its label if it has one: `if:(is Empty (to))` is one argument.
- **An argument that is not given vanishes.** `~` leaves one out on purpose: `("Name" ~ Orthogonal)`. This makes optional parts: "Walk" above is used without arguments, with the first one, and with the second one only.
- `if:#1` without an argument leaves `if:` alone. That is dropped before a closing bracket, and an error before anything else. Let the call give the label: write `#1` in the text and `if:...` in the call.
- Use every number from #1 on. If #1 is missing in the text, none is filled in. Up to nine arguments work: `#10` is read as `#1` and a 0.
- A name with a space cannot have arguments.
- Two definitions with one name: the first counts. A definition of your own replaces a ready-made one of the same name.
- Definitions may use others, in any order, but not in a circle.
- **Every quoted text that is the name of a definition is replaced**, also where you mean a piece or a region. Only the name of the game or match is safe. Do not name a piece like a definition.
- The ready-made definitions (`reference/definitions-rules.md`, `reference/definitions-boards.md`) are there without being written, but not inside the metadata.
- An unused definition is not read at all, so an error in it stays unseen.

## Options

An option lets the player choose between texts, which are put into the file before anything else.

    (option "Heading" <Tag> args:{ <a> <b> } {
        (item "First" <text for a> <text for b> "What the first choice means.")*
        (item "Second" <text for a> <> "What the second choice means.")
    })

- `<Tag:a>` anywhere in the file, also in a definition, becomes the text for `a` of the chosen item. `<Tag>` alone is the first of them. A space has to follow `<Tag>` in the option.
- A text can be anything, also nothing: `<>`.
- Every item needs a description in quotes at its end.
- The item with the most stars `*` behind it is the default, else the first. The default choices have to make a game that plays well, because a game opens with them.
- Heading and item name have no `/` in them. Together they are the name of the choice: `"Heading/First"`.

## Rulesets

A ruleset is a named set of choices.

```lud
(game "Example"
    (players 2)
    (equipment {(board (square <Size:num>)) (piece "Disc" Each)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Line <Line:num>) (result Mover Win))))
)

(option "Size" <Size> args:{ <num> } { (item "3" <3> "Three rows.")* (item "6" <6> "Six rows.") })
(option "Line" <Line> args:{ <num> } { (item "3" <3> "Three in a row win.")* (item "4" <4> "Four in a row win.") })

(rulesets {
    (ruleset "Ruleset/Small (Described)" { "Size/3" "Line/3" })*
    (ruleset "Ruleset/Large (Suggested)" { "Size/6" "Line/4" })
})

(metadata
    (info {
        (useFor "Ruleset/Large (Suggested)" (description "Played on a larger board."))
        (description "A row of discs wins.")
    })
)
```

- The name begins with `Ruleset/`. The choices are written `"Heading/Item"`. A choice that does not exist is **not** reported here: check them yourself.
- A ruleset with an empty list `{}` is not offered to the player.
- The game opens with the default choices of the options, and shows the first ruleset whose choices are all among them. A star behind a ruleset changes nothing, so give the main ruleset the default choices.
- `(useFor "Heading/Item" ...)` or `(useFor {"..." "..."} ...)` in the metadata counts only when all of these choices, or this ruleset, are in force. An unknown name is an error here.

## In which order a file is read

1. Comments are taken away. 2. Options and rulesets are taken out and the choices filled in. 3. Definitions are filled in, those of the file first, until none is left. 4. Ranges are written out. 5. The metadata are taken out and their `(useFor ...)` decided. 6. The rules are matched to the forms, and then checked with the board, the pieces and the names of this game.

So a choice may hold a definition, and a definition may hold a tag of an option, a range or a `#1` for another definition.

## What the messages mean

A message gives the line and column. In a text that comes from a definition or option it points to where the text was used.

- `This '(' is never closed`, `This ')' closes nothing`: count the brackets from there. The place is often the start of the game.
- `'x' is not a word of the language`: a word without quotes that does not exist, or a name that needs quotes.
- `'(x ...)' is not part of the language`: no rule has this name.
- `There is no definition called "X"`: spelled differently, or used in the metadata.
- `Nothing in this game is called "X"`: no piece, region or other thing has the name. A piece may need its number, "Disc1".
- `Expected A for 'x' in (rule ...), but found B`: the kinds do not fit. Look at the form in the reference; the argument is called x there.
- `Expected a list in braces`: put `{ }` around it, even for one item.
- `(rule ...) has too many arguments`: usually a list without braces, a missing bracket, or an argument of the rule around it.
- `'x:' cannot be used at this point` or `expects 'x:' in front of this argument`: wrong order, no such label here, or a missing label.
- `'x' needs brackets around it`: a label followed by a space before the colon, or a label whose argument vanished.
- `(rule ...) is missing 'x'`: an argument that has to be there.
- `No option fills in <X:a>`: the tag or the name after the colon is not in any option.
- `This version does not support X`: right in Ludii, but left out here because no finished game uses it. The entry in the reference says so, often with another way.
