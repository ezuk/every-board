//! Stack heights, hands, values off the board and proposals. The expected results follow Java.

use super::*;
use crate::budget::{CancelFlag, Stop};
use crate::play::notation::write_move;

/// Makes the move with this number and returns how it is written.
fn written(game: &mut Session, choice: usize) -> String {
    let made = game.game.apply(&mut game.trial, choice, &mut First, &game.budget);
    write_move(&made.expect("a legal move"))
}

#[test]
fn a_board_with_large_stacks_has_no_limit_of_31() {
    for (large, height) in [("", 31), ("largeStack:True", 40)] {
        let game = Session::of(&format!(
            "(game \"Test\" (players 2) (equipment {{(board (square 3) {large})
             (piece \"Ball\" P1)}}) (rules (start (place Stack \"Ball1\" 0 count:40))
             (play (move Add (to (sites Empty)))) (end (if (no Moves Next) (result Mover Win)))))"
        ));
        assert_eq!(game.trial.play().state.stack_size(SiteType::Cell, 0), height);
    }
}

#[test]
fn a_huge_stack_stops_with_the_budget() {
    let text = "(game \"Test\" (players 2) (equipment {(board (square 3) largeStack:True)
        (piece \"Ball\" P1)}) (rules (start (place Stack \"Ball1\" 0 count:2000000000))
        (play (move Add (to (sites Empty)))) (end (if (no Moves Next) (result Mover Win)))))";
    let unlimited = Budget::unlimited();
    let call = match_game(text, &unlimited).expect("a game that matches");
    let equipment = Equipment::build(&call, &unlimited).expect("equipment").into();
    let game = Game::compile(&call, equipment, &|_| None, &mut First, &unlimited);
    let budget = Budget::new(100_000, CancelFlag::new());
    let trial = game.expect("a game that compiles").start(&mut First, &budget);
    assert!(trial.is_err());
    assert_eq!(budget.stopped(), Some(Stop::OutOfBudget));
}

#[test]
fn the_sites_of_nobodys_hand_are_none() {
    let game = Session::new(
        3,
        "(start (place \"Ball\" \"Hand\"))
         (play (move (from (sites Hand)) (to (sites Empty))))
         (end (if (no Moves Next) (result Mover Win)))",
    );
    assert_eq!(game.targets(), [-1], "only the forced pass is left");
}

#[test]
fn a_value_can_be_set_on_no_site_but_a_state_cannot() {
    let mut game = Session::new(
        2,
        "(play (move Add (to (sites Empty))
         (then (and (set Value at:(- 0 1) 0) (set State at:(- 0 1) 0)))))
         (end (if (no Moves Next) (result Mover Win)))",
    );
    let written = written(&mut game, 0);
    assert!(written.contains("[SetValue:type=Cell,to=-1,value=0]"), "{written}");
    assert!(!written.contains("SetState"), "{written}");
}

#[test]
fn values_and_states_off_the_board_do_nothing() {
    for site in [-7, 8, i32::MAX] {
        let mut game = Session::new(
            2,
            &format!(
                "(play (move Add (to (sites Empty))
                 (then (and (set Value at:(+ 0 {site}) 0) (set State at:(+ 0 {site}) 0)))))
                 (end (if (no Moves Next) (result Mover Win)))"
            ),
        );
        let written = written(&mut game, 0);
        assert!(written.contains(&format!("[SetValue:type=Cell,to={site},value=0]")), "{written}");
        assert!(!written.contains("SetState"), "{written}");
        assert_eq!(game.board(), [1, 0]);
    }
}

#[test]
fn a_hand_takes_a_value_under_the_kind_of_site_of_the_board() {
    // Java's stacks only listen to cells.
    for (stack, value) in [("", 3), ("stack:True", 0)] {
        let mut game = Session::of(&format!(
            "(game \"Test\" (players 2) (equipment {{(board (square 3) use:Vertex) (hand P1)
             (piece \"Ball\" P1)}}) (rules (start (place \"Ball1\" 9))
             (play (move Add (to (sites Empty)) {stack}
             (then (and (set Value at:9 3) (set State at:9 2)))))
             (end (if (no Moves Next) (result Mover Win)))))"
        ));
        let written = written(&mut game, 0);
        assert!(written.contains("[SetValue:type=Vertex,to=9,value=3]"), "{written}");
        assert!(written.contains("[SetState:type=Cell,to=9,state=2]"), "{written}");
        let hand = game.trial.play().state.container(1).expect("a hand");
        let found = (hand.value(SiteType::Cell, 9), hand.state(SiteType::Cell, 9));
        assert_eq!(found, (value, 2), "{stack}");
    }
}

#[test]
fn owners_are_read_at_a_level_only_if_a_rule_needs_stacks() {
    for (stack, bottom) in [("", 2), ("stack:True", 1)] {
        let mut game = Session::of(&format!(
            "(game \"Test\" (players 2) (equipment {{(board (square 2) largeStack:True)
             (piece \"Ball\" Each)}}) (rules (start {{(place \"Ball1\" 0) (place \"Ball2\" 1)}})
             (play (move (from (sites Occupied by:Next)) (to (sites Occupied by:Mover)) {stack}
             (then (set Pending (who at:(last To) level:0)))))
             (end (if (is Full) (result Mover Win)))))"
        ));
        let written = written(&mut game, 0);
        let pending = format!("[SetPending:value={bottom}]");
        assert!(written.contains(&pending), "{pending} is not in {written}");
    }
}

#[test]
fn the_moves_that_phases_share_come_after_their_own() {
    let game = Session::new(
        3,
        "(play (move Add (to (sites Empty))))
         phases:{(phase \"Only\" (play (move Select (from (sites Board)))))}
         (end (if (no Moves Next) (result Mover Win)))",
    );
    let adds = game.trial.legal().iter().map(|m| matches!(m.actions[0].effect, Effect::Add { .. }));
    assert_eq!(adds.collect::<Vec<_>>(), [false, false, false, true, true, true]);
}

#[test]
fn proposals_are_numbered_in_the_order_in_which_java_meets_them() {
    let mut game = Session::new(
        2,
        "(play (move Propose \"Fourth\"))
         phases:{(phase \"Offer\" (play (move Propose \"Third\" (then (propose \"Second\"))))
         (nextPhase (is Proposed \"Fifth\") \"Offer\"))}
         (end (if (is Decided \"First\") (result Mover Win)))",
    );
    let written = [0, 1].map(|choice| written(&mut game, choice)).concat();
    for (number, text) in ["Second", "Third", "Fourth"].iter().enumerate() {
        let proposal = format!("proposition={text},propositionInt={}", number + 1);
        assert!(written.contains(&proposal), "{proposal} is not in {written}");
    }
}

#[test]
fn proposals_are_numbered_from_the_moves_before_the_next_phase() {
    let mut game = Session::new(
        2,
        "phases:{(phase \"Offer\" (play (or (move Propose \"Take\") (move Propose \"Swap\")))
         (nextPhase (or (is Proposed \"Swap\") (is Proposed \"Take\")) \"Offer\"))}
         (end (if (no Moves Next) (result Mover Win)))",
    );
    let written = written(&mut game, 0);
    assert!(written.contains("proposition=Take,propositionInt=0"), "{written}");
}
