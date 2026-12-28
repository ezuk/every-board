//! Games that share their rules, and copies made for looking ahead, never affect each other.

use std::sync::Arc;

use ludii_app::chance::Dice;
use ludii_app::load::{Loaded, Origin, load};
use ludii_app::session::Session;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::MatchTrial;
use ludii_core::play::notation;
use ludii_core::text::{Library, Selection, Source};

/// Every turn throws a die, which decides where the player may go.
const THROWING: &str = r#"(game "Throwing" (players 2)
    (equipment {(board (square 6)) (piece "Disc" Each) (dice d:6 num:1)})
    (rules
        (play (do (roll) next:(or
            (move Add (to (intersection (sites Empty) (sites Row (- (pips) 1)))))
            (move Pass))))
        (end (if (= (count Moves) 40) (result Mover Win)))))"#;

fn loaded() -> Arc<Loaded> {
    let source = Source { name: "Throwing.lud", text: THROWING };
    let origin = Origin::Pack("Throwing".into());
    let map = Dice::new([0; 32]);
    let budget = Budget::unlimited();
    let game = load(origin, source, Selection::default(), &Library::new(), map, &budget);
    Arc::new(game.unwrap_or_else(|e| panic!("{e}")))
}

/// Everything a trial knows, as text.
fn all(trial: &MatchTrial) -> String {
    format!("{trial:?}")
}

fn start(game: &Loaded, seed: u8) -> (MatchTrial, Dice) {
    let mut dice = Dice::new([seed; 32]);
    let trial = game.game.start(&mut dice, &Budget::unlimited()).expect("the game goes on");
    (trial, dice)
}

/// Plays the last legal move, which is a different place each time the die differs.
fn go_on(game: &Loaded, trial: &mut MatchTrial, dice: &mut Dice) {
    let last = trial.legal().len() - 1;
    game.game.apply(trial, last / 2, dice, &Budget::unlimited()).expect("the game goes on");
}

#[test]
fn two_games_can_take_turns_on_the_same_rules() {
    let game = loaded();
    let alone = |seed| {
        let (mut trial, mut dice) = start(&game, seed);
        (0..20).for_each(|_| go_on(&game, &mut trial, &mut dice));
        all(&trial)
    };
    let (mut one, mut two) = (start(&game, 1), start(&game, 2));
    for _ in 0..20 {
        go_on(&game, &mut one.0, &mut one.1);
        go_on(&game, &mut two.0, &mut two.1);
    }
    assert_ne!(all(&one.0), all(&two.0));
    assert_eq!([all(&one.0), all(&two.0)], [alone(1), alone(2)]);
}

#[test]
fn a_copy_leaves_the_original_alone_and_cannot_foresee_its_dice() {
    let game = loaded();
    let (mut trial, mut dice) = start(&game, 3);
    go_on(&game, &mut trial, &mut dice);
    let (before, dice_before) = (all(&trial), dice.clone());
    let legal =
        |trial: &MatchTrial| trial.legal().iter().map(notation::write_move).collect::<Vec<_>>();

    let mut throws = std::collections::BTreeSet::new();
    let mut own = dice.split();
    for _ in 0..40 {
        let (mut copy, mut copy_dice) = (trial.clone(), own.split());
        go_on(&game, &mut copy, &mut copy_dice);
        throws.insert(legal(&copy));
    }
    assert!(throws.len() > 3, "copies always throw the same");
    assert_eq!(all(&trial), before);

    let (mut again, mut again_dice) = (trial.clone(), dice_before.clone());
    go_on(&game, &mut trial, &mut dice_before.clone());
    go_on(&game, &mut again, &mut again_dice);
    assert_eq!(all(&trial), all(&again));
}

#[test]
fn a_preview_changes_nothing() {
    let game = loaded();
    let (trial, dice) = start(&game, 4);
    let (before, dice_before) = (all(&trial), dice.clone());
    for m in trial.legal() {
        game.game.preview(&trial, m, &dice, &Budget::unlimited()).expect("the game goes on");
    }
    assert_eq!((all(&trial), dice), (before, dice_before));
}

#[test]
fn a_move_that_is_stopped_leaves_the_game_and_its_dice_as_they_were() {
    let game = loaded();
    let new = || {
        Session::new(game.clone(), vec![], Dice::new([5; 32]), &Budget::unlimited())
            .expect("the game goes on")
    };
    let (mut stopped, mut smooth) = (new(), new());
    for _ in 0..10 {
        let before = stopped.save();
        assert!(stopped.play(0, &Budget::new(1, CancelFlag::new())).is_err());
        assert_eq!(stopped.save(), before);
        stopped.play(0, &Budget::unlimited()).expect("the game goes on");
        smooth.play(0, &Budget::unlimited()).expect("the game goes on");
    }
    assert_eq!(stopped.save(), smooth.save());
}
