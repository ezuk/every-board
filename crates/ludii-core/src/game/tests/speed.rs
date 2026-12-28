//! Rules that take a shorter way to their answer, which has to be the same answer.

use super::{First, Session};

/// Player one has a ball that steps, player two a disc with the given moves. A player may not end
/// a turn with their piece where the other can take it.
fn line(start: &str, disc: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 1 7))
           (piece \"Ball\" P1 (move Step Orthogonal (to if:(not (is Friend (who at:(to))))
             (apply (remove (to))))))
           (piece \"Disc\" P2 {disc})}})
         (rules (start {{{start}}})
           (play (do (forEach Piece) ifAfterwards:(not (is Threatened
             (id \"Ball\" P1)))))
           (end (if (>= (count Moves) 6) (result Mover Draw)))))"
    ))
}

#[test]
fn a_step_threatens_only_the_sites_it_reaches() {
    let step =
        "(move Step Orthogonal (to if:(not (is Friend (who at:(to)))) (apply (remove (to)))))";
    let game = line("(place \"Ball1\" 2) (place \"Disc2\" 4)", step);
    assert_eq!(game.targets(), [1]);
}

#[test]
fn a_slide_threatens_along_its_whole_line() {
    let slide = "(move Slide (to if:(is Enemy (who at:(to))) (apply (remove (to)))))";
    let game = line("(place \"Ball1\" 2) (place \"Disc2\" 6)", slide);
    // Nothing is left but to pass.
    assert_eq!(game.targets(), [-1]);
}

#[test]
fn a_hop_threatens_only_where_it_lands() {
    let hop = "(move Hop Orthogonal (between if:(is Enemy (who at:(between)))
        (apply (remove (between)))) (to if:(is Empty (to))))";
    let game = line("(place \"Ball1\" 2) (place \"Disc2\" 4)", hop);
    // Jumping over the ball at 3 does not count, as in Java, which looks at where moves end.
    assert_eq!(game.targets(), [3, 1]);
}

#[test]
fn the_empty_sites_are_those_without_a_piece() {
    let game = Session::new(
        70,
        "(start {(place \"Ball1\" 0) (place \"Ball2\" 69)})
         (play (move Add (to (sites Empty)))) (end (if (no Moves Next) (result Mover Win)))",
    );
    assert_eq!(game.targets(), (1..69).collect::<Vec<_>>());
}

#[test]
fn walks_only_go_over_the_board() {
    let game = Session::new(
        3,
        "(play (move Add (to (sites {(handSite Mover) 1})) (then (forEach Site (sites (last To) {{}})
           (moveAgain))))) (end (if (no Moves Next) (result Mover Win)))",
    );
    let changes = |choice: usize| {
        let mut trial = game.trial.clone();
        let made = game.game.apply(&mut trial, choice, &mut First, &game.budget);
        made.expect("a legal move").actions.len()
    };
    assert_eq!(game.targets(), [1, 3]);
    assert_eq!((changes(0), changes(1)), (2, 1));
}

#[test]
fn every_turn_has_room_for_as_many_moves() {
    let game = Session::new(
        700,
        "(play (move Add (to (sites Empty)))) (end (if (no Moves Next) (result Mover Win)))",
    );
    // One budget serves all of these turns, which make more moves than there is room for in one.
    for _ in 0..3_100 {
        let mut trial = game.trial.clone();
        game.game.apply(&mut trial, 0, &mut First, &game.budget).expect("a legal move");
    }
    for _ in 0..3_100 {
        game.game.start(&mut First, &game.budget).expect("a start");
    }
}
