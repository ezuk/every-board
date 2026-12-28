# What a file says about its game

Facts about the game for its page in the app, in `(metadata (info { ... }))`. The description and the rules in words are what a player reads first. Everything is in quotes.

## aliases

Gives: information. Games: 378, such as board/race/escape/Grand Trictrac, board/space/connection/Y, board/space/line/Gomoku.

Other names of the game. The search of the app finds them.

Form: `(aliases {<aliases> ..})`

- aliases: list of texts. The names.

Example, as information:

    (aliases {"Caturanga" "Catur"})

## author

Gives: information. Games: 463, such as board/space/connection/Y, experimental/graph_theory/Oriath, board/space/line/Tic-Tac-Toe Misere.

Who made the game.

Form: `(author <author>)`

- author: text. The name.

Example, as information:

    (author "John Doe")

## classification

Gives: information. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

Where the game stands in Ludii's order of games, as a path.

Form: `(classification <classification>)`

- classification: text. Such as "board/space/line", "board/war/replacement/checkmate", "board/hunt", "board/race/escape", "board/sow/two_rows", "card", "dominoes", "math" or "puzzle/deduction".

Example, as information:

    (classification "board/space/line")

## credit

Gives: information. Games: 1271, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

Who wrote the file, and who helped.

Form: `(credit <credit>)`

- credit: text. The text.

Example, as information:

    (credit "A. Fool, April Fool Games, 1/4/2020")

## date

Gives: information. Games: 457, such as experimental/graph_theory/Oriath, board/space/line/Tic-Tac-Toe Misere, experimental/Flowers.

When the game was made, as year, month and day.

Form: `(date <date>)`

- date: text. Such as "1953-01-01".

Example, as information:

    (date "2015-10-05")

## description

Gives: information. Games: 1287, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

What the game is and where it comes from, in one or a few sentences.

Form: `(description <description>)`

- description: text. The text.

Example, as information:

    (description "A traditional game that comes from Egypt.")

## id (information)

Gives: information. Games: 1292, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

A number in Ludii's own list of games. Leave it out.

Form: `(id <id>)`

- id: text. The number.

Example, as information:

    (id "35")

## info

Gives: all information. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

What the file says about its game, in words.

Form: `(info [<item> | {<items> ..}])`

- item: information. One entry.
- items: list of information. The entries, in any order.

Notes:

- The app shows the description, rules, aliases, origin, date, author, publisher, credit and source. The first sentence of the description, or else of the rules, is the line under the name in the list of games.

Example, as all information:

    (info { (description "Description of The game") (source "Source of the game") (version "1.0.0") (classification "board/space/territory") (origin "Origin of the game.") })

## origin

Gives: information. Games: 644, such as board/race/escape/Grand Trictrac, board/space/connection/Y, board/space/line/Gomoku.

The country or region that the game comes from.

Form: `(origin <origin>)`

- origin: text. The text.

Example, as information:

    (origin "This game was played in Egypt.")

## publisher

Gives: information. Games: 98, such as board/space/line/Squava, board/space/group/Spao, board/space/blocking/Dodo.

Who sells the game.

Form: `(publisher <publisher>)`

- publisher: text. The name.

Example, as information:

    (publisher "Games Inc.")

## rules (information)

Gives: information. Games: 1290 (1 only with an option), such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

The rules in words, for players. Write them so that the game can be played from them.

Form: `(rules <rules>)`

- rules: text. The text.

Example, as information:

    (rules "Try to make a line of four.")

## source

Gives: information. Games: 1111 (1 only with an option), such as board/race/escape/Grand Trictrac, board/space/connection/Y, board/space/line/Gomoku.

Where the rules were found: a book with its page, or an address.

Form: `(source <source>)`

- source: text. The text.

Example, as information:

    (source "Murray 1969")

## version

Gives: information. Games: 1296, such as board/race/escape/Grand Trictrac, board/space/connection/Y, experimental/graph_theory/Oriath.

The version of Ludii that the file was written for.

Form: `(version <version>)`

- version: text. Write "1.3.14".

Example, as information:

    (version "1.3.14")

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
