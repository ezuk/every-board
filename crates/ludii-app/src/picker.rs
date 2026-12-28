//! Turns what a player touches into one of the legal moves.
//!
//! A move is reached by picking its places one after another. Whenever several moves share the
//! places picked so far, the player gets to choose between them by name. Nothing is ever chosen for
//! the player.

use std::collections::BTreeMap;

use ludii_core::play::{Move, Place};
use ludii_core::site::{OFF, SiteType};

/// The places that the player has picked so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picker {
    picked: Vec<Place>,
}

/// What a player can do next.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offer {
    /// Places that lead on to at least one move.
    pub places: Vec<Place>,
    /// Places to start again from, instead of what has been picked.
    pub instead: Vec<Place>,
    /// Moves that need no more places, as numbers in the list of legal moves. Moves that are the
    /// same in every way are listed once.
    pub moves: Vec<usize>,
}

/// What came of picking a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    /// Nothing can be done there.
    Nothing,
    /// The player has to pick more, or choose between moves.
    More,
    /// Only one move is left. This is its number in the list of legal moves.
    Move(usize),
}

/// Whether two places are the same site. A site is touched as a whole, whatever the level.
fn same(a: Place, b: Place) -> bool {
    (a.kind, a.site) == (b.kind, b.site)
}

/// The places to pick for a move, in order: none, one, or where from and where to.
pub fn places(m: &Move) -> Vec<Place> {
    let whole = |place: Place| Place::new(place.kind, place.site);
    match m.chosen_places() {
        Some((from, to)) if from.site == OFF || same(from, to) => {
            if to.site == OFF {
                vec![]
            } else {
                vec![whole(to)]
            }
        }
        Some((from, to)) if to.site == OFF => vec![whole(from)],
        Some((from, to)) => vec![whole(from), whole(to)],
        // A board edge can be named by the move alone.
        None if m.edge != OFF => vec![Place::new(SiteType::Edge, m.edge)],
        None => vec![],
    }
}

/// A move, as its number in the list of legal moves, and the places to pick for it.
#[derive(Clone, Debug)]
struct Way {
    number: usize,
    places: Vec<Place>,
}

/// The moves of a turn, grouped by the first place to pick, so that a touch need not go through
/// all of them. There can be thousands.
#[derive(Clone, Debug)]
pub struct Choices<'a> {
    legal: &'a [Move],
    /// The first places, in the order of the moves.
    firsts: Vec<Place>,
    /// The moves that start at each place.
    starting: BTreeMap<(SiteType, i32), Vec<Way>>,
    /// The numbers of the moves without a place.
    elsewhere: Vec<usize>,
}

impl<'a> Choices<'a> {
    /// Groups the legal moves, or only those that `player` may make.
    pub fn new(legal: &'a [Move], player: Option<i32>) -> Self {
        let mut choices =
            Self { legal, firsts: vec![], starting: BTreeMap::new(), elsewhere: vec![] };
        for (number, m) in legal.iter().enumerate() {
            if player.is_some_and(|player| m.mover != player) {
                continue;
            }
            let places = places(m);
            let Some(&first) = places.first() else {
                choices.elsewhere.push(number);
                continue;
            };
            let group = choices.starting.entry((first.kind, first.site)).or_default();
            if group.is_empty() {
                choices.firsts.push(first);
            }
            group.push(Way { number, places });
        }
        choices
    }

    fn starting_at(&self, place: Place) -> &[Way] {
        self.starting.get(&(place.kind, place.site)).map_or(&[], Vec::as_slice)
    }
}

impl Picker {
    /// The places picked so far.
    pub fn picked(&self) -> &[Place] {
        &self.picked
    }

    /// Lets go of everything.
    pub fn clear(&mut self) {
        self.picked.clear();
    }

    /// What can be done next.
    pub fn offer(&self, choices: &Choices<'_>) -> Offer {
        let Some(&first) = self.picked.first() else {
            let mut offer = Offer { places: choices.firsts.clone(), ..Offer::default() };
            choices.elsewhere.iter().for_each(|&number| offer.add_move(number, choices.legal));
            return offer;
        };
        let mut offer = Offer { instead: choices.firsts.clone(), ..Offer::default() };
        for Way { number, places } in choices.starting_at(first) {
            let on_the_way = places.len() >= self.picked.len()
                && places.iter().zip(&self.picked).all(|(&a, &b)| same(a, b));
            match places.get(self.picked.len()) {
                _ if !on_the_way => {}
                Some(&next) if offer.places.iter().any(|&other| same(other, next)) => {}
                Some(&next) => offer.places.push(next),
                None => offer.add_move(*number, choices.legal),
            }
        }
        offer
    }

    /// Picks a place, or lets go of it if it has been picked.
    pub fn pick(&mut self, place: Place, choices: &Choices<'_>) -> Picked {
        let offer = self.offer(choices);
        let is_place = |&other: &Place| same(other, place);
        if offer.places.iter().any(is_place) {
            self.picked.push(place);
        } else if let Some(at) = self.picked.iter().position(is_place) {
            self.picked.truncate(at);
            return Picked::More;
        } else if offer.instead.iter().any(is_place) {
            self.picked = vec![place];
        } else {
            return Picked::Nothing;
        }
        let offer = self.offer(choices);
        match offer.moves[..] {
            [only] if offer.places.is_empty() => Picked::Move(only),
            _ => Picked::More,
        }
    }
}

impl Offer {
    /// Adds a move, unless an equal one is there already.
    fn add_move(&mut self, number: usize, legal: &[Move]) {
        if !self.moves.iter().any(|&other| legal[other] == legal[number]) {
            self.moves.push(number);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ludii_core::play::{Effect, Shift};

    fn cell(site: i32) -> Place {
        Place::new(SiteType::Cell, site)
    }

    fn step(from: i32, to: i32) -> Move {
        let shift = Shift::new(cell(from), cell(to));
        Move { mover: 1, ..Move::new(Effect::Shift(shift).chosen()) }
    }

    fn promote(at: i32, what: i32) -> Move {
        Move { mover: 1, ..Move::new(Effect::Promote { at: cell(at), what }.chosen()) }
    }

    #[test]
    fn a_step_takes_two_touches() {
        let legal = [step(1, 2), step(1, 3), step(4, 2)];
        let mut picker = Picker::default();
        assert_eq!(picker.offer(&Choices::new(&legal, None)).places, [cell(1), cell(4)]);
        assert_eq!(picker.pick(cell(1), &Choices::new(&legal, None)), Picked::More);
        assert_eq!(picker.offer(&Choices::new(&legal, None)).places, [cell(2), cell(3)]);
        assert_eq!(picker.pick(cell(3), &Choices::new(&legal, None)), Picked::Move(1));
    }

    #[test]
    fn a_single_move_is_never_made_early() {
        let mut picker = Picker::default();
        assert_eq!(picker.pick(cell(1), &Choices::new(&[step(1, 2)], None)), Picked::More);
    }

    #[test]
    fn picking_again_lets_go_and_picking_another_changes() {
        let legal = [step(1, 2), step(4, 5)];
        let mut picker = Picker::default();
        picker.pick(cell(1), &Choices::new(&legal, None));
        assert_eq!(picker.pick(cell(4), &Choices::new(&legal, None)), Picked::More);
        assert_eq!(picker.picked(), [cell(4)]);
        picker.pick(cell(4), &Choices::new(&legal, None));
        assert_eq!(picker.picked(), []);
        assert_eq!(picker.pick(cell(9), &Choices::new(&legal, None)), Picked::Nothing);
    }

    #[test]
    fn moves_with_the_same_places_are_all_offered() {
        let legal = [promote(1, 3), promote(1, 4), promote(1, 4), step(1, 2)];
        let mut picker = Picker::default();
        assert_eq!(picker.pick(cell(1), &Choices::new(&legal, None)), Picked::More);
        let offer = picker.offer(&Choices::new(&legal, None));
        assert_eq!((offer.places, offer.moves), (vec![cell(2)], vec![0, 1]));
    }

    #[test]
    fn moves_without_a_place_are_offered_from_the_start() {
        let pass = Move { mover: 1, ..Move::new(Effect::Pass { forced: false }.chosen()) };
        let offer = Picker::default().offer(&Choices::new(&[step(1, 2), pass], None));
        assert_eq!((offer.places, offer.moves), (vec![cell(1)], vec![1]));
    }

    #[test]
    fn players_who_move_together_see_their_own_moves() {
        let mut other = step(1, 2);
        other.mover = 2;
        assert_eq!(
            Picker::default().offer(&Choices::new(&[step(3, 4), other], Some(2))).places,
            [cell(1)]
        );
    }
}
