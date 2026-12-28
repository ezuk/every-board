//! What there is to say about the two numbers that a piece carries, its local state and its value.
//!
//! Most pieces carry the same number as every piece of their kind did at the start, and nobody needs a
//! mark for that. The same goes for a state that has fallen back to 0 from there, which only says that
//! a right is gone, such as that to castle. It is marked where a player has one kind of piece only, as
//! then nothing else tells the pieces apart.

use std::collections::BTreeSet;

use ludii_core::game::{Carried, Meaning};
use ludii_core::play::StartNumbers;

use super::seen::{Seen, Sight};

/// What a player can be told about one number of a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Told {
    /// It is the usual one for this kind of piece.
    Usual(i32),
    /// It is another one than the usual. `alone` says that the kind can have no third one.
    Other { number: i32, usual: i32, alone: bool },
    /// It stands for a player.
    Player(i32),
    /// It stands for a site of the board.
    Site(i32),
}

impl Sight<'_> {
    /// What there is to say about the local state of a piece, if the viewer may know it.
    pub(crate) fn state_of(&self, piece: Seen) -> Option<Told> {
        let what = self.bearer(piece)?;
        let told = self.told(&self.game.states, what, piece.state?, |start| &start.states)?;
        match told {
            Told::Other { number: 0, .. } if !self.is_only_kind(what) => None,
            told => Some(told),
        }
    }

    /// What there is to say about the value of a piece, if the viewer may know it.
    pub(crate) fn value_of(&self, piece: Seen) -> Option<Told> {
        let what = self.bearer(piece)?;
        let told = self.told(&self.game.values, what, piece.value?, |start| &start.values)?;
        (!matches!(told, Told::Other { number: 0, .. })).then_some(told)
    }

    /// The component of a piece that the viewer knows, if its numbers belong to it. The state of a die
    /// is its face, and that of a large piece is how it lies.
    fn bearer(&self, piece: Seen) -> Option<usize> {
        let what = piece.what.filter(|_| piece.who.is_some())?;
        let component = self.game.equipment.components.get(what)?;
        (!component.is_die() && !component.is_large()).then_some(what)
    }

    fn told(
        &self,
        carried: &Carried,
        what: usize,
        number: i32,
        numbers: fn(&StartNumbers) -> &BTreeSet<i32>,
    ) -> Option<Told> {
        if !carried.is_read || number < 0 {
            return None;
        }
        let first =
            self.play.start_numbers.get(what).map(numbers).filter(|first| !first.is_empty());
        let usual = match first {
            Some(first) if first.len() == 1 => first.first(),
            Some(_) => None,
            None => carried.born.get(&what),
        };
        let usual = usual.copied().unwrap_or(0);
        let players = self.game.layout.features().players as i32;
        if number == usual && number == 0 {
            return None;
        }
        Some(match carried.meaning {
            Meaning::Player if (1..=players).contains(&number) => Told::Player(number),
            Meaning::Site if number > 0 => Told::Site(number),
            _ if number == usual => Told::Usual(number),
            _ => {
                let is_same = |&other: &i32| [0, usual, number].contains(&other);
                let mut first = first.into_iter().flatten();
                let given = carried.given.as_ref();
                let alone =
                    given.is_some_and(|given| given.iter().all(is_same)) && first.all(is_same);
                Told::Other { number, usual, alone }
            }
        })
    }

    /// Whether the owner of a component started with no other kind of piece.
    fn is_only_kind(&self, what: usize) -> bool {
        let components = &self.game.equipment.components;
        let Some(owner) = components.get(what).map(|component| component.owner) else {
            return false;
        };
        let start = self.play.start_numbers.iter().zip(components).enumerate();
        let mut others = start.filter(|(other, (_, component))| {
            *other != what && component.owner == owner && !component.is_die()
        });
        others.all(|(_, (start, _))| start.states.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ludii_core::budget::Budget;
    use ludii_core::text::{Library, Selection, Source};

    use crate::chance::Dice;
    use crate::load::{Origin, load};
    use crate::scene::shape::Shape;
    use crate::session::Session;

    /// What is said of the first site with a piece after some moves, and what is written on that
    /// piece if it has a mark.
    fn first(text: &str, moves: usize) -> (String, Option<String>) {
        let budget = Budget::unlimited();
        let (origin, map) = (Origin::Pack("test".into()), Dice::new([1; 32]));
        let source = Source { name: "test", text };
        let loaded = load(origin, source, Selection::default(), &Library::new(), map, &budget);
        let seats = Dice::new([2; 32]);
        let mut session = Session::new(Arc::new(loaded.unwrap()), vec![], seats, &budget).unwrap();
        for _ in 0..moves {
            session.play(0, &budget).unwrap();
        }
        session.look();
        let scene = session.view().scene;
        let board = &scene.panels[0];
        let spot = board.spots.iter().find(|spot| !spot.label.ends_with("empty")).unwrap();
        let piece = board.pieces.iter().find(|piece| piece.place.site == spot.place.site).unwrap();
        let drawing = scene.drawings.iter().find(|other| other.name == piece.drawing).unwrap();
        let written = |shape: &Shape| match shape {
            Shape::Text { text, .. } => Some(text.clone()),
            Shape::Path { .. } => None,
        };
        let is_marked = ["/state", "/value"].iter().any(|mark| piece.drawing.contains(mark));
        let mark = drawing.shapes.iter().find_map(written).unwrap_or_default();
        (spot.label.clone(), is_marked.then_some(mark))
    }

    /// A game of balls in which player 1 always moves the only piece that can move, and something
    /// then happens to it.
    fn moving(start: &str, then: &str) -> String {
        format!(
            r#"(game "Moving" (players 2)
    (equipment {{(board (rectangle 1 8)) (piece "Ball" Each) (piece "Disc" Each)}})
    (rules (start {{{start}}})
        (play (move (from (sites Occupied by:P1)) (to (sites Around (from) E))
            (then {then})))
        (end (if (no Moves Next) (result Mover Win)))))"#
        )
    }

    const FALL: &str = "(if (= 1 (state at:(last To))) (set State at:(last To) 0))";
    const COUNT: &str = "(set State at:(last To) (+ 1 (state at:(last To))))";

    #[test]
    fn a_lost_right_is_said_and_shown_only_if_nothing_else_tells() {
        let alone = moving(r#"(place "Ball1" 0 state:1)"#, FALL);
        assert_eq!(first(&alone, 0), ("Player 1 ball on A1, in its first state".into(), None));
        let lost = "Player 1 ball on B1, no longer in its first state";
        assert_eq!(first(&alone, 1), (lost.into(), Some(String::new())));
        let several = r#"(place "Ball1" 0 state:1) (place "Disc1" 7 state:1)"#;
        let several = moving(several, FALL);
        assert_eq!(first(&several, 0), ("Player 1 ball on A1, in its first state".into(), None));
        assert_eq!(first(&several, 1), ("Player 1 ball on B1".into(), None));
    }

    #[test]
    fn a_state_has_a_dot_or_its_number() {
        let start = r#"(place "Ball1" 0)"#;
        let one = moving(start, "(if (= 0 (state at:(last To))) (set State at:(last To) 3))");
        assert_eq!(first(&one, 0), ("Player 1 ball on A1".into(), None));
        assert_eq!(first(&one, 1), ("Player 1 ball on B1, state 3".into(), Some(String::new())));
        let many = moving(start, COUNT);
        assert_eq!(first(&many, 1), ("Player 1 ball on B1, state 1".into(), Some("1".into())));
        assert_eq!(first(&many, 3), ("Player 1 ball on D1, state 3".into(), Some("3".into())));
    }

    #[test]
    fn a_state_that_no_rule_reads_is_not_told() {
        let unread = moving(r#"(place "Ball1" 0 state:2)"#, "(set State at:(last To) 3)");
        assert_eq!(first(&unread, 0), ("Player 1 ball on A1".into(), None));
        assert_eq!(first(&unread, 1), ("Player 1 ball on B1".into(), None));
    }

    #[test]
    fn a_state_that_is_a_player_is_told_as_one() {
        let held = moving(
            r#"(place "Ball1" 0)"#,
            "(if (= 0 (state at:(last To))) (set State at:(last To) (mover)))",
        );
        let label = "Player 1 ball on B1, held by Player 1";
        assert_eq!(first(&held, 1), (label.into(), Some(String::new())));
    }

    #[test]
    fn a_value_is_told_unless_it_is_the_usual_one() {
        let start = r#"(place "Ball1" 0 value:5)"#;
        let then = "(set Value at:(last To) (+ 1 (value Piece at:(last To))))";
        let growing = moving(start, then);
        assert_eq!(first(&growing, 0), ("Player 1 ball on A1, value 5".into(), None));
        let label = "Player 1 ball on B1, value 6";
        assert_eq!(first(&growing, 1), (label.into(), Some("6".into())));
    }

    #[test]
    fn a_picture_of_its_own_needs_no_mark() {
        let shown = |graphics: &str| {
            let game = moving(r#"(place "Ball1" 0)"#, COUNT);
            let text = format!("{game} (metadata (graphics {{{graphics}}}))");
            let (label, _) = first(&text, 1);
            assert_eq!(label, "Player 1 ball on B1, state 1");
            first(&text, 1).1
        };
        assert_eq!(shown(""), Some("1".into()));
        // The number is written once, in the middle.
        assert_eq!(shown("(show Piece State)"), Some("1".into()));
    }

    #[test]
    fn the_numbers_of_lower_pieces_are_said_too() {
        let label = |lower: &str| {
            let start = format!(r#"{lower} (place Stack "Ball1" 0 state:2)"#);
            first(&moving(&start, COUNT), 0).0
        };
        let stack =
            |height: usize| format!("Player 1 ball on A1, state 2, top of a stack of {height}");
        let two = label(r#"(place Stack "Ball1" 0) (place Stack "Ball1" 0 state:1 value:5)"#);
        assert_eq!(two, format!("{}. Below it: Player 1 ball, state 1; Player 1 ball", stack(3)));
        let same = label(r#"(place Stack "Ball1" 0 state:2)"#);
        assert_eq!(same.split(", ").last(), Some("top of a stack of 2"));
    }

    #[test]
    fn a_secret_state_stays_secret() {
        for state in [1, 2] {
            let hidden = format!(
                r#"(place "Ball1" 0 state:{state}) (place "Ball1" 1 state:1) (place "Ball2" 7)
                (set Hidden State (sites {{0}}) to:P1)"#
            );
            let (label, mark) = first(&moving(&hidden, FALL), 0);
            assert_eq!((label.as_str(), mark), ("Player 1 ball on A1", None), "{state}");
        }
    }
}
