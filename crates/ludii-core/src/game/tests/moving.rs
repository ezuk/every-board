//! Small games of steps, slides and leaps: which moves are listed, what trying them changes for good
//! and what lasts from one turn to the next. The expected answers were taken from Java.

use super::*;

/// A game for two on a row of five cells. Balls belong to player one, and discs to player two.
fn row(meta: &str, start: &str, play: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 1 5)) (hand Each) (piece \"Ball\" P1)
           (piece \"Disc\" P2 S) (piece \"Rock\" Neutral)}})
         (rules (meta {{(passEnd NoEnd) {meta}}}) (start {{{start}}}) (play {play})
           (end (if (>= (count Moves) 9) (result Mover Win)))))"
    ))
}

const TWO: &str = "(place \"Ball1\" 0) (place \"Disc2\" 4)";
const ANYWHERE: &str = "(move (from (sites Occupied by:Mover)) (to (sites Empty)))";
/// The same, up to what follows from it.
const ANYWHERE_THEN: &str = "(move (from (sites Occupied by:Mover)) (to (sites Empty)) (then";

/// Where each legal move goes from and to.
fn moves(session: &Session) -> Vec<(i32, i32)> {
    session.trial.legal().iter().map(|m| (m.from, m.to)).collect()
}

/// The numbers that a game has remembered after each of these choices.
fn remembered(session: &mut Session, choices: &[usize]) -> Vec<Vec<i32>> {
    let after = choices.iter().map(|&choice| {
        let play = session.play(choice).trial.play();
        play.state.memory.values().to_vec()
    });
    after.collect()
}

#[test]
fn variables_last_from_turn_to_turn() {
    let note = "(then (set Var \"y\" (+ (* 100 (from)) (to))))";
    let back = "(move Leap (from (last From) if:(is Empty (from))) {{F}} (to if:True))";
    let mut game = row("", TWO, &format!("(or {back} {ANYWHERE} {note})"));
    let written = |game: &Session| game.trial.play().state.memory.named_value("y");
    // The rule for the pieces leaves its last place behind, even where the leap comes after it.
    for choice in [2, 1, 1, 0] {
        game.play(choice);
        assert_eq!(written(&game), 399);
    }
}

#[test]
fn values_of_tried_moves_change_the_order_of_what_is_remembered() {
    let play = |then: &str| {
        let own = "(from (sites Occupied by:Mover)) (to (sites Empty))";
        format!("(move {own} (then (and {{(remember Value (last To)) {then}}})))")
    };
    let mut game = row("(no Repeat)", TWO, &play("(remember Value 7)"));
    let lists = remembered(&mut game, &[2, 0, 0, 2]);
    let expected: [&[i32]; 4] =
        [&[3, 7], &[3, 0, 7, 7], &[0, 1, 7, 3, 7, 7], &[1, 4, 7, 0, 7, 3, 7, 7]];
    assert_eq!(lists, expected);

    let mut game = row("(no Repeat)", TWO, &play("(forget Value 3)"));
    assert_eq!(game.trial.play().state.memory.values(), [3]);
    let lists = remembered(&mut game, &[2, 0, 0, 2]);
    assert_eq!(lists, [&[3][..], &[3, 0], &[3, 0, 1], &[3, 1, 4, 0]]);
}

#[test]
fn a_tried_trigger_is_forgotten() {
    let bell = "(then (if (is Even (last To)) (trigger \"Bell\" Mover)))";
    let own = "(from (sites Occupied by:Mover)) (to (sites Empty))";
    let mut game = row("(no Repeat)", TWO, &format!("(or (move {own} {bell}) (move Pass))"));
    let rung = |game: &Session| game.trial.play().state.players.is_triggered(1);
    game.play(1);
    assert!(rung(&game));
    // Player one could ring it again, and that takes it away.
    game.play(1);
    assert!(!rung(&game));
}

#[test]
fn a_tried_piece_leaves_an_empty_site_without_a_rotation() {
    let turned = format!("{ANYWHERE_THEN} (set Rotation (to (last From)) 1)))");
    let play = format!("(or {turned} (move Add (piece \"Rock0\") (to (sites Empty))))");
    let mut game = row("(no Repeat)", TWO, &play);
    // The disc turns site 4 as it leaves, and then player one could add a rock there.
    game.play(5).play(1);
    assert_eq!(moves(&game), [(0, 1), (0, 4), (1, 1), (4, 4)]);
    assert_eq!(game.trial.play().state.rotation(SiteType::Cell, 4), 0);
}

#[test]
fn a_tried_copy_leaves_marks_for_the_next_piece() {
    let stack = "(place Stack items:{\"Ball1\" \"Ball1\"} 0 state:2 rotation:3 value:1)";
    let play = format!("(or (move (from 0) (to (sites Empty)) copy:True) {ANYWHERE})");
    let mut game = row("(no Repeat)", &format!("{stack} (place \"Disc2\" 4)"), &play);
    game.play(5);
    let state = &game.trial.play().state;
    let cell = SiteType::Cell;
    let marks =
        |site| [state.state(cell, site), state.rotation(cell, site), state.value(cell, site)];
    assert_eq!(marks(3), [2, 3, 1]);
    assert_eq!(marks(0), [0, 0, 0]);
}

#[test]
fn a_tried_move_knows_the_level_of_a_joined_piece() {
    let stacks = "(place Stack items:{\"Ball1\" \"Ball1\"} 0)
                  (place Stack items:{\"Disc2\" \"Disc2\"} 2)";
    let shoot = "(move Shoot (piece \"Rock0\") (from 1) E (to if:True))";
    let game = row("(no Repeat)", stacks, &format!("(append (or {shoot} (move Pass)))"));
    assert_eq!(game.trial.legal()[0].chosen_levels(), (2, 2));
}

#[test]
fn the_start_counts_as_a_position_but_not_as_a_situation() {
    let start = "(place \"Ball1\" 1) (place \"Disc2\" 4)";
    let play = "(or (move Select (from (sites Occupied by:Mover))) (move Pass))";
    let count = |kind: &str| moves(&row(&format!("(no Repeat {kind})"), start, play)).len();
    assert_eq!(["Positional", "PositionalInTurn"].map(count), [1, 1]);
    assert_eq!(["Situational", "SituationalInTurn"].map(count), [2, 2]);
}

#[test]
fn only_the_first_part_that_does_something_is_chosen() {
    let decisions = |play: &str| -> Vec<bool> {
        let game = row("", TWO, play);
        game.trial.legal()[0].actions.iter().map(|action| action.decision).collect()
    };
    let add = "(move Add (piece (mover)) (to (sites Empty)))";
    let both = format!("(append (or (move Select (from (sites Occupied by:Mover))) {add}))");
    assert_eq!(decisions(&both), [true, false, false, false]);
}

#[test]
fn levels_of_a_hand_are_looked_at_too() {
    let each = |order: &str| {
        format!("(forEach Level (handSite P1) {order} (move Add (piece \"Rock0\") (to (level))))")
    };
    let hand = "(place Stack \"Ball1\" (handSite P1) count:2) (place Stack items:{\"Ball1\"} 0)";
    let game = row("", hand, &format!("(or {} {})", each(""), each("FromTop")));
    assert_eq!(game.targets(), [1, 0, 1, 0]);
}

#[test]
fn nothing_leaps_from_a_hand() {
    let leap = |from: &str| format!("(move Leap (from {from}) {{{{F}}}} (to if:True))");
    let play = format!("(or {} {})", leap("(handSite Mover)"), leap("(if (is Mover P1) 0 4)"));
    let game = row("", &format!("{TWO} (place \"Ball1\" (handSite P1))"), &play);
    assert_eq!(moves(&game), [(0, 1)]);
}

#[test]
fn a_slide_can_take_one_level_of_a_stack() {
    let start = "(place Stack items:{\"Ball1\" \"Disc2\" \"Ball1\"} 0) (place \"Disc2\" 4)";
    let mut game = row("", start, "(move Slide (from 0 level:1) E)");
    assert_eq!(moves(&game), [(0, 1), (0, 2), (0, 3)]);
    game.play(1);
    let state = &game.trial.play().state;
    assert_eq!([0, 2].map(|site| state.stack_size(SiteType::Cell, site)), [2, 1]);
    assert_eq!(state.what(SiteType::Cell, 2), 2);
}

#[test]
fn the_longest_turn_can_be_the_most_valuable_one() {
    let step = "(move Step (to if:(!= (to) (from)) (apply (remove (to))))
                (then (if (< (count MovesThisTurn) 2) (moveAgain))))";
    let game = Session::of(&format!(
        "(game \"Test\" (players 2)
         (equipment {{(board (rectangle 1 7)) (piece \"Ball\" P1 {step}) (piece \"Disc\" P2)
           (piece \"Rock\" Neutral)}})
         (rules (start {{(place \"Ball1\" 3) (place \"Disc2\" {{2 4 5}} value:1)
             (place \"Disc2\" 0 value:9) (place \"Rock0\" 1 value:3)}})
           (play (max Moves withValue:True (forEach Piece)))
           (end (if (>= (count Moves) 9) (result Mover Win)))))"
    ));
    assert_eq!(moves(&game), [(3, 2)]);
}

#[test]
fn tracks_are_found_by_name_and_owner() {
    let board = "(board (rectangle 1 5) {(track \"Way\" {0 1 2 3 4}) (track \"Way1\" {4 3 2} P1)
                 (track \"WayBack\" {1 2 3} P2)})";
    let first = |track: &str| {
        Session::of(&format!(
            "(game \"Test\" (players 2) (equipment {{{board} (piece \"Ball\" Each)}})
             (rules (start {{(place \"Ball1\" 0)}})
               (play (firstMoveOnTrack {track} (move Select (from (site)))))
               (end (if (>= (count Moves) 9) (result Mover Win)))))"
        ))
        .targets()
    };
    let tracks = ["", "\"Way\"", "\"Way\" P1", "\"Way\" P2", "\"Way\" Neutral"];
    assert_eq!(tracks.map(first), [[0], [0], [4], [1], [0]]);
}
