use std::sync::Arc;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::error::ErrorKind;
use ludii_core::site::SiteType;
use ludii_core::text::{Library, Selection, Source};

use super::*;
use crate::chance::Dice;
use crate::load::{Origin, Reading, load};
use crate::pack::File;
use crate::session::{Act, Card, Session};

const ROWS: &str = r#"(game "Rows" (players 2)
    (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules (play (move Add (to (sites Empty))))
        (end {(if (is Line 3) (result Mover Win)) (if (is Full) (result Mover Draw))})))
(metadata (info {(description "A game of rows.")
    (rules "Players take turns to place a piece. Three in a row wins.")}))"#;

const WALKERS: &str = r#"(game "Walkers" (players 2)
    (equipment {
        (board (square 5))
        (piece "Rook" Each (move Slide Orthogonal (to if:(is Enemy (who at:(to)))
            (apply (remove (to))))))
        (piece "Knight" Each (move Leap {{F F R F} {F F L F}}
            (to if:(not (is Friend (who at:(to))))
                (apply (if (is Enemy (who at:(to))) (remove (to)))))))
        (piece "Pawn" Each (or {
            (move Step Forward (to if:(is Empty (to))))
            (move Step (directions {FR FL}) (to if:(is Enemy (who at:(to)))
                (apply (remove (to)))))}))
    })
    (rules
        (start {(place "Pawn1" 1) (place "Rook1" 0) (place "Knight1" 2) (place "Pawn2" 23)
            (place "Rook2" 24) (place "Knight2" 22)})
        (play (forEach Piece))
        (end {
            (if (no Moves Next) (result Mover Win))
            (if (or (no Pieces Next) (is Cycle)) (result Mover Win))
            (if (and (is Line 3) (is Cycle)) (result Mover Win))})))"#;

const SECRET: &str = r#"(game "Secret" (players 2)
    (equipment {(board (square 3)) (piece "Disc" Each (move Step (to if:(is Empty (to)))))})
    (rules
        (start {(place "Disc1" 0) (place "Disc2" 8) (set Hidden What at:8 to:P1)})
        (play (forEach Piece))
        (end (if (no Moves Next) (result Mover Win)))))"#;

const LONG: &str = r#"(game "Long" (players 2)
    (equipment {(board (square 6)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules
        (play (move Add (to (sites Empty)) (then (if (< (count Moves) 8) (moveAgain)))))
        (end (if (is Line 6) (result Mover Win)))))"#;

fn lesson(text: &str) -> Session {
    let budget = Budget::unlimited();
    let library = Library::new();
    let source = Source { name: "test", text };
    let call = Reading::new(source, &Selection::default(), &library, &budget).unwrap().call;
    let file = File { name: "test".into(), text: text.into() };
    let origin = Origin::Own { file, definitions: vec![] };
    let map = Dice::new([1; 32]);
    let loaded = load(origin, source, Selection::default(), &library, map, &budget).unwrap();
    let facts = Arc::new(Facts::new(&loaded, &call));
    let mut session = Session::new(Arc::new(loaded), vec![], Dice::new([2; 32]), &budget).unwrap();
    session.teach(facts, Dice::new([3; 32]));
    session
}

fn card(session: &mut Session) -> Card {
    session.view().lesson.expect("a tutorial has a card")
}

fn coach(session: &mut Session, act: Act) -> Card {
    session.coach(act, &Budget::unlimited()).unwrap();
    card(session)
}

/// Makes the first move that the view offers, by touch.
fn move_somewhere(session: &mut Session) {
    for _ in 0..2 {
        let view = session.view();
        let spots = view.scene.panels[0].spots.iter();
        let open = spots.enumerate().find(|(_, spot)| spot.usable == crate::scene::Use::Open);
        let (spot, _) = open.expect("there is a place to touch");
        let before = view.decisions;
        session.touch_spot(0, spot, &Budget::unlimited()).unwrap();
        if session.view().decisions > before {
            return;
        }
    }
    panic!("two touches made no move");
}

fn facts(text: &str) -> Facts {
    let budget = Budget::unlimited();
    let library = Library::new();
    let source = Source { name: "test", text };
    let call = Reading::new(source, &Selection::default(), &library, &budget).unwrap().call;
    let origin = Origin::Pack("test".into());
    let map = Dice::new([1; 32]);
    let loaded = load(origin, source, Selection::default(), &library, map, &budget).unwrap();
    Facts::new(&loaded, &call)
}

#[test]
fn says_how_pieces_move() {
    let facts = facts(WALKERS);
    let ways = |name: &str| {
        let movement = facts.told.movements.iter().find(|movement| movement.piece == name);
        movement.map(|movement| movement.ways.clone()).unwrap_or_default()
    };
    assert_eq!(
        ways("Rook"),
        ["It moves any number of empty squares up, down or sideways, and can take the first \
          enemy piece in its way."]
    );
    assert_eq!(
        ways("Knight"),
        ["It jumps 2 squares straight and then 1 to the side, over anything in between. It \
          takes an enemy piece it lands on."]
    );
    assert_eq!(
        ways("Pawn"),
        [
            "It can step one square straight forward, if that is empty.",
            "It can take an enemy piece by moving one square diagonally forward onto it."
        ]
    );
}

#[test]
fn says_only_the_endings_that_it_understands() {
    let endings = facts(WALKERS).told.endings;
    let words: Vec<Option<&str>> = endings.iter().map(|e| e.words.as_deref()).collect();
    assert_eq!(
        words,
        [
            Some("You win if your opponent has no legal move left."),
            // One side of "or" is true by itself, but one side of "and" is not.
            Some("You win if your opponent has no pieces left."),
            None,
        ]
    );
    assert_eq!(endings.iter().map(|e| e.partial).collect::<Vec<_>>(), [false, true, false]);
}

#[test]
fn a_tutorial_goes_from_the_welcome_to_a_win() {
    let mut session = lesson(ROWS);
    let welcome = card(&mut session);
    assert_eq!((welcome.step, welcome.heading.as_str()), ("welcome", "Learn to play Rows"));
    assert_eq!(welcome.quote.unwrap().text, "A game of rows.");

    let piece = coach(&mut session, Act::Next);
    assert_eq!((piece.step, piece.heading.as_str()), ("piece", "Your disc"));
    assert!(piece.lines.contains(&"You put these on the board.".to_owned()), "{piece:?}");

    let turn = coach(&mut session, Act::Next);
    assert_eq!((turn.step, turn.heading.as_str()), ("play", "Your turn"));
    assert!(turn.lines[0].starts_with("Tap a marked square"), "{turn:?}");

    move_somewhere(&mut session);
    let waiting = card(&mut session);
    assert_eq!(waiting.step, "waiting");
    assert!(waiting.lines[0].starts_with("You put a disc on "), "{waiting:?}");
    // The computer moves when the player asks, and nothing can be taken back.
    let view = session.view();
    assert!(!view.computer && !view.can_undo && view.choices.is_empty());

    let answered = coach(&mut session, Act::Next);
    assert_eq!(answered.step, "play");
    assert!(answered.lines[0].starts_with("Player 2 put a cross on "), "{answered:?}");
    assert!(answered.goals[0].done && answered.goals[1].done && !answered.goals[2].done);

    let ends = coach(&mut session, Act::Ending);
    assert_eq!(ends.step, "ends");
    assert_eq!(ends.lines[0], "You win if you make a line of 3 of your pieces.");
    assert_eq!(ends.quote.unwrap().text, "Three in a row wins.");

    let win = coach(&mut session, Act::Next);
    assert_eq!((win.step, win.heading.as_str()), ("win", "Now win it"));
    let won = coach(&mut session, Act::Reveal);
    assert_eq!(won.step, "won");
    assert!(session.view().over);
    let done = coach(&mut session, Act::Next);
    assert_eq!(done.step, "done");
    assert!(done.goals.iter().all(|goal| goal.done));
}

#[test]
fn a_move_that_does_not_win_can_be_tried_again() {
    let mut session = lesson(ROWS);
    coach(&mut session, Act::Ending);
    assert_eq!(coach(&mut session, Act::Next).step, "win");
    let position = session.trial().play().state.clone();
    let legal = session.trial().legal().len();
    let budget = Budget::unlimited();
    let wrong = (0..legal).find(|&choice| {
        let mut tried = session.clone();
        tried.play(choice, &budget).unwrap();
        !tried.view().over
    });
    session.play(wrong.expect("a move that does not win"), &budget).unwrap();
    assert_eq!(card(&mut session).step, "missed");
    assert_eq!(coach(&mut session, Act::Again).step, "win");
    assert_eq!(
        session.trial().play().state.what(SiteType::Cell, 4),
        position.what(SiteType::Cell, 4)
    );
    assert_eq!(session.trial().legal().len(), legal);
}

#[test]
fn the_same_seeds_give_the_same_tutorial() {
    let cards = || {
        let mut session = lesson(ROWS);
        let mut cards = vec![coach(&mut session, Act::Ending)];
        cards.push(coach(&mut session, Act::Next));
        cards.push(coach(&mut session, Act::Reveal));
        cards
    };
    assert_eq!(cards(), cards());
}

#[test]
fn a_button_that_does_not_fit_changes_nothing() {
    let mut session = lesson(ROWS);
    let revision = session.revision();
    let error = session.coach(Act::Reveal, &Budget::unlimited()).unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::IllegalDecision);
    assert_eq!(session.revision(), revision);
    assert_eq!(card(&mut session).step, "welcome");
}

#[test]
fn looking_for_an_ending_can_be_stopped() {
    let mut session = lesson(ROWS);
    coach(&mut session, Act::Ending);
    let cancel = CancelFlag::new();
    cancel.cancel();
    let error = session.coach(Act::Next, &Budget::new(1 << 20, cancel)).unwrap_err();
    assert_eq!(*error.kind(), ErrorKind::Cancelled);
    assert_eq!(card(&mut session).step, "ends");
}

#[test]
fn a_hidden_piece_is_never_named() {
    let mut session = lesson(SECRET);
    coach(&mut session, Act::Next);
    coach(&mut session, Act::Next);
    move_somewhere(&mut session);
    let answered = coach(&mut session, Act::Next);
    let theirs = answered.lines.iter().find(|line| line.starts_with("Player 2"));
    let theirs = theirs.expect("what the other player did is told");
    assert!(!theirs.contains("disc"), "{answered:?}");
    // With secrets there is no position to be won.
    let ends = coach(&mut session, Act::Ending);
    assert_eq!(ends.buttons[0].label, "Finish");
}

#[test]
fn nothing_can_be_done_in_the_other_players_name() {
    let mut session = lesson(ROWS);
    coach(&mut session, Act::Next);
    coach(&mut session, Act::Next);
    move_somewhere(&mut session);
    assert_eq!(card(&mut session).step, "waiting");
    let (decisions, budget) = (session.view().decisions, Budget::unlimited());
    assert!(
        session.view().scene.panels[0].spots.iter().all(|s| s.usable == crate::scene::Use::None)
    );
    for spot in 0..9 {
        session.touch_spot(0, spot, &budget).unwrap();
    }
    assert!(session.play(0, &budget).is_err());
    assert!(session.undo(&budget).is_err());
    assert!(session.restart(Dice::new([4; 32]), &budget).is_err());
    assert_eq!(session.view().decisions, decisions);
    assert_eq!(card(&mut session).step, "waiting");
}

#[test]
fn a_very_long_turn_can_be_left_for_the_ending() {
    let mut session = lesson(LONG);
    let mut shown = coach(&mut session, Act::Next);
    while shown.step == "piece" {
        shown = coach(&mut session, Act::Next);
    }
    let offers = |card: &Card| card.buttons.iter().any(|button| button.act == "ending");
    for _ in 0..4 {
        assert!(!offers(&card(&mut session)));
        move_somewhere(&mut session);
    }
    assert!(offers(&card(&mut session)));
    assert_eq!(coach(&mut session, Act::Ending).step, "ends");
}
