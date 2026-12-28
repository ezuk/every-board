# Pieces, hands, dice and cards

Pieces, hands and dice stand in `(equipment {...})`. A piece has a name, an owner, perhaps a direction, and perhaps its moves: `(piece "Rook" Each (move Slide Orthogonal ...))`. `(forEach Piece)` in the play then gives the moves of all pieces of the player.

`(piece "Rook" Each)` makes one kind for each player, called "Rook1" and "Rook2". Start rules, `(id "Rook1")` and the `(piece "Rook1")` of a move want the name with the number. With an owner beside it the name goes without: `(id "Rook" Next)`. The piece of whoever moves is `(piece (id "Rook" Mover))`.

A piece on the board can carry a state (`(state at:...)`), a value (`(value Piece at:...)`), a rotation and a number of equal pieces (`(count at:...)`). They are 0, but the count is 1.

A piece whose name has a drawing is shown with it: see pictures.md. Any other name is shown as a counter with the name on it, and `(piece Rename ...)` in the metadata lends it a drawing.

A hand has places like the board. `(sites Hand P1)` gives them, `(handSite P1)` the first of them.

## all DiceEqual

Gives: condition. Games: 17, such as board/race/escape/Pareia de Entrada, board/race/reach/Saturankam, subgame/race/escape/GrandTrictracSubgame.

True if all dice show the same side after a roll.

Form: `(all DiceEqual)`

Notes:

- It compares sides, not numbers, which matters with facesByDie:.

Example, as condition:

    (all DiceEqual)

## all DiceUsed

Gives: condition. Games: 57, such as board/race/escape/Laquet, board/war/replacement/eliminate/all/Tablas Astronomias, subgame/race/escape/MahbousehSubgame.

True if every die has been used by a move of (forEach Die ...) in this turn.

Form: `(all DiceUsed)`

Notes:

- The usual end of a turn with several dice: (then (if (not (all DiceUsed)) (moveAgain))).
- A die that shows 0 counts as used.

Example, as condition:

    (all DiceUsed)

## card (card)

Gives: card. No game uses it.

What a card of a deck is worth.

Form: `(card <type> rank:<rank> value:<value> [trumpRank:<trumpRank>] [trumpValue:<trumpValue>] [biased:<biased>])`

- type: CardType word. Which card.
- rank: whole number. Its rank.
- value: whole number. Its points.
- trumpRank: whole number. Its rank as a trump.
- trumpValue: whole number. Its points as a trump.
- biased: whole number. Its weight in a draw.

Example, as card:

    (card Seven rank:0 value:0 trumpRank:0 trumpValue:0)

## count Pips

Gives: number. Games: 101 (1 only with an option), such as board/space/line/Tic-Tac-Die, board/race/escape/Had, board/race/fill/Lelac.

The sum of the dice.

Form: `(count Pips [<type>] [<role> | of:<of>] [<name>] [in:<in>] [if:<if>])`

- type: Vertex | Edge | Cell. Default: that of the board.
- role: RoleType word. Whose dice. Default: the shared ones.
- of: number. Whose dice, as a number.
- name: text. Changes nothing.
- in: sites. Changes nothing.
- if: condition. Changes nothing.

Example, as number:

    (count Pips)

## deal (start rule)

Gives: start rule. Games: 1, such as dominoes/Block.

Deals dominoes to the players. Cards are not in this version.

Form: `(deal <type> [<count>])`

- type: Dominoes | Cards. Write Dominoes.
- count: whole number. How many for each player. Default: 1.

Notes:

- It deals twice this number in all, whatever the number of players: with four players each gets half of it, here as in Java.

Example, as start rule with dominoes:

    (deal Dominoes 7)

## deck

Gives: equipment. No game uses it.

A deck of cards. Files with it open, but the rules for playing cards are not in this version.

Form: `(deck [<role>] [cardsBySuit:<cardsBySuit>] [suits:<suits>] [{<cards> ..}])`

- role: RoleType word. Whose deck. Default: Shared.
- cardsBySuit: whole number. How many cards each suit has. Default: 13.
- suits: whole number. How many suits. Default: 4.
- cards: list of (card ...). What the cards of each suit are worth.

Example, as equipment:

    (deck)

## dice

Gives: equipment. Games: 161 (1 only with an option), such as board/space/line/Tic-Tac-Die, board/race/escape/Had, board/race/fill/Lelac.

A set of dice, which are rolled together.

Form: `(dice [d:<d>] [faces:{<faces> ..} | facesByDie:{{<facesByDie> ..} ..} | from:<from>] [<role>] num:<num> [biased:{<biased> ..}])`

- d: whole number. How many sides each die has. Default: 6.
- faces: list of whole numbers. The numbers on the sides, for all dice.
- facesByDie: list of lists of whole numbers. The numbers on the sides, for each die.
- from: whole number. The smallest number on the sides, which go up by one. Default: 1.
- role: RoleType word. Whose dice. Default: Shared.
- num: whole number. How many dice.
- biased: list of whole numbers. The weight of each side.

Notes:

- Dice are not rolled by themselves: (do (roll) next:...) rolls at the start of a turn. (count Pips) is their sum, (forEach Die ...) goes through them.
- Dice count as pieces and come before all others. Rules that take the first piece of a player, such as (add (to ...)) without a piece, then find a die: name the piece.

Examples, as equipment:

    (dice d:6 num:2)
    (dice d:2 from:0 num:4)
    (dice faces:{0 1 5 6} num:2)

## face

Gives: number. Games: 22, such as board/war/replacement/eliminate/all/Daldos, board/race/reach/Tourne-Case, board/race/escape/Kolica Atarakua.

The number that a die shows.

Form: `(face <locn>)`

- locn: number. The place of the die.

Example, as number:

    (face (handSite P1))

## forEach Die

Gives: effect. Games: 64, such as board/race/escape/Laquet, board/war/replacement/eliminate/all/Tablas Astronomias, subgame/race/escape/MahbousehSubgame.

Gives the moves for each die that is not used yet, with (pips) for its number. A move uses up its die.

Form: `(forEach Die [<handDiceIndex>] [combined:<combined>] [replayDouble:<replayDouble>] [if:<if>] <moves> [(then ...)])`

- handDiceIndex: number. Which set of dice. Default: 0, the first.
- combined: condition. True to allow the sum of two dice, or of two or three out of three, as one move. Default: False.
- replayDouble: condition. True to play equal dice twice. Default: False.
- if: condition. Only dice that pass this condition, with (pips) for the number. Default: True.
- moves: moves. The moves, with (pips) for the number.

Notes:

- A used die shows 0 and is still tried: if:(!= (pips) 0) keeps moves of no steps away.
- For more moves in the turn: (then (if (not (all DiceUsed)) (moveAgain))) in the moves, and a roll only at the start of the turn, as in the definition "RollEachNewTurnMove".

Example, as consequence:

    (forEach Die if:(!= (pips) 0) (if (= (pips) 6) (forEach Piece)))

## hand

Gives: equipment. Games: 461 (2 only with an option), such as board/space/line/Selbia, board/space/connection/Weave, board/space/blocking/Pong Hau K'i.

Places beside the board where a player keeps pieces.

Form: `(hand <role> [size:<size>])`

- role: RoleType word. Whose hand. Each gives every player one, Shared makes one for all.
- size: whole number. How many places it has. Each can hold a pile. Default: 1.

Notes:

- One place is enough for any number of pieces of one kind. Several kinds need a place each.

Examples, as equipment:

    (hand Each)
    (hand Each size:5)
    (hand Shared)

## is AnyDie

Gives: condition. Games: 4, such as board/war/replacement/eliminate/all/Ad elta stelpur, board/race/escape/Tsun K'i, board/war/replacement/eliminate/all/Sahkku.

True if one of the dice shows a number.

Form: `(is AnyDie [<value>])`

- value: number. The number. It has to be given.

Example, as condition:

    (is AnyDie 6)

## no DicePips

Gives: graphics. No game uses it.

Says that dice show a number instead of dots.

Form: `(no DicePips [<value>])`

- value: true or false. True if the graphic data has to be hidden. Default: True.

Example, as graphics:

    (no DicePips)

## piece (equipment)

Gives: equipment. Games: 1249, such as board/space/connection/Y, board/space/line/Gomoku, experimental/Flowers.

A kind of piece: its name, whose it is, which way it faces and how it moves.

Form: `(piece <name> [<role>] [<direction>] [<flips>] [<generator>] [maxState:<maxState>] [maxCount:<maxCount>] [maxValue:<maxValue>])`

- name: text. The name. It also decides the picture: see pictures.md.
- role: RoleType word. Whose it is. Each makes one kind for every player. Shared is used by all, Neutral by nobody. Default: Each.
- direction: compass direction. The direction it faces, for moves such as Forward. Default: the direction of its player, or N.
- flips: (flips ...). The two values of its state for (flip ...).
- generator: moves. How it moves, with (from) for its place. (forEach Piece) collects these moves.
- maxState: whole number. The largest state it can have, if the rules set one that cannot be known before.
- maxCount: whole number. The largest pile it can have, if the rules cannot tell before.
- maxValue: whole number. The largest value it can have, if the rules cannot tell before.

Notes:

- In the rules a piece is "Disc1" or "Disc2" with the number of the player, or "Disc" where a player stands next to it, as in (id "Disc" Mover). A Neutral piece ends in 0. Shared pieces and the pieces of a game for one player have no number.
- (piece "Pawn" P1 N ...) (piece "Pawn" P2 S ...) gives the players opposite directions. (players {(player N) (player S)}) does it for all pieces at once.
- A piece without moves is right for games where pieces are only placed.

Examples, as equipment:

    (piece "Disc" Each)
    (piece "Dog" P1 (step (to if:(is Empty (to)))))
    (piece "Pawn" P1 N (step Forward (to if:(is Empty (to)))))
    (piece "Disc" Neutral (flips 1 2))

## pips

Gives: number. Games: 64, such as board/race/escape/Laquet, board/war/replacement/eliminate/all/Tablas Astronomias, subgame/race/escape/MahbousehSubgame.

The number of the die that (forEach Die ...) is at.

Form: `(pips)`

Example, as number:

    (pips)

## roll

Gives: effect. Games: 161 (1 only with an option), such as board/space/line/Tic-Tac-Die, board/race/escape/Had, board/race/fill/Lelac.

Rolls all dice of the game.

Form: `(roll [(then ...)])`

Notes:

- It belongs into (do (roll) next:...) at the start of a turn. In a (then ...) it rolls for the next player.

Example, as consequence:

    (roll)

## card (equipment)

Gives: equipment. Not in this version: a file that uses it is refused.

A single card as a piece.

Form: `(card <label> <role> <cardType> rank:<rank> value:<value> trumpRank:<trumpRank> trumpValue:<trumpValue> suit:<suit> [<generator>] [maxState:<maxState>] [maxCount:<maxCount>] [maxValue:<maxValue>])`

- label: text. The name of the card.
- role: RoleType word. The owner of the card.
- cardType: CardType word. The type of a card chosen from the possibilities in the CardType ludeme.
- rank: whole number. The rank of the card in the deck.
- value: whole number. The value of the card.
- trumpRank: whole number. The trump rank of the card in the deck.
- trumpValue: whole number. The trump value of the card.
- suit: whole number. The suit of the card.
- generator: moves. The moves associated with the component.
- maxState: whole number. To set the maximum local state the game should check.
- maxCount: whole number. To set the maximum count the game should check.
- maxValue: whole number. To set the maximum value the game should check.

Not in this version, as equipment:

    (card "Card" Shared King rank:6 value:4 trumpRank:3 trumpValue:4 suit:1)

## card Rank

Gives: number. Not in this version: a file that uses it is refused.

The rank of a card.

Form: `(card Rank at:<at> [level:<level>])`

- at: number. The site where the card is.
- level: number. The level where the card is.

Not in this version, as number:

    (card Rank at:(from) level:(level))

## card Suit

Gives: number. Not in this version: a file that uses it is refused.

The suit of a card.

Form: `(card Suit at:<at> [level:<level>])`

- at: number. The site where the card is.
- level: number. The level where the card is.

Not in this version, as number:

    (card Suit at:(from) level:(level))

## card TrumpRank

Gives: number. Not in this version: a file that uses it is refused.

The rank of a card as a trump.

Form: `(card TrumpRank at:<at> [level:<level>])`

- at: number. The site where the card is.
- level: number. The level where the card is.

Not in this version, as number:

    (card TrumpRank at:(from) level:(level))

## card TrumpSuit

Gives: number. Not in this version: a file that uses it is refused.

The suit that is trumps.

Form: `(card TrumpSuit)`

Not in this version, as number:

    (card TrumpSuit)

## card TrumpValue

Gives: number. Not in this version: a file that uses it is refused.

The points of a card as a trump.

Form: `(card TrumpValue at:<at> [level:<level>])`

- at: number. The site where the card is.
- level: number. The level where the card is.

Not in this version, as number:

    (card TrumpValue at:(from) level:(level))

## deal (effect)

Gives: effect. Not in this version: a file that uses it is refused.

Deals cards or dominoes in the middle of a game.

Form: `(deal <type> [<count>] [beginWith:<beginWith>] [(then ...)])`

- type: Dominoes | Cards. Type of deal.
- count: number. The number of components to deal. Default: 1.
- beginWith: number. To start to deal with a specific player.

Not in this version, as consequence:

    (deal Cards 3 beginWith:(mover))

## die

Gives: equipment. Not in this version: a file that uses it is refused.

A single die as a piece that is moved and turned.

Form: `(die <name> <role> numFaces:<numFaces> [<direction>] [<generator>])`

- name: text. The name of the die.
- role: RoleType word. The owner of the die.
- numFaces: whole number. The number of faces of the die.
- direction: compass direction. The direction of the component.
- generator: moves. The moves associated with the component.

Not in this version, as equipment:

    (die "Die6" All numFaces:6)

## move PlayCard

Gives: moves. Not in this version: a file that uses it is refused.

Plays any card from the hand of the player to the table.

Form: `(move PlayCard [(then ...)])`

Not in this version, as moves:

    (move PlayCard)

## playCard

Gives: effect. Not in this version: a file that uses it is refused.

Plays a card from the hand.

Form: `(playCard [(then ...)])`

Not in this version, as consequence:

    (playCard)

## set TrumpSuit

Gives: effect. Not in this version: a file that uses it is refused.

Makes a suit trumps.

Form: `(set TrumpSuit <suit> | <suits> [(then ...)])`

- suit: number. The suit to choose.
- suits: (difference ...). The possible suits to choose.

Not in this version, as consequence:

    (set TrumpSuit (card Suit at:(handSite Shared)))

Source: Ludii 1.3.14, (c) Cameron Browne and co-authors, CC BY-NC-ND 4.0, used with permission; texts changed and added by Every Board.
