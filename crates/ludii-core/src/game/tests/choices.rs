//! Rules that only options and rulesets use. The expected values are what Java gives.

use super::{First, Session};
use crate::chance::Chance;

/// A game for two on a square of 3 by 3 with these rules.
fn square(equipment: &str, rules: &str) -> Session {
    Session::of(&format!(
        "(game \"Test\" (players 2)
           (equipment {{{equipment} (piece \"Ball\" P1) (piece \"Disc\" P2)}})
           (rules {rules}))"
    ))
}

#[test]
fn only_moves_that_win_or_stop_a_win_are_offered_first() {
    let rules = "(play (priority {
                   (move Add (to (union (sites Winning Mover (add (to (sites Empty))))
                                        (sites Winning Next (add (to (sites Empty)))))))
                   (move Add (to (sites Empty)))}))
                 (end (if (is Line 3) (result Mover Win)))";
    let mut game = square("(board (square 3))", rules);
    game.play(3).play(5).play(0).play(5);
    assert_eq!(game.targets(), [7]);
    game.play(0).play(3);
    assert_eq!(game.targets(), [2]);
}

#[test]
fn whoever_is_out_is_passed_over_when_looking_for_wins_of_others() {
    let mut game = Session::of(
        "(game \"Test\" (players 4)
           (equipment {(board (square 5)) (piece \"Ball\" Each)})
           (rules
             (play (or
               (move Add (to (sites Winning P4 (add
                 (to (sites Around (sites Occupied by:Prev) if:(is Empty (to))))))))
               (move Add (to (sites Empty)))))
             (end (if (is Line 3) (result Mover Win)))))",
    );
    for site in [10, 7, 22, 0, 14, 13, 23, 1, 11, 20, 24, 4] {
        let choice = game.targets().iter().rposition(|&to| to == site);
        game.play(choice.expect("an empty site"));
    }
    // Player 3 has won, so player 2 comes before player 4 now.
    assert_eq!(game.mover(), 1);
    assert_eq!(game.targets()[..2], [2, 2]);
}

/// Counts how often the game itself draws a number.
struct Counted(u32);

impl Chance for Counted {
    fn below(&mut self, _: u32) -> u32 {
        self.0 += 1;
        0
    }

    fn unit(&mut self) -> f64 {
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Self(0))
    }
}

#[test]
fn looking_for_wins_of_others_uses_up_no_random_numbers() {
    for (player, draws) in [("Mover", 1), ("Next", 0)] {
        let wins = format!("(sites Winning {player} (add (to (sites Random))))");
        let rules =
            format!("(play (move Add (to {wins}))) (end (if (is Full) (result Mover Win)))");
        let game = square("(board (square 3))", &rules);
        let mut chance = Counted(0);
        let play = game.trial.play().clone();
        game.game.resume(play, &mut chance, &game.budget).expect("legal moves");
        assert_eq!(chance.0, draws, "{player}");
    }
}

#[test]
fn an_endless_search_for_wins_is_an_error() {
    let rules = "(play (move Add (to (sites Empty))))
                 (end (if (= 0 (count Sites in:(sites Winning Next (add (to (sites Board))))))
                   (result Mover Draw)))";
    let mut game = square("(board (square 3))", rules);
    let made = game.game.apply(&mut game.trial, 0, &mut First, &game.budget);
    let problem = made.expect_err("no end to the search").to_string();
    assert!(problem.contains("winning moves again and again"), "{problem}");
}

#[test]
fn counting_sites_at_a_number_takes_it_for_a_container() {
    let rules = "(play (move Add (to (sites {(count Sites at:0) (count Sites at:1)}))))
                 (end (if (is Full) (result Mover Win)))";
    let game = square("(board (square 3)) (hand Each size:2)", rules);
    assert_eq!(game.targets(), [2, 9]);
}

#[test]
fn a_rule_can_apply_to_each_site_that_passes_its_test() {
    let rules = "(play (move Add (to (sites Empty))
                   (then (forEach Site (sites Around (last To) Orthogonal)
                     (apply if:(is Next (who at:(site))) (remove (site)))))))
                 (end (if (is Full) (result Mover Win)))";
    let mut game = square("(board (square 3))", rules);
    game.play(0).play(0);
    assert_eq!(game.board(), [0, 2, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn a_game_can_end_for_each_track() {
    let tracks = "(board (square 3)
                    {(track \"A\" {0 1 2}) (track \"B\" {3 4 5}) (track \"C\" {6 7 8})})";
    let rules = "(play (move Add (to (sites Empty))))
                 (end (forEach Track if:(< 1 (count Pieces Mover in:(sites Track)))
                   (result Mover Loss)))";
    let mut game = square(tracks, rules);
    game.play(3).play(5).play(0).play(5);
    let standing = &game.trial.play().standing;
    assert!(game.trial.is_over());
    assert_eq!(standing.winners, [1]);
}

#[test]
fn a_role_names_the_hand_to_look_in() {
    let rules = "(start {(place \"Ball1\" (handSite P1) count:3)
                        (place \"Disc2\" (handSite P2) count:3)})
                 (play (forEach Site (sites Occupied by:Mover container:\"Hand\")
                   (move (from (site)) (to (sites Empty)))))
                 (end (if (no Moves Next) (result Mover Win)))";
    let mut game = square("(board (square 3)) (hand Each)", rules);
    let from = |game: &Session| game.trial.legal()[0].from;
    assert_eq!(from(&game), 9);
    game.play(3);
    assert_eq!(from(&game), 10);
}

#[test]
fn a_list_of_coordinates_counts_as_one_place_of_the_setup() {
    let limit = |start: &str| {
        let rules = format!(
            "(start {{{start}}}) (play (move Add (to (sites Empty))))
                             (end (if (is Full) (result Mover Draw)))"
        );
        let game = square("(board (square 3))", &rules);
        game.trial.play().state.layout().features().max_count
    };
    assert_eq!(limit("(place \"Ball1\" (sites Board)) (place \"Disc2\" {\"A1\" \"B2\"})"), 10);
    assert_eq!(limit("(place \"Ball1\" (sites Board)) (place \"Disc2\" {0 4})"), 11);
}

#[test]
fn nobody_starts_in_the_first_phase() {
    let rules = "phases:{
                   (phase \"Own\" P1 (play (move Add (to (sites Empty)))))
                   (phase \"Shared\" (play (move Add (to (sites Empty)))))}
                 (end (if (is Full) (result Mover Draw)))";
    let game = square("(board (square 3))", rules);
    let players = &game.trial.play().state.players;
    assert_eq!([players.phase(0), players.phase(1), players.phase(2)], [0, 0, 1]);
}
