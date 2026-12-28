# An example from start to end

This file was written with the skill from nothing but the text below, before looking at Ludii's own file of the game. It shows what each step of `../GUIDE.md` leaves behind. The files are `../examples/boxijn-barildaan.lud` and `.scenario`.

## The source

What Ludii 1.3.14 says about the rules of Boxijn Barildaan, a game from Mongolia (Ludii team, Maastricht University, CC BY-NC-ND 4.0, with permission):

> Four squares, arranged in a cross shape. The game is played along the lines. Four pieces per player, which begin on the corners of a square, opposite the square where the opponent's pieces are arranged. Players alternate turns moving their pieces. Pieces move three spaces along the lines on the board, capturing any piece on the third. The first two spaces in the move must be empty. Pieces may change direction in a turn, as long as the lines are followed and there is no backtracking. The player who captures all of the opponent's pieces wins.

## The statements

- S1 Four squares in the shape of a cross, around a fifth. The game is played on their 12 corners, along the lines.
- S2 Each player has four pieces on the corners of one square; the two squares lie opposite each other.
- S3 In turn a player moves one piece exactly three points along the lines. It may change direction, but not go back along the line that it has just come.
- S4 The first two points have to be empty.
- S5 An enemy on the third point is captured.
- S6 The player who captures all pieces of the opponent wins.

And the gaps:

- G1 "Capturing any piece on the third": assumed that a piece may not end on an own piece.
- G2 What a player does who cannot move. Assumed to pass, since the text knows only one way to win.
- G3 Who begins, and what happens if a position comes back. P1 begins; nothing is done about repetition.

## The relatives

`node scripts/models.mjs find "three spaces" "along the lines" "change direction"` found Toono, whose pieces also go three points along lines. Its file takes the points at distance 3, `(sites Distance from:(from) (exact 3))`. That is not S3: a piece that goes around three sides of a square ends right beside its start, at distance 1. So the relative gave the frame, and the move had to be written anew. This is the usual case.

## The file

A move is not three small moves but one: from a point to every point that has a way of three lines. For a goal `(to)` there has to be an empty point `(site)` beside it, and an empty point beside both `(site)` and `(from)` that is not the goal itself.

```lud
(define "FirstPoints" (difference (intersection {(sites Around (site)) (sites Around (from)) (sites Empty)}) (sites {(to)})))
(define "HasWay"
    (< 0 (count Sites in:(forEach (intersection (sites Around (to)) (sites Empty))
        if:(and (!= (site) (from)) (< 0 (count Sites in:"FirstPoints")))
    )))
)

(game "Boxijn Barildaan"
    (players 2)
    (equipment {
        ("CrossBoard" 2 4 use:Vertex)
        (piece "Marker" Each
            (move (from) (to (sites Board) if:(and (not (is Friend (who at:(to)))) "HasWay") (apply (remove (to)))))
        )
    })
    (rules
        (start { (place "Marker1" (expand (sites Bottom))) (place "Marker2" (expand (sites Top))) })
        (play (forEach Piece))
        (end (if (no Pieces Next) (result Mover Win)))
    )
)

(metadata (graphics { (show Edges Diagonal Hidden) }))
```

The first version asked `(is Empty <set>)`, which takes one place only, and the checker refused it. A set is asked with `(count Sites in:...)`.

## The proofs

Seven of the nine statements and gaps have a scenario. The one for S3 was worked out by hand first, on paper with the names of `describe`:

    scenario S3 Three steps on an empty board, with turns
      clear
      put Marker1 on B1
      put Marker2 on C4
      turn P1
      expect moves from B1: A3 B4 C3 C1 D2 B2

    scenario S4 The first two points have to be empty
      clear
      put Marker1 on B1
      put Marker2 on B2 C4
      turn P1
      expect moves from B1: B2 C3 D2

B2, right beside B1, is in the first list. With the rule of Toono it would not be, and this scenario would have failed.

## The games

`try` played 50 games at random: 33 won by the first player, 17 by the second, 10 to 42 moves long, every rule in effect. In 10 of them a player had no move and had to pass. That is gap G2 at work, so it matters and belongs into the hand-over.

## The picture

The first picture showed dotted diagonals in every square, as if pieces could go along them. The last line of the file takes them away. The rules were right before, but a player would have read the board wrongly.

## The comparison

Only here Ludii's own file was opened. `compare` found a difference after four moves: there a turn is made of three single steps, and a piece that finds no third step stays where it is after two. By the text a piece moves three points, so the difference is one of reading, and it is now known. For a game without another file this step falls away, and the scenarios are all there is.

## What is handed over

> The file plays Boxijn Barildaan by the rules in Ludii's description. Nothing is missing. Three things are assumed: a piece may not capture its own side (G1), a player who cannot move passes, which happened in one game out of five (G2), and nothing is said about repetition (G3). S1 to S6 and G1 are proven by five scenarios. In 50 random games every rule came into effect.
