//! What stays in the game after Java has tried moves and taken them back, and positions that repeat.
//!
//! Each game adds what it asks about to the scores. The choices and the final scores come from
//! games played in Java.

use super::{Session, scores};

/// Passing does not repeat the first situation: it is noted before anybody can move.
#[test]
fn the_first_situation() {
    for kind in ["Situational", "SituationalInTurn"] {
        let game = format!(
            r#"(game "Test" (players 2) (equipment {{ (board (rectangle 1 4)) (piece "Disc" Each) }})
 (rules (start {{ (place "Disc1" 0) (place "Disc2" 3) }})
   (play (or (move Pass) (move (from (sites Occupied by:Mover)) (to (sites Empty)))
     (then (if (is Repeat {kind}) (addScore Mover (count Moves))))))
   (end (if (>= (count Moves) 8) (byScore)))))"#
        );
        assert_eq!(scores(&game, &[1, 2, 2, 2, 1, 2, 2, 1]), [0, 0]);
        assert_eq!(scores(&game, &[0, 1, 2, 2, 0, 1, 2, 1]), [0, 0]);
    }
}

/// Pieces are swapped on the kind of site that the board is played on.
#[test]
fn swapped_pieces() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 3) use:Vertex) (piece "Disc" Each) })
 (rules (start { (place "Disc1" 0) (place "Disc2" 3) (place "Disc1" 2) })
   (play (or
     (move Swap Pieces
       (min (array (sites Occupied by:All))) (max (array (sites Occupied by:All))))
     (move Add (to (sites Empty)))
     (then (addScore Mover (* (what at:0) (count Pieces Mover))))))
   (end (if (or (is Full) (>= (count Moves) 20)) (byScore)))))"#;
    assert_eq!(scores(game, &[0, 5, 3, 0, 0, 1, 0, 1, 2, 1]), [15, 16]);
    assert_eq!(scores(game, &[3, 1, 3, 1, 0, 1, 1]), [16, 9]);
}

/// The state of the lower levels, after pieces were put on them and taken off.
#[test]
fn states_in_stacks() {
    let game = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 3)) (piece "Disc" Each) })
 (rules (meta (no Repeat)) (start (place Stack items:{"Disc1" "Disc2"} 0))
   (play (or {
     (move Remove (sites Occupied by:All))
     (move Add (piece (id "Disc" Mover) state:(% (count Moves) 3))
       (to (sites Board) if:(> 4 (size Stack at:(to)))) stack:True)
   } (then (addScore Mover (state at:(last To) level:0)))))
   (end (if (>= (count Moves) 15) (byScore)))))"#;
    assert_eq!(scores(game, &[1, 0, 3, 5, 3, 1, 0, 2, 1, 3, 0, 2, 2, 2, 0]), [3, 4]);
}

/// The same for pieces that go from one stack to another.
#[test]
fn states_of_pieces_that_moved() {
    let game = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 3)) (piece "Disc" Each) })
 (rules (meta (no Repeat)) (start (place Stack items:{"Disc1" "Disc2"} 0))
   (play (or {
     (move (from (sites Occupied by:All)) (to (sites Board)))
     (move Add (piece (id "Disc" Mover) state:(% (count Moves) 3))
       (to (sites Board) if:(> 4 (size Stack at:(to)))) stack:True)
   } (then (addScore Mover (+ (state at:(last To)) (* 10 (state at:0 level:0)))))))
   (end (if (>= (count Moves) 15) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 1, 5, 3, 0, 2, 0, 5, 1, 3, 0, 6, 2, 3, 4]), [8, 6]);
}

/// The state that a tried move gives to the pieces in a hand.
#[test]
fn state_in_a_hand() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 2)) (hand Each) (piece "Disc" Each) })
 (rules (meta (no Repeat))
   (start { (place "Disc1" (handSite P1) count:3) (place "Disc2" (handSite P2) count:3) })
   (play (or
     (move (from (handSite Mover)) (to (sites Empty))
       (then (set State at:(handSite Next) (count Moves))))
     (move (from (sites Occupied by:Mover container:"Board")) (to (sites Empty)))
     (then (addScore Mover (state at:(handSite Next))))))
   (end (if (>= (count Moves) 12) (byScore)))))"#;
    assert_eq!(scores(game, &[1, 0, 1, 1, 0, 0, 0]), [9, 6]);
}

/// Taking back a promotion leaves one piece, however many there were.
#[test]
fn promoted_pieces_in_a_hand() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 2)) (hand Each) (piece "Disc" Each) (piece "Ball" Each) })
 (rules (meta (no Repeat))
   (start { (place "Disc1" (handSite P1) count:4) (place "Disc2" (handSite P2) count:4) })
   (play (or {
     (move Promote (handSite Mover) (piece "Ball") Mover)
     (move Add (piece (id "Disc" Mover)) (to (sites Empty)))
     (move Remove (sites Occupied by:Next container:"Board"))
   } (then (addScore Mover (count at:(handSite Next))))))
   (end (if (>= (count Moves) 12) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 1, 1, 2, 0, 2, 0, 2, 1, 1, 0, 2]), [9, 6]);
}

/// Copies that were tried.
#[test]
fn copied_pieces() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 2)) (hand Each) (piece "Disc" Each) })
 (rules (meta (no Repeat))
   (start {
     (place "Disc1" (handSite P1) count:3 state:2) (place "Disc2" (handSite P2) count:3 state:2)
     (place "Disc1" 0) (place "Disc2" 3) })
   (play (or
     (move (from (sites Occupied by:Mover container:"Board")) (to (handSite Mover)) copy:True)
     (move (from (sites Occupied by:Mover container:"Board")) (to (sites Empty)))
     (then (addScore Mover (+ 1 (state at:(handSite Mover)))))))
   (end (if (>= (count Moves) 8) (byScore)))))"#;
    assert_eq!(scores(game, &[2, 0, 0, 2, 0, 0, 0, 2]), [4, 4]);
}

/// Values that tried moves have the game remember or forget.
#[test]
fn remembered_values() {
    let game = |then: &str| {
        format!(
            r#"(game "Test" (players 2) (equipment {{ (board (rectangle 1 4)) (piece "Disc" Each) }})
 (rules (meta (no Repeat)) (start {{ (place "Disc1" 0) (place "Disc2" 3) }})
   (play (move (from (sites Occupied by:Mover)) (to (sites Empty)) (then (and {{
     (if (< 0 (size Array (values Remembered)))
       (addScore Mover (+ 1 (arrayValue (values Remembered) index:0))))
     {then}
   }}))))
   (end (if (or (no Moves Next) (>= (count Moves) 12)) (byScore)))))"#
        )
    };
    let noted = game("(remember Value (last To))");
    assert_eq!(scores(&noted, &[1, 1, 1, 1, 1, 0, 0]), [9, 8]);
    assert_eq!(scores(&noted, &[0, 1, 1, 1, 0, 0]), [6, 7]);
    let forgotten = game(
        "(if (is Even (count Moves)) (remember Value (last To)))
         (if (is Odd (count Moves)) (forget Value (last From)))",
    );
    assert_eq!(scores(&forgotten, &[1, 1, 1, 1, 1, 0, 0]), [10, 4]);
    assert_eq!(scores(&forgotten, &[0, 1, 1, 1, 0, 0]), [7, 5]);
}

/// A trigger that was only tried goes off all the same.
#[test]
fn triggers_that_were_tried() {
    let game = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 4)) (piece "Disc" Each) })
 (rules (meta (no Repeat)) (start { (place "Disc1" 0) (place "Disc2" 3) })
   (play (move (from (sites Occupied by:Mover)) (to (sites Empty)) (then (and {
     (if (is Triggered "Seen" Mover) (addScore Mover 1))
     (if (is Even (last To)) (trigger "Seen" Mover))
   }))))
   (end (if (or (no Moves Next) (>= (count Moves) 12)) (byScore)))))"#;
    assert_eq!(scores(game, &[0, 0, 1, 1, 0, 0, 1]), [0, 1]);
}

/// Scores that were tried stay in what Java knows a situation by.
#[test]
fn situations_after_tried_scores() {
    let game = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 4)) (piece "Disc" Each) })
 (rules (meta (no Repeat Situational)) (start { (place "Disc1" 0) (place "Disc2" 3) })
   (play (or
     (move (from (sites Occupied by:Mover)) (to (sites Empty))
       (then (if (is Even (last To)) (addScore Mover 1))))
     (move (from (sites Occupied by:Mover)) (to (sites Empty))
       (then (if (is Odd (last To)) (addScore Mover -1))))))
   (end (if (>= (count Moves) 25) (byScore)))))"#;
    let choices = [2, 1, 3, 1, 2, 3, 1, 2, 2, 3, 2, 2, 2, 1, 1, 1, 3, 3, 3, 3, 2, 3, 1, 1, 2];
    assert_eq!(scores(game, &choices), [-3, -3]);
}

/// The sites that can be played on without a board.
#[test]
fn playable_sites_without_a_board() {
    let game = r#"(game "Test" (players 2) (equipment { (boardless Square) (piece "Disc" Each) })
 (rules (meta (no Repeat))
   (play (or
     (if (= 0 (count Pieces All))
       (move Add (to (centrePoint)))
       (move Add (to (sites Around (sites Occupied by:All) if:(is Empty (to))))))
     (move Remove (sites Occupied by:Next))
     (then (addScore Mover (count Sites in:(sites Playable))))))
   (end (if (>= (count Moves) 8) (byScore)))))"#;
    assert_eq!(scores(game, &[0, 3, 3, 7, 3, 2, 16, 26]), [67, 62]);
    assert_eq!(scores(game, &[0, 8, 0, 0, 7, 2, 11, 4]), [28, 37]);
}

/// Looking for any move goes on with the lists of pieces from before a move was tried.
#[test]
fn any_move_of_pieces_that_were_tried() {
    for kind in ["", "on:Cell"] {
        let game = format!(
            r#"(game "Test" (players 2) (equipment {{ (board (rectangle 1 5))
   (piece "Disc" Each (move Step (to if:(is Empty (to))) stack:True)) }})
 (rules (meta (no Repeat)) (start {{ (place "Disc1" {{0 1}}) (place "Disc2" {{3 4}}) }})
   (play (forEach Piece {kind} (then (if (no Moves Next) (addScore Mover (count Moves))))))
   (end (if (or (no Moves Next) (>= (count Moves) 20)) (byScore)))))"#
        );
        assert_eq!(scores(&game, &[0]), [1, 0]);
    }
}

/// An empty site that was tried forgets the value and the rotation that it had.
#[test]
fn what_an_empty_site_keeps() {
    let game = |then: &str| {
        format!(
            r#"(game "Test" (players 2) (equipment {{ (board (rectangle 1 3)) (piece "Disc" Each) }})
 (rules (meta (no Repeat))
   (play (or (move Add (piece (id "Disc" Mover)) (to (sites Empty)))
     (move Remove (sites Occupied by:All)) (then (and {then}))))
   (end (if (>= (count Moves) 12) (byScore)))))"#
        )
    };
    let values = game(
        "(set Value at:(last To) (+ 1 (% (count Moves) 2))) (addScore Mover (value Piece at:1))",
    );
    assert_eq!(scores(&values, &[2, 0, 0, 2, 1, 0, 0, 2, 1, 1, 2, 0]), [4, 8]);
    assert_eq!(scores(&values, &[1, 2, 1, 2, 1, 0, 2, 1, 2, 1, 0, 1]), [0, 2]);
    let rotations = game(
        "(set Rotation (to (last To)) (+ 1 (% (count Moves) 2))) (addScore Mover (rotation at:1))",
    );
    assert_eq!(scores(&rotations, &[2, 0, 0, 2, 0, 0, 0, 1, 2, 0, 2, 2]), [2, 2]);
    assert_eq!(scores(&rotations, &[1, 2, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0]), [3, 3]);
}

/// A piece in a hand turns even if the rule names a vertex.
#[test]
fn rotation_in_a_hand() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 2) use:Vertex) (hand Each) (piece "Disc" Each) })
 (rules (meta (no Repeat))
   (start { (place "Disc1" (handSite P1) count:3) (place "Disc2" (handSite P2) count:3) })
   (play (or (move (from (handSite Mover)) (to (sites Empty)))
     (move (from (sites Occupied by:Mover container:"Board")) (to (sites Empty)))
     (then (and (set Rotation (to (handSite Mover)) previous:False)
       (addScore Mover (rotation Cell at:(handSite Mover)))))))
   (end (if (>= (count Moves) 8) (byScore)))))"#;
    assert_eq!(scores(game, &[2, 1, 3, 1, 0, 0, 0]), [3, 1]);
    assert_eq!(scores(game, &[2, 2, 1, 1, 1, 1, 0, 0]), [3, 3]);
}

/// What the lowest level of a stack hides, and from whom.
#[test]
fn hidden_levels() {
    let game = r#"(game "Test" (players 2) (equipment { (board (rectangle 1 3)) (piece "Disc" Each) })
 (rules (meta (no Repeat)) (start (place Stack items:{"Disc1" "Disc2"} 0))
   (play (or (move Remove (sites Occupied by:All))
     (move Add (piece (id "Disc" Mover)) (to (sites Board) if:(> 3 (size Stack at:(to)))) stack:True)
     (then (and {
       (set Hidden What at:(last To) to:Next)
       (if (is Hidden What at:0 level:0 to:Mover) (addScore Mover 1))
       (if (is Hidden What at:0 level:0 to:Next) (addScore Mover 10))
     }))))
   (end (if (>= (count Moves) 15) (byScore)))))"#;
    assert_eq!(scores(game, &[2, 1, 3, 1, 0, 3, 0, 4, 1, 3, 2, 2, 3, 0, 1]), [11, 2]);
    assert_eq!(scores(game, &[2, 0, 4, 0, 2, 1, 0, 1, 0, 2, 1, 2, 1, 3, 4]), [3, 30]);
}

/// Each forced move tries the first move once more. What the player adds is then taken back to what
/// it met in the first try.
#[test]
fn tried_once_for_each_forced_move() {
    let game = r#"(game "Test" (players 3) (equipment { (board (hex 2))
   (piece "Disc" Each (move Step (to if:(is Empty (to))) stack:True))
   (piece "Ball" Each (move Step (to if:(is Empty (to))) stack:True)) })
 (rules (meta (automove)) (start (place "Disc3" 1))
   (play (or {
     (move Add (piece (id "Disc" Mover)) (to (sites Empty)
       if:(= 1 (count Pieces All in:(sites Around (to) Orthogonal)))))
     (move Add (piece (id "Ball" Mover)) (to (sites Empty) if:(is Even (to))))
     (move Add (piece (id "Disc" Mover)) (to (sites Empty)
       if:(< 1 (count Pieces Mover in:(sites Around (to))))))
     } (then (and {
       (remove (sites Around (last To) if:(is Enemy (who at:(to)))) at:EndOfTurn)
       (set State at:(last To) (% (count Moves) 2))
       (addScore Mover 1)
       (set Var "Asked" (if (is Threatened (id "Ball1") at:3 (and (forEach Piece "Disc")
         (move Step (from (sites Occupied by:Mover))
           (to if:(not (is Friend (who at:(to)))) (apply (remove (to))))))) 1 0))
     }))))
   (end (if (no Moves Next) (result Mover Win)))))"#;
    assert_eq!(scores(game, &[0, 0, 0]), [6, 8, 0]);
    assert_eq!(scores(game, &[2, 0, 0]), [5, 8, 0]);
}

/// The legal moves know the level that their piece reached in the last try.
#[test]
fn levels_of_forced_moves() {
    let game = r#"(game "Test" (players 3) (equipment { (board (rectangle 1 3))
   (piece "Disc" Each (move Step (to if:(is Empty (to))) stack:True))
   (piece "Ball" Each (move Step (to if:(is Empty (to))))) })
 (rules (meta (automove))
   (play (or {
     (move Add (piece (id "Disc" Mover)) (to (sites Empty) if:(is Even (to))))
     (move Add (piece (id "Ball" Mover)) (to (sites Empty) if:(is Even (to))))
     } (then (and {
       (remove (sites Occupied by:Mover) at:EndOfTurn)
       (set Value at:(last To) (% (count Moves) 2))
       (forget Value (last To))
       (set Var "Asked" (if (can Move (forEach Piece Next)) 1 0))
     }))))
   (end (if (no Moves Next) (result Mover Win)))))"#;
    let session = Session::of(game);
    let levels: Vec<i32> = session.trial.legal().iter().map(|m| m.chosen_levels().1).collect();
    assert_eq!(levels, [0, 0, 1, 1]);
}

/// The longest turn and the condition for afterwards both try every move. A build with checks looks
/// whether anything is left of them each time.
#[test]
fn everything_that_moves_write_is_taken_back() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 3) {(track "Round" "0,E,N,W" loop:True)}) (hand Each) (piece "Disc" Each) })
 (rules (meta (no Repeat PositionalInTurn)) (start (place "Disc2" 4))
   (play (max Moves (do
     (or (move Add (to (sites Empty))) (move Remove (sites Occupied by:Next)) (then (and {
       (addScore Mover (last To)) (set Pending) (set Pot (+ 1 (pot))) (set Counter)
       (set Var (last To)) (set Var "Named" (last To)) (set Value Next (last To))
       (remember Value (last To)) (remember Value "Listed" (last To)) (forget Value 3)
       (remember State) (set State at:(last To) 1) (set Hidden (sites {8}) to:Next)
       (trigger "Seen" Mover) (note "Here") (set Score Next (var))
       (if (is Even (count Moves)) (moveAgain)) (if (is Pending) (set Pot 0))
       (if (is Triggered "Seen" Next) (swap Pieces 4 5))
       (if (is Visited (last To)) (set Count at:(last To) 1))
     })))
     ifAfterwards:(<= 0 (+ {(pot) (var) (value Player Next) (count Pieces Mover)})))))
   (end (if (>= (count Moves) 12) (byScore)))))"#;
    let mut session = Session::of(game);
    for turn in 0..12 {
        let legal = session.trial.legal().len();
        assert!(legal > 1, "{legal} moves in turn {turn}");
        session.play(turn * 5 % legal);
    }
    assert!(session.trial.is_over());
}

/// What can be done after a roll is worked out in a look ahead.
#[test]
fn dice_that_are_rolled_in_a_look_ahead_lie_as_before() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (rectangle 1 9)) (dice d:3 num:2) (piece "Disc" Each) })
 (rules
   (play (do (roll) next:(max Moves (forEach Die (move Add (to (sites Empty)))))))
   (end (if (is Full) (result Mover Win)))))"#;
    let mut session = Session::of(game);
    while !session.trial.is_over() {
        session.play(0);
    }
    assert_eq!(session.trial.play().state.turn.number, 9);
}

/// Java forgets that the ends of the last move were visited once it has asked whether there is a move.
#[test]
fn steps_are_taken_anew_once_sites_no_longer_count_as_visited() {
    let steps =
        "(count Steps Orthogonal (step Orthogonal (to if:(not (is Visited (to))))) (from) (site))";
    let game = format!(
        r#"(game "Test" (players 2) (equipment {{ (board (square 3)) (piece "Disc" Each) }})
   (rules (start (place "Disc1" 0))
     (play (move (from (sites Occupied by:Mover)) (to (forEach (sites Empty)
         if:(and (< 0 {steps}) (can Move (move Add (to (sites Empty)))))))
       (then (moveAgain))))
     (end (if (no Moves Mover) (result Mover Win)))))"#
    );
    let mut session = Session::of(&game);
    for _ in 0..4 {
        session.play(0);
    }
}
