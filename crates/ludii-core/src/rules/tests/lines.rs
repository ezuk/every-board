//! Lines, threats, patterns and the rules for every move. The expected moves and results are those
//! that the Java reference gives for the same texts, choosing the same moves.

use super::follow;

#[test]
fn exact_lines_end_the_game() {
    let text = r#"
(game "Line" (players 2)
  (equipment {(board (rectangle 3 4)) (piece "Ball" Each) (piece "Disc" Each)})
  (rules (play (move Add (to (sites Empty))))
    (end (if (is Line 3 exact:True) (result Mover Win)))))"#;
    let turns = [
        ("A0 A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11", 5),
        ("A0 A1 A2 A3 A4 A6 A7 A8 A9 A10 A11", 4),
        ("A0 A1 A2 A3 A6 A7 A8 A9 A10 A11", 3),
        ("A0 A1 A2 A6 A7 A8 A9 A10 A11", 2),
        ("A0 A1 A6 A7 A8 A9 A10 A11", 5),
        ("A0 A1 A6 A7 A8 A10 A11", 3),
        ("A0 A1 A6 A8 A10 A11", 0),
        ("A1 A6 A8 A10 A11", 2),
        ("A1 A6 A10 A11", 1),
    ];
    follow(text, &turns, Some(1));
}

#[test]
fn lines_can_need_different_pieces_and_the_biggest_is_counted() {
    let text = r#"
(game "Mixed" (players 2)
  (equipment {(board (square 4)) (piece "Ball" Each) (piece "Disc" Each)})
  (rules (play (move Add (to (sites Empty))))
    (end {(if (is Line 3 Orthogonal whats:{(id "Ball" P1) (id "Ball" P2)} throughHowMuch:2) (result Mover Win))
          (if (>= (count SizeBiggestLine) 4) (result Mover Loss))})))"#;
    let turns = [
        ("A0 A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15", 1),
        ("A0 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15", 6),
        ("A0 A2 A3 A4 A5 A6 A8 A9 A10 A11 A12 A13 A14 A15", 5),
        ("A0 A2 A3 A4 A5 A8 A9 A10 A11 A12 A13 A14 A15", 7),
        ("A0 A2 A3 A4 A5 A8 A9 A11 A12 A13 A14 A15", 9),
        ("A0 A2 A3 A4 A5 A8 A9 A11 A12 A14 A15", 7),
        ("A0 A2 A3 A4 A5 A8 A9 A12 A14 A15", 8),
    ];
    follow(text, &turns, Some(1));
}

#[test]
fn a_move_may_not_leave_the_king_under_threat() {
    let text = r#"
(game "Kings" (players 2)
  (equipment {(board (square 3)) (piece "King" Each (move Step (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))) (piece "Guard" Each (move Step Orthogonal (to if:(is Empty (to)))))})
  (rules (start {(place "King1" 0) (place "Guard1" 1) (place "King2" 8) (place "Guard2" 7)})
    (play (do (forEach Piece) ifAfterwards:(not (is Threatened (id "King" Mover)))))
    (end (if (no Moves Next) (result Mover Win)))))"#;
    let turns = [
        ("M0>3 M1>4 M1>2", 2),
        ("M8>5 M7>4 M7>6", 0),
        ("M0>3 M2>1", 1),
        ("M5>8 M5>2 M7>8 M7>4 M7>6", 0),
        ("M0>3 M1>4 M1>2", 0),
        ("M8>5 M7>4 M7>6", 0),
        ("M3>6 M3>0 M1>4 M1>2 M1>0", 3),
        ("M5>8 R5>2 M7>8 M7>4 M7>6", 2),
        ("M3>6 M3>0 M2>1", 2),
        ("M5>2 M8>7", 1),
        ("M3>6 M3>0 M1>4 M1>2 M1>0", 2),
        ("M5>8 M5>2 M7>8 M7>6", 2),
        ("M3>6 M3>0 M4>7 M4>1", 2),
        ("M5>2", 0),
    ];
    follow(text, &turns, None);
}

#[test]
fn sites_can_be_under_threat_and_pieces_within_them() {
    let text = r#"
(game "Castle" (players 2)
  (equipment {(board (rectangle 3 4)) (piece "King" Each (move Step (to if:(is Empty (to))))) (piece "Guard" Each (move Step Orthogonal (to if:(is Empty (to)))))})
  (rules (start {(place "King1" 0) (place "Guard2" 11)})
    (play (if (is Threatened (id "King" Mover) in:(sites {1 2 6 7}))
              (forEach Piece)
              (move Add (piece (id "Guard" Mover)) (to (sites Empty)))))
    (end (if (is Within (id "King" Mover) in:(sites {5 9})) (result Mover Win)))))"#;
    let turns = [
        ("A1 A2 A3 A4 A5 A6 A7 A8 A9 A10", 3),
        ("A1 A2 A3 A5 A6 A7 A8 A9 A10", 3),
        ("A1 A2 A3 A6 A7 A8 A9 A10", 5),
        ("A1 A2 A3 A6 A7 A9 A10", 3),
        ("A1 A2 A3 A7 A9 A10", 3),
        ("A1 A2 A3 A9 A10", 1),
        ("A1 A3 A9 A10", 0),
        ("A3 A9 A10", 2),
        ("A3 A9", 1),
        ("A3", 0),
        ("P", 0),
        ("P", 0),
    ];
    follow(text, &turns, Some(0));
}

#[test]
fn patterns_and_relations() {
    let text = r#"
(game "Shape" (players 2)
  (equipment {(board (square 4)) (piece "Ball" Each)})
  (rules (play (move Add (to (sites Empty))))
    (end {(if (is Pattern {F R F R F}) (result Mover Win))
          (if (and (is Related Diagonal (last To) (sites {0 3})) (is Related Orthogonal (last To) 5)) (result Mover Loss))})))"#;
    let turns = [
        ("A0 A1 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15", 1),
        ("A0 A2 A3 A4 A5 A6 A7 A8 A9 A10 A11 A12 A13 A14 A15", 6),
        ("A0 A2 A3 A4 A5 A6 A8 A9 A10 A11 A12 A13 A14 A15", 5),
    ];
    follow(text, &turns, Some(2));
}

#[test]
fn a_target_configuration() {
    let text = r#"
(game "Target" (players 2)
  (equipment {(board (rectangle 1 4)) (piece "Ball" Each)})
  (rules (play (move Add (to (sites Empty))))
    (end (if (is Target {1 2 1} {0 1 3}) (result P1 Win)))))"#;
    let turns = [("A0 A1 A2 A3", 1), ("A0 A2 A3", 0), ("A2 A3", 1), ("A2", 0), ("P", 0), ("P", 0)];
    follow(text, &turns, Some(0));
}

#[test]
fn pieces_fall_when_their_support_goes() {
    let text = r#"
(game "Gravity" (players 2)
  (equipment {(board (square 3 pyramidal:True) use:Vertex) (piece "Ball" Each)})
  (rules (meta (gravity))
    (start {(place "Ball1" {0 1 3 4}) })
    (play (or (move Add (to (sites Empty) if:(is Flat))) (move Remove (sites Occupied by:All))))
    (end (if (is Line 3 SameLayer) (result Mover Win)))))"#;
    let turns = [
        ("A2 A5 A6 A8 A11 A12 A13 R0 R1 R3 R4", 10),
        ("A2 A5 A8 A11 A12 A13 R0 R1 R6", 3),
        ("A2 A5 A8 A12 A13 R0 R1 R6 R11", 3),
    ];
    follow(text, &turns, Some(1));
}

#[test]
fn a_piece_that_holds_up_two_others_cannot_leave() {
    let text = r#"
(game "Pin" (players 2)
  (equipment {(board (square 3 pyramidal:True) use:Vertex) (piece "Ball" Each)})
  (rules (meta (pin SupportMultiple))
    (start {(place "Ball1" {0 1 3 4 2 5}) (place "Ball2" 9) })
    (play (or (move Add (to (sites Empty) if:(is Flat))) (move Remove (sites Occupied by:All))))
    (end (if (is Line 3 SameLayer) (result Mover Win)))))"#;
    let turns = [
        ("A6 A8 A11 A12 A13 R0 R2 R3 R4 R9", 3),
        ("A6 A8 A11 A13 R0 R2 R3 R4 R9 R12", 1),
        ("A6 A11 A13 R0 R2 R3 R4 R8 R9 R12", 3),
    ];
    follow(text, &turns, Some(1));
}

#[test]
fn forced_moves_are_made_at_once() {
    let text = r#"
(game "Auto" (players 2)
  (equipment {(board (rectangle 2 5)) (piece "Ball" Each)})
  (rules (meta (automove))
    (play (move Add (to (sites Empty) if:(or (is In (to) (sites {0 3 5})) (!= 0 (who at:(- (to) 1)))))))
    (end (if (no Moves Next) (result Mover Win)))))"#;
    let turns = [("A0 A3 A5", 2)];
    follow(text, &turns, Some(1));
}

#[test]
fn a_piece_may_not_move_onto_what_it_holds_up() {
    let text = r#"
(game "NoStack" (players 2)
  (equipment {(board (square 4 pyramidal:True) use:Vertex) (piece "Ball" Each (move Step All (to if:(is Flat (to)))))})
  (rules (meta {(noStackOn Fallen) (gravity PyramidalDrop)})
    (start {(place "Ball1" {0 1 4 5}) (place "Ball2" {2 6 16})})
    (play (or (forEach Piece) (move Add (to (sites Empty) if:(is Flat)))))
    (end (if (is Line 4 SameLayer) (result Mover Win)))))"#;
    let turns = [
        (
            "M0>7 M0>8 M0>1 M1>8 M1>10 M1>2 M1>0 M1>7 M4>8 M4>1 M4>0 M4>7 M5>10 M5>2 M5>1 M5>8 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29",
            0,
        ),
        (
            "M2>10 M2>12 M2>3 M2>1 M2>8 M12>22 M12>3 M12>2 M12>10 M12>20 M22>29 M22>12 M22>10 M22>20 M22>28 A0 A3 A5 A17 A18 A20 A26 A27 A28 A29",
            6,
        ),
        (
            "M8>18 M8>20 M8>10 M8>2 M8>1 M8>0 M8>7 M8>17 M1>8 M1>10 M1>2 M1>0 M1>7 M7>17 M7>18 M7>8 M7>1 M7>0 M10>20 M10>22 M10>12 M10>3 M10>2 M10>1 M10>8 M10>18 A0 A5 A12 A17 A18 A20 A26 A27 A28 A29",
            21,
        ),
        (
            "M2>10 M2>12 M2>3 M2>1 M2>8 M22>29 M22>12 M22>10 M22>20 M22>28 A0 A10 A12 A17 A18 A20 A26 A27 A28 A29",
            15,
        ),
        (
            "M8>18 M8>20 M8>10 M8>2 M8>1 M8>0 M8>7 M8>17 M1>8 M1>10 M1>2 M1>0 M1>7 M7>17 M7>18 M7>8 M7>1 M7>0 M3>12 M3>2 M3>10 A0 A10 A12 A17 A18 A26 A27 A28 A29",
            15,
        ),
        (
            "M2>10 M2>12 M2>3 M2>1 M2>8 M22>29 M22>12 M22>10 M22>20 M22>28 M20>28 M20>29 M20>22 M20>12 M20>10 M20>8 M20>18 M20>27 A0 A7 A10 A12 A17 A18 A26 A27 A28 A29",
            10,
        ),
        (
            "M3>12 M3>2 M3>10 M1>8 M1>10 M1>2 M1>0 M1>7 M8>18 M8>20 M8>10 M8>2 M8>1 M8>0 M8>7 M8>17 A0 A7 A10 A12 A17 A18 A20 A26 A27 A29",
            16,
        ),
        (
            "M2>10 M2>12 M2>3 M2>1 M2>8 M22>29 M22>12 M22>10 M22>20 M22>28 M28>29 M28>22 M28>20 M28>18 M28>27 A7 A10 A12 A17 A18 A20 A26 A27 A29",
            5,
        ),
        (
            "M3>12 M3>2 M3>10 M1>8 M1>10 M1>2 M1>0 M1>7 M8>18 M8>20 M8>10 M8>2 M8>1 M8>0 M8>7 M8>17 M0>7 M0>8 M0>1 A7 A10 A12 A17 A18 A20 A22 A26 A27",
            21,
        ),
        (
            "M2>10 M2>12 M2>3 M2>1 M2>8 M28>29 M28>22 M28>20 M28>18 M28>27 M29>22 M29>20 M29>28 A7 A10 A17 A18 A20 A22 A26 A27",
            12,
        ),
        (
            "M3>12 M3>2 M3>10 M1>8 M1>10 M1>2 M1>0 M1>7 M8>18 M8>20 M8>10 M8>2 M8>1 M8>0 M8>7 M8>17 M0>7 M0>8 M0>1 M12>22 M12>3 M12>2 M12>10 M12>20 A7 A10 A17 A18 A20 A22 A26 A27 A29",
            11,
        ),
    ];
    follow(text, &turns, Some(1));
}

#[test]
fn a_line_has_to_be_seen_from_above() {
    let text = r#"
(game "Visible" (players 2)
  (equipment {(board (square 4 pyramidal:True) use:Vertex) (piece "Ball" Each)})
  (rules (play (move Add (to (sites Empty) if:(is Flat))))
    (end (if (is Line 4 isVisible:True) (result Mover Win)))))"#;
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 6),
        ("A0 A1 A2 A3 A7 A8 A12 A17 A18 A20 A22 A26 A27 A28 A29", 12),
        ("A0 A1 A2 A3 A7 A8 A12 A17 A18 A20 A22 A26 A28 A29", 6),
        ("A0 A1 A2 A3 A7 A8 A17 A18 A20 A22 A26 A28 A29", 4),
        ("A0 A1 A2 A3 A8 A17 A18 A20 A22 A26 A28 A29", 7),
        ("A0 A1 A2 A3 A8 A17 A18 A22 A26 A28 A29", 0),
        ("A1 A2 A3 A8 A17 A18 A22 A26 A28 A29", 1),
        ("A1 A3 A8 A17 A18 A22 A26 A28 A29", 4),
        ("A1 A3 A8 A17 A22 A26 A28 A29", 4),
        ("A1 A3 A8 A16 A17 A26 A28 A29", 4),
        ("A1 A3 A8 A16 A26 A28 A29", 1),
        ("A1 A6 A8 A16 A26 A28 A29", 1),
        ("A1 A8 A16 A26 A28 A29", 0),
        ("A8 A16 A26 A28 A29", 0),
        ("A4 A5 A13 A14 A16 A26 A28 A29", 7),
        ("A4 A5 A13 A14 A16 A26 A28", 5),
    ];
    follow(text, &turns, Some(2));
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 5),
        ("A0 A1 A2 A3 A7 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 7),
        ("A0 A1 A2 A3 A7 A10 A12 A18 A20 A22 A26 A27 A28 A29", 6),
        ("A0 A1 A2 A3 A7 A10 A18 A20 A22 A26 A27 A28 A29", 11),
        ("A0 A1 A2 A3 A7 A10 A18 A20 A22 A26 A27 A29", 8),
        ("A0 A1 A2 A3 A7 A10 A18 A20 A26 A27 A29", 8),
        ("A0 A1 A2 A3 A7 A10 A18 A20 A27 A29", 7),
        ("A0 A1 A2 A3 A7 A10 A18 A27 A29", 0),
        ("A1 A2 A3 A7 A10 A18 A27 A29", 4),
        ("A1 A2 A3 A7 A16 A18 A27 A29", 1),
        ("A1 A3 A7 A16 A18 A27 A29", 1),
        ("A1 A6 A7 A16 A18 A27 A29", 3),
        ("A1 A6 A7 A18 A27 A29", 3),
        ("A1 A6 A7 A14 A27 A29", 0),
        ("A5 A6 A7 A14 A27 A29", 5),
        ("A5 A6 A7 A14 A25 A27", 0),
        ("A6 A7 A14 A25 A27", 1),
    ];
    follow(text, &turns, Some(1));
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 12),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A27 A28 A29", 9),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A20 A22 A27 A28 A29", 8),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A20 A22 A27 A28 A29", 1),
        ("A0 A2 A3 A7 A8 A10 A12 A20 A22 A27 A28 A29", 9),
        ("A0 A2 A3 A7 A8 A10 A12 A20 A22 A23 A28 A29", 5),
        ("A0 A2 A3 A7 A8 A12 A20 A22 A23 A28 A29", 3),
        ("A0 A2 A3 A8 A12 A20 A22 A23 A28 A29", 1),
        ("A0 A3 A8 A12 A20 A22 A23 A28 A29", 4),
        ("A0 A3 A8 A12 A22 A23 A28 A29", 3),
        ("A0 A3 A8 A22 A23 A28 A29", 6),
        ("A0 A3 A8 A22 A23 A28", 1),
        ("A0 A6 A8 A22 A23 A28", 3),
        ("A0 A6 A8 A16 A23 A28", 1),
        ("A0 A8 A16 A23 A28", 2),
        ("A0 A8 A23 A28", 0),
        ("A8 A23 A28", 1),
        ("A8 A28", 1),
        ("A8 A24 A25", 0),
        ("A4 A5 A13 A14 A24 A25", 2),
        ("A4 A5 A14 A24 A25", 1),
        ("A4 A14 A24 A25", 1),
        ("A4 A11 A24 A25", 0),
        ("A9 A11 A24 A25", 3),
        ("A9 A11 A24", 2),
        ("A9 A11 A19 A21", 1),
        ("A9 A19 A21", 1),
        ("A9 A21", 0),
        ("A21", 0),
        ("A15", 0),
    ];
    follow(text, &turns, Some(2));
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 9),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A20 A22 A26 A27 A28 A29", 14),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A20 A22 A26 A27 A28", 7),
        ("A0 A1 A2 A3 A7 A8 A10 A17 A20 A22 A26 A27 A28", 12),
        ("A0 A1 A2 A3 A7 A8 A10 A17 A20 A22 A26 A27", 0),
        ("A1 A2 A3 A7 A8 A10 A17 A20 A22 A26 A27", 4),
        ("A1 A2 A3 A7 A10 A17 A20 A22 A26 A27", 6),
        ("A1 A2 A3 A7 A10 A17 A22 A26 A27", 1),
        ("A1 A3 A7 A10 A17 A22 A26 A27", 5),
        ("A1 A3 A7 A10 A17 A25 A26 A27", 3),
        ("A1 A3 A7 A14 A16 A17 A25 A26 A27", 8),
        ("A1 A3 A7 A14 A16 A17 A24 A25 A26", 8),
        ("A1 A3 A7 A14 A16 A17 A24 A25", 4),
        ("A1 A3 A7 A14 A17 A24 A25", 6),
        ("A1 A3 A7 A14 A17 A24", 3),
        ("A1 A3 A7 A17 A24", 2),
        ("A1 A3 A17 A24", 2),
        ("A1 A3 A13 A23 A24", 0),
        ("A3 A4 A5 A13 A23 A24", 2),
        ("A3 A4 A13 A23 A24", 3),
        ("A3 A4 A13 A24", 2),
        ("A3 A4 A24", 2),
        ("A3 A4 A19 A21", 0),
        ("A4 A6 A19 A21", 2),
        ("A4 A6 A21", 2),
        ("A4 A6", 0),
        ("A6 A9", 1),
        ("A6", 0),
        ("A11", 0),
        ("A15", 0),
    ];
    follow(text, &turns, Some(2));
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 11),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A26 A27 A28 A29", 14),
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A26 A27 A28", 5),
        ("A0 A1 A2 A3 A7 A10 A12 A17 A18 A20 A26 A27 A28", 9),
        ("A0 A1 A2 A3 A7 A10 A12 A17 A18 A26 A27 A28", 1),
        ("A0 A2 A3 A7 A10 A12 A17 A18 A26 A27 A28", 8),
        ("A0 A2 A3 A7 A10 A12 A17 A18 A27 A28", 4),
        ("A0 A2 A3 A7 A12 A17 A18 A27 A28", 1),
        ("A0 A3 A5 A7 A12 A17 A18 A27 A28", 1),
        ("A0 A5 A7 A12 A17 A18 A27 A28", 6),
        ("A0 A5 A7 A12 A17 A18 A28", 3),
        ("A0 A5 A6 A7 A16 A17 A18 A28", 2),
        ("A0 A5 A7 A16 A17 A18 A28", 3),
        ("A0 A5 A7 A17 A18 A28", 0),
        ("A5 A7 A17 A18 A28", 4),
        ("A5 A7 A17 A18 A25", 3),
        ("A5 A7 A14 A17 A24 A25", 4),
        ("A5 A7 A14 A17 A25", 3),
        ("A5 A7 A14 A23 A25", 1),
        ("A4 A5 A13 A14 A23 A25", 5),
        ("A4 A5 A13 A14 A23", 2),
        ("A4 A5 A14 A23", 3),
        ("A4 A5 A14", 2),
        ("A4 A5 A19 A21", 3),
        ("A4 A5 A19", 1),
        ("A4 A11 A19", 2),
        ("A4 A11", 0),
        ("A9 A11", 1),
        ("A9", 0),
        ("A15", 0),
    ];
    follow(text, &turns, Some(2));
    let turns = [
        ("A0 A1 A2 A3 A7 A8 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 5),
        ("A0 A1 A2 A3 A7 A10 A12 A17 A18 A20 A22 A26 A27 A28 A29", 8),
        ("A0 A1 A2 A3 A7 A10 A12 A17 A20 A22 A26 A27 A28 A29", 6),
        ("A0 A1 A2 A3 A7 A10 A17 A20 A22 A26 A27 A28 A29", 8),
        ("A0 A1 A2 A3 A7 A10 A17 A20 A26 A27 A28 A29", 2),
        ("A0 A1 A3 A7 A10 A17 A20 A26 A27 A28 A29", 8),
        ("A0 A1 A3 A7 A10 A17 A20 A26 A28 A29", 4),
        ("A0 A1 A3 A7 A17 A20 A26 A28 A29", 7),
        ("A0 A1 A3 A7 A17 A20 A26 A29", 4),
        ("A0 A1 A3 A7 A20 A26 A29", 4),
        ("A0 A1 A3 A7 A14 A16 A24 A26 A29", 5),
        ("A0 A1 A3 A7 A14 A24 A26 A29", 2),
        ("A0 A1 A6 A7 A14 A24 A26 A29", 5),
        ("A0 A1 A6 A7 A14 A26 A29", 1),
        ("A0 A5 A6 A7 A14 A26 A29", 4),
        ("A0 A5 A6 A7 A26 A29", 4),
        ("A0 A5 A6 A7 A23 A29", 0),
        ("A5 A6 A7 A23 A29", 1),
        ("A5 A7 A23 A29", 0),
        ("A7 A11 A23 A29", 3),
        ("A7 A11 A23 A25", 3),
        ("A7 A11 A21 A23", 3),
        ("A7 A11 A21", 0),
        ("A4 A11 A13 A21", 3),
        ("A4 A11 A13", 1),
        ("A4 A13", 1),
        ("A4 A19", 0),
        ("A9 A19", 1),
        ("A9", 0),
        ("A15", 0),
    ];
    follow(text, &turns, Some(2));
}
