//! Slides, shots, leaps and walks. The expected moves were taken from Java.

use super::*;
use crate::play::notation::write_move;

/// Starts a game for two. Player one has balls, and player two has discs that face south.
fn start(board: &str, start: &str, play: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board {board}) (piece \"Ball\" P1) (piece \"Disc\" P2 S)}})
         (rules (start {{{start}}}) (play {play})
         (end (if (>= (count Moves) 4) (result Mover Win)))))"
    ))
}

/// The changes that each legal move makes, as Java writes them.
fn actions(session: &Session) -> Vec<String> {
    let changes = |line: String| {
        let (_, changes) = line.split_once("actions=").expect("actions");
        changes.strip_suffix(']').expect("a closing bracket").to_owned()
    };
    session.trial.legal().iter().map(write_move).map(changes).collect()
}

fn slid(from: i32, to: i32) -> String {
    format!("[Move:typeFrom=Cell,from={from},typeTo=Cell,to={to},decision=true]")
}

fn removed(site: i32) -> String {
    format!("[Remove:type=Cell,to={site}]")
}

#[test]
fn a_slide_can_end_on_the_piece_that_stops_it() {
    let mut game = start(
        "(rectangle 1 7)",
        "(place \"Ball1\" 0) (place \"Disc2\" 4)",
        "(move Slide (from (if (is Mover P1) 0 4))
         (to if:(is Enemy (who at:(to))) (apply (remove (to)))))",
    );
    let capture = format!("{},{}", removed(4), slid(0, 4));
    assert_eq!(actions(&game), [slid(0, 1), slid(0, 2), slid(0, 3), capture]);
    game.play(1);
    let capture = format!("{},{}", removed(2), slid(4, 2));
    assert_eq!(actions(&game), [slid(4, 5), slid(4, 6), slid(4, 3), capture]);
}

#[test]
fn a_slide_captures_what_it_passes_over() {
    let game = start(
        "(rectangle 1 7)",
        "(place \"Ball1\" 0) (place \"Disc2\" {2 3})",
        "(move Slide (from (if (is Mover P1) 0 3))
         (between if:(or (is Empty (between)) (is Enemy (who at:(between))))
         (apply if:(is Enemy (who at:(between))) (remove (between)))))",
    );
    let past = |to| format!("{},{},{}", removed(3), removed(2), slid(0, to));
    let first = format!("{},{}", removed(2), slid(0, 3));
    assert_eq!(actions(&game), [slid(0, 1), slid(0, 2), first, past(4), past(5), past(6)]);
}

#[test]
fn a_slide_of_limited_length_leaves_a_trail() {
    let game = start(
        "(rectangle 1 7)",
        "(place \"Ball1\" 0) (place \"Disc2\" 6)",
        "(move Slide (from (if (is Mover P1) 0 6)) (between (range 2 3) trail:(mover)))",
    );
    let left = |site| format!("[Add:type=Cell,to={site},what=1]");
    let two = format!("{},{},{}", slid(0, 2), left(0), left(1));
    let three = format!("{},{},{},{}", slid(0, 3), left(0), left(1), left(2));
    assert_eq!(actions(&game), [two, three]);
}

#[test]
fn a_shot_reaches_every_empty_site_in_line() {
    let game = start(
        "(rectangle 1 7)",
        "(place \"Ball1\" 2) (place \"Disc2\" 5)",
        "(move Shoot (piece (mover)) (from (if (is Mover P1) 2 5)))",
    );
    assert_eq!(game.targets(), [3, 4, 1, 0]);
}

#[test]
fn a_track_can_be_slid_along() {
    // Java pays no attention to a direction beside a track.
    let mut game = start(
        "(square 3) {(track \"Ring\" {0 1 2 5 8 7 6 3} loop:True)} use:Cell",
        "(place \"Ball1\" 0) (place \"Disc2\" 8)",
        "(move Slide (from (if (is Mover P1) 0 8)) \"Ring\" Orthogonal
         (to if:(is Enemy (who at:(to))) (apply (remove (to)))))",
    );
    assert_eq!(game.targets(), [1, 2, 5, 8]);
    // Outside (forEach Piece ...), Java leaves these moves without a mover.
    assert!(game.trial.legal().iter().all(|m| m.mover == 0));
    game.play(1);
    assert_eq!(game.targets(), [7, 6, 3, 0, 1, 2]);
}

/// A leap like a knight's, from where each player's one piece starts.
fn knight(forward: &str, to: &str) -> Session {
    let play = format!(
        "(move Leap (from (if (is Mover P1) 12 19)) {{{{F F R F}} {{F F L F}}}} {forward}
         (to if:{to}))"
    );
    start("(square 5)", "(place \"Ball1\" 12) (place \"Disc2\" 19)", &play)
}

#[test]
fn a_leap_goes_to_the_ends_of_all_turns_of_its_walks() {
    let mut game = knight("", "(not (is Friend (who at:(to))))");
    assert_eq!(game.targets(), [1, 3, 5, 9, 15, 19, 21, 23]);
    game.play(0);
    assert_eq!(game.targets(), [8, 12, 22]);
}

#[test]
fn a_forward_leap_follows_the_way_the_piece_faces() {
    // The ball faces no way of its own, so it goes every way. The disc faces south.
    let mut game = knight("forward:True", "(is Empty (to))");
    assert_eq!(game.targets(), [1, 3, 5, 9, 15, 21, 23]);
    game.play(0);
    assert_eq!(game.targets(), [8, 12]);
}

#[test]
fn walks_can_start_in_the_first_direction_only() {
    let game = start(
        "(square 5)",
        "(place \"Ball1\" 12) (place \"Disc2\" 0)",
        "(move Add (to (sites 12 {{F F} {R F}} rotations:False)))",
    );
    assert_eq!(game.targets(), [13, 22]);
}

#[test]
fn a_step_from_an_empty_site_looks_around_too() {
    let around = "(forEach Direction (from (to)) Orthogonal
                    (to if:True (apply (add (piece \"Ball1\") (to (to))))))";
    let play = format!("(move Step (from 1) E (to if:True (apply {around})))");
    let game = start("(rectangle 1 5)", "(place \"Ball1\" 0)", &play);
    let added = |site| format!("[Add:type=Cell,to={site},what=1]");
    assert_eq!(actions(&game), [[added(3), added(1), slid(1, 2)].join(",")]);
}

#[test]
fn java_forgets_what_some_arguments_need() {
    let needs_states = |play: &str| {
        let game = start("(square 3)", "(place \"Ball1\" 0) (place \"Disc2\" 8)", play);
        game.game.layout.features().flags.local_state
    };
    let slide = |range: &str| format!("(move Slide (from 0) (between (range {range})))");
    assert!(!needs_states(&slide("(+ 1 (state at:0)) 2")));
    assert!(needs_states(&slide("1 (+ 2 (state at:0))")));
    let shoot =
        |piece: &str, only: &str| format!("(move Shoot (piece {piece}) (from 0) (to if:{only}))");
    assert!(!needs_states(&shoot("(+ 1 (state at:0))", "True")));
    assert!(needs_states(&shoot("1", "(= 0 (state at:0))")));
}
