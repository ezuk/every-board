//! Lines, threats and what is near, on unusual boards and other kinds of sites.
//!
//! Each game adds what it asks about to the scores. The choices and the final scores come from
//! games played in Java.

use super::{Session, scores};

/// What can be seen counts for every site of a line and changes with the site that is looked at.
#[test]
fn seen_sites_of_lines() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 4 pyramidal:True) use:Vertex) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Line 2 throughAny:(sites Occupied by:Mover) isVisible:(is Even (to)))
     (addScore Mover 1))
   (if (is Line 3 throughAny:(sites Occupied by:Mover) isVisible:(is Even (from)))
     (addScore Mover 10))
   (if (is Line 3 isVisible:(is Odd (to))) (addScore Mover 100))
 }))))
 (end (if (is Full) (byScore)))))"#;
    let choices = [
        23, 0, 5, 2, 7, 1, 12, 22, 19, 12, 12, 18, 4, 3, 0, 10, 2, 5, 7, 4, 7, 1, 6, 3, 1, 1, 3, 0,
        1, 0,
    ];
    assert_eq!(scores(game, &choices), [313, 123]);
    let choices = [
        6, 5, 7, 17, 18, 16, 17, 1, 6, 10, 2, 18, 12, 6, 9, 9, 13, 9, 11, 7, 6, 6, 1, 1, 0, 2, 2,
        0, 0, 0,
    ];
    assert_eq!(scores(game, &choices), [161, 272]);
}

/// Java compares the numbers of edges with those of vertices and answers -1 for a larger one.
#[test]
fn longest_line_of_edges() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 3) use:Edge) (piece "Disc" Each) })
 (rules (play (move Add (to Edge (sites Empty Edge))
   (then (addScore Mover (count SizeBiggestLine Edge)))))
 (end (if (no Moves Next) (byScore)))))"#;
    assert_eq!(scores(game, &[6, 2, 3, 8, 6, 0, 5, 4, 2, 1, 0, 0]), [-1, -4]);
    assert_eq!(scores(game, &[10, 7, 9, 0, 2, 1, 3, 2, 0, 2, 1, 0]), [-6, -6]);
}

/// Pieces on vertices, asked for by cell and by vertex.
#[test]
fn threats_on_other_kinds_of_sites() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 3 diagonals:Alternating) use:Vertex)
   (piece "Disc" Each (move Step (to if:(is Enemy (who at:(to))) (apply (remove (to)))))) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Threatened (id "Disc" Mover) Cell (forEach Piece)) (addScore Mover 1))
   (if (is Threatened Cell (forEach Piece)) (addScore Mover 10))
   (if (is Threatened (id "Disc" Mover) Cell at:(last To) (forEach Piece)) (addScore Mover 100))
   (if (is Threatened (id "Disc" Mover) Vertex at:(last To) (forEach Piece))
     (addScore Mover 1000))
   (if (is Threatened (forEach Piece)) (addScore Mover 10000))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[2, 1, 5, 5, 0, 2, 0, 1, 0]), [42204, 44404]);
    assert_eq!(scores(game, &[7, 0, 6, 3, 0, 1, 0, 0, 0]), [33303, 32202]);
}

/// Whose piece is threatened decides who the enemies are.
#[test]
fn threats_to_pieces_of_either_player() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3))
   (piece "Disc" Each (move Step (to if:(is Enemy (who at:(to))) (apply (remove (to)))))) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Threatened (if (is Prev P1) (id "Disc" P2) (id "Disc" P1)) at:(last To)
     (forEach Piece)) (addScore Mover 1))
   (if (is Threatened (if (is Prev Next) (id "Disc" Next) (id "Disc" Mover)) at:(last To)
     (forEach Piece)) (addScore Mover 10))
   (if (is Threatened (what at:(last To)) at:(last To) (forEach Piece)) (addScore Mover 100))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[2, 1, 5, 5, 0, 2, 0, 1, 0]), [320, 410]);
    assert_eq!(scores(game, &[3, 5, 0, 5, 1, 3, 2, 0, 0]), [230, 310]);
}

/// Which edges cross the last one.
#[test]
fn crossing_edges() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (complete (square 2)) use:Edge) (piece "Disc" Each) })
 (rules (play (move Add (to Edge (sites Empty Edge)) (then
   (forEach Site (sites Board Edge)
     (if (is Crossing (site) (last To)) (addScore Mover (+ 1 (site))))))))
 (end (if (no Moves Next) (byScore)))))"#;
    assert_eq!(scores(game, &[5, 1, 1, 2, 1, 0]), [7, 0]);
    assert_eq!(scores(game, &[4, 4, 1, 0, 0, 0]), [4, 3]);
}

/// The kind of site is accepted and changes nothing.
#[test]
fn pieces_within_a_region_of_another_kind() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 2) use:Vertex) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Within (id "Disc" Mover) Vertex at:0) (addScore Mover 1))
   (if (is Within (id "Disc" Mover) Cell in:(sites Side N)) (addScore Mover 10))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[1, 0, 1, 0]), [10, 12]);
    assert_eq!(scores(game, &[2, 1, 1, 0]), [20, 1]);
}

/// The type of gravity can be written out.
#[test]
fn gravity_with_its_type() {
    let game = r#"(game "Test" (players 2) (equipment {
   (board (square 3 pyramidal:True) use:Vertex) (piece "Disc" Each) })
 (rules (meta (gravity PyramidalDrop))
   (start { (place "Disc1" {0 1 3 4}) (place "Disc2" 9) })
   (play (move Remove (sites Occupied by:All) (then (addScore Mover (who at:9)))))
   (end (if (no Pieces All) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 1, 0, 1, 0]), [2, 0]);
}

/// The piece that falls is part of the moves, and these are equal if they are worked out twice.
#[test]
fn a_piece_falls_the_same_way_the_second_time() {
    let mut session = Session::of(
        r#"(game "Test" (players 2) (equipment {
   (board (square 3 pyramidal:True) use:Vertex) (piece "Disc" Each) })
 (rules (meta (gravity)) (start { (place "Disc1" {0 1 3 4}) (place "Disc2" 9) })
   (play (move Remove (sites Occupied by:All))) (end (if (no Pieces All) (result Mover Win)))))"#,
    );
    let before = session.trial.clone();
    session.play(0);
    let once = std::mem::replace(&mut session.trial, before);
    session.play(0);
    assert_eq!(once.play(), session.trial.play());
    assert_eq!(once.legal(), session.trial.legal());
}

/// Java takes sites to start a pattern from, and starts at the last one all the same.
#[test]
fn pattern_from_a_region() {
    let game = r#"(game "Test" (players 2) (equipment { (board (square 3)) (piece "Disc" Each) })
 (rules (play (move Add (to (sites Empty)) (then (and {
   (if (is Pattern {F} froms:(sites Board)) (addScore Mover 1))
   (if (is Pattern {F R F}) (addScore Mover 10))
 }))))
 (end (if (is Full) (byScore)))))"#;
    assert_eq!(scores(game, &[3, 5, 0, 5, 1, 3, 2, 0, 0]), [13, 1]);
    assert_eq!(scores(game, &[7, 0, 6, 3, 0, 1, 0, 0, 0]), [3, 2]);
}
