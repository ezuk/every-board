//! A position as it might be, going by what one player sees.
//!
//! What is hidden is dealt out again among the places where it is hidden. Which pieces there are to
//! deal is taken from the position, as a player could work it out from what has been seen. The result
//! does not depend on which of them really is where. The legal moves are worked out again too, since
//! those of the real position say what would come of them.

use std::collections::BTreeMap;

use ludii_core::chance::Chance;
use ludii_core::game::Game;
use ludii_core::play::{Effect, Place, Play};
use ludii_core::site::{OFF, SiteType};
use ludii_core::state::{Container, Secret};

use crate::tree::random;

/// The attributes of a piece that can each be hidden, in the order of [`Held::fields`].
const FIELDS: [Secret; 6] =
    [Secret::What, Secret::Who, Secret::State, Secret::Count, Secret::Rotation, Secret::Value];

/// One piece, or one heap of equal pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Held {
    /// What, who, state, count, rotation and value.
    fields: [i32; 6],
}

/// What is on one site, from the bottom up, and what each player may not know of each level.
#[derive(Clone, Debug)]
struct Spot {
    /// The number of the board or hand that it is part of.
    home: usize,
    kind: SiteType,
    site: i32,
    held: Vec<Held>,
    hidden: Vec<(usize, Secret, usize)>,
}

/// Deals out again what `viewer` cannot see, and returns the work it took.
pub(crate) fn deal(game: &Game, play: &mut Play, viewer: i32, chance: &mut dyn Chance) -> u64 {
    let Ok(viewer) = usize::try_from(viewer) else { return 0 };
    let players = game.layout.features().players;
    let before: Vec<Spot> = places(game, play)
        .into_iter()
        .map(|(kind, site)| spot(play, players, kind, site))
        .collect();
    let mut after = before.clone();
    move_about(&mut after, viewer, game.layout.is_stacking(), chance);
    swap_looks(&mut after, viewer, chance);
    let changed = before.iter().zip(&after);
    let changed: Vec<_> =
        changed.filter(|(a, b)| a.held != b.held || a.hidden != b.hidden).collect();
    changed.iter().for_each(|(old, _)| clear(game, play, players, old));
    changed.iter().for_each(|(_, new)| fill(game, play, new));
    play.state.owned.sort();
    before.len() as u64
}

/// Every site that can hold pieces. A game that keeps them on one kind of site answers for it
/// whatever kind is asked for, so the others are left out.
fn places(game: &Game, play: &Play) -> Vec<(SiteType, i32)> {
    let mut places = vec![];
    for kind in play.state.container(0).into_iter().flat_map(Container::kinds) {
        let sites = 0..game.equipment.board.topology.elements(kind).len() as i32;
        places.extend(sites.map(|site| (kind, site)));
    }
    let hands = game.equipment.containers.iter().skip(1).flat_map(|hand| hand.numbers());
    places.extend(hands.map(|site| (SiteType::Cell, site)));
    places
}

fn spot(play: &Play, players: usize, kind: SiteType, site: i32) -> Spot {
    let state = &play.state;
    let height = state.stack_size(kind, site).max(usize::from(state.what(kind, site) != 0));
    let held = (0..height)
        .map(|level| Held {
            fields: [
                state.what_at(kind, site, level),
                state.who_at(kind, site, level),
                state.state_at(kind, site, level),
                if height == 1 { state.count(kind, site).max(1) } else { 1 },
                state.rotation_at(kind, site, level),
                state.value_at(kind, site, level),
            ],
        })
        .collect();
    let home = state.container_index(kind, site);
    let container = state.container(home);
    let mut hidden = vec![];
    for player in 1..=players {
        for level in 0..height.max(1) {
            for secret in Secret::ALL {
                if container.is_some_and(|c| c.is_hidden(kind, site, level, player, secret)) {
                    hidden.push((player, secret, level));
                }
            }
        }
    }
    Spot { home, kind, site, held, hidden }
}

impl Spot {
    fn hides(&self, viewer: usize, secret: Secret, level: usize) -> bool {
        self.hidden.contains(&(viewer, secret, level))
    }

    /// Makes the viewer unable to tell whether anything is here.
    fn hide_from(&mut self, viewer: usize) {
        if !self.is_unseen(viewer) {
            self.hidden.push((viewer, Secret::All, 0));
        }
    }

    /// The part of the equipment that pieces here stay in.
    fn part(&self) -> (usize, SiteType) {
        (self.home, self.kind)
    }

    /// Whether the viewer cannot tell that there is anything here.
    fn is_unseen(&self, viewer: usize) -> bool {
        self.hidden.iter().any(|&(player, secret, _)| player == viewer && secret == Secret::All)
    }
}

/// Puts the pieces that the viewer cannot see at all on any sites that look empty, those of the
/// board on the board and those of a hand in that hand.
///
/// A stack keeps its secrets as it moves. Without stacks they belong to the sites, and since the
/// viewer cannot tell an unseen site from an empty one, all of these become unseen.
fn move_about(spots: &mut [Spot], viewer: usize, stacks: bool, chance: &mut dyn Chance) {
    let mut unseen = BTreeMap::<(usize, SiteType), Vec<usize>>::new();
    for (at, spot) in spots.iter().enumerate() {
        if spot.is_unseen(viewer) {
            unseen.entry(spot.part()).or_default().push(at);
        }
    }
    for (part, unseen) in unseen {
        let mut free: Vec<usize> = (0..spots.len())
            .filter(|&at| spots[at].part() == part)
            .filter(|&at| spots[at].held.is_empty() || spots[at].is_unseen(viewer))
            .collect();
        let taken = unseen.iter().map(|&at| {
            let spot = &mut spots[at];
            let secrets = if stacks { std::mem::take(&mut spot.hidden) } else { vec![] };
            (std::mem::take(&mut spot.held), secrets)
        });
        let mut pieces: Vec<_> = taken.filter(|(held, _)| !held.is_empty()).collect();
        // The order must not tell where they were.
        pieces.sort_by_cached_key(|(held, hidden)| {
            let hidden =
                hidden.iter().map(|&(player, secret, level)| (player, secret as u8, level));
            (held.clone(), hidden.collect::<Vec<_>>())
        });
        if !stacks {
            free.iter().for_each(|&at| spots[at].hide_from(viewer));
        }
        // There is a free site for each, because the unseen ones are all free now.
        for (held, mut hidden) in pieces {
            let at = free.swap_remove(random(free.len(), chance));
            spots[at].held = held;
            spots[at].hidden.append(&mut hidden);
        }
    }
}

/// Shuffles pieces that look the same to the viewer among themselves.
fn swap_looks(spots: &mut [Spot], viewer: usize, chance: &mut dyn Chance) {
    // What the viewer sees of a level: which attributes are hidden, and the others.
    let mut alike = BTreeMap::<([bool; 6], [i32; 6]), Vec<(usize, usize)>>::new();
    for (at, spot) in spots.iter().enumerate() {
        if spot.is_unseen(viewer) {
            continue;
        }
        for (level, held) in spot.held.iter().enumerate() {
            let hidden = FIELDS.map(|secret| spot.hides(viewer, secret, level));
            if hidden == [false; 6] {
                continue;
            }
            let seen = std::array::from_fn(|i| if hidden[i] { OFF } else { held.fields[i] });
            alike.entry((hidden, seen)).or_default().push((at, level));
        }
    }
    for places in alike.values() {
        let mut pieces: Vec<Held> =
            places.iter().map(|&(at, level)| spots[at].held[level]).collect();
        pieces.sort_unstable();
        for &(at, level) in places {
            spots[at].held[level] = pieces.swap_remove(random(pieces.len(), chance));
        }
    }
}

fn clear(game: &Game, play: &mut Play, players: usize, spot: &Spot) {
    let at = Place::new(spot.kind, spot.site);
    for level in 0..spot.held.len().max(1) {
        let at = Place::at_level(spot.kind, spot.site, i32::try_from(level).unwrap_or(0));
        for player in 1..=players {
            let Ok(player) = i32::try_from(player) else { continue };
            for secret in Secret::ALL {
                play.change(&Effect::Hide { secret, at, player, hidden: false }, &game.dice);
            }
        }
    }
    if game.layout.is_stacking() {
        for _ in 0..spot.held.len() {
            play.change(&Effect::Remove(at), &game.dice);
        }
    } else if let Some(held) = spot.held.first() {
        let what = held.fields[0];
        play.change(&Effect::SetCount { at, what, count: 0 }, &game.dice);
    }
}

fn fill(game: &Game, play: &mut Play, spot: &Spot) {
    let at = Place::new(spot.kind, spot.site);
    let stack = game.layout.is_stacking();
    for held in &spot.held {
        let [what, _, state, count, rotation, value] = held.fields;
        play.change(&Effect::Add { at, what, count, state, rotation, value, stack }, &game.dice);
    }
    for &(player, secret, level) in &spot.hidden {
        let level = i32::try_from(level).unwrap_or(0);
        let at = Place::at_level(spot.kind, spot.site, level);
        let Ok(player) = i32::try_from(player) else { continue };
        play.change(&Effect::Hide { secret, at, player, hidden: true }, &game.dice);
    }
}
