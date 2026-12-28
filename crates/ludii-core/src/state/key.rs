//! 64-bit keys of a position, computed from its contents when asked for.
//!
//! Two states of one game get equal keys exactly when Java's hashes are equal, apart from
//! accidental collisions. So a key covers what Java's hash covers, leftovers included, and skips
//! what Java forgets to hash: large stacks, puzzles, and secrets about stacked pieces. A value of
//! zero counts for nothing, but a flat container has a key even when it is empty. An empty stack
//! has none.

use super::State;
use super::container::{Container, Store};
use super::flat::Slot;
use super::layout::{MAX_PLAYERS, MAX_SITES};
use super::site::Secret;
use super::stacked::Stack;

/// What a part of the key is about.
#[derive(Clone, Copy)]
enum Part {
    Flat,
    Slot,
    Height,
    Playable,
    Hidden,
    Order,
    Team,
    Temp,
    Mover,
    Next,
    Prev,
    Active,
    Triggered,
    Stalemated,
    Pending,
    Turns,
    Passes,
    Score,
}

fn mix(x: u64) -> u64 {
    let x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let x = (x ^ x >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ x >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ x >> 31
}

/// The part of the key for one value in one place. `a` and `b` say where.
fn item(part: Part, a: usize, b: usize, value: u64) -> u64 {
    mix(mix((part as u64) << 56 ^ (a as u64) << 28 ^ b as u64) ^ value)
}

/// Like [`item`], but nothing for zero.
fn stored(part: Part, a: usize, b: usize, value: u64) -> u64 {
    if value == 0 { 0 } else { item(part, a, b, value) }
}

/// The contents of one slot; `place` is a container, layer, level and site packed together.
fn slot_key(place: usize, site: usize, slot: Slot) -> u64 {
    if slot == Slot::default() {
        return 0;
    }
    let [piece, numbers] = slot.packed();
    mix(item(Part::Slot, place, site, piece) ^ numbers)
}

fn container_key(index: usize, container: &Container) -> u64 {
    let mut key = 0;
    let playable = match &container.store {
        Store::Flat(flat) => {
            key ^= item(Part::Flat, index, 0, 1);
            for (l, layer) in flat.layers.iter().enumerate() {
                let Some(layer) = layer else { continue };
                let place = index << 8 | l;
                for (site, &slot) in layer.slots.iter().enumerate() {
                    key ^= slot_key(place, site, slot);
                }
                for at in layer.hidden.iter() {
                    key ^= item(Part::Hidden, place, at, 1);
                }
            }
            flat.playable.as_ref()
        }
        Store::Stacks(stacks) => {
            for (l, layer) in stacks.layers.iter().enumerate() {
                let Some(layer) = layer else { continue };
                for (site, stack) in layer.stacks.iter().enumerate() {
                    let Some(stack) = stack else { continue };
                    let height = stack.size() as u64;
                    key ^= stored(Part::Height, index << 8 | l, site, height);
                    for (level, &slot) in stack.slots.iter().enumerate() {
                        key ^= slot_key(level << 16 | index << 8 | l, site, slot);
                    }
                }
            }
            stacks.playable.as_ref()
        }
        Store::Large(_) | Store::Puzzle(_) => None,
    };
    for site in playable.into_iter().flat_map(|set| set.iter()) {
        key ^= item(Part::Playable, index, site, 1);
    }
    key
}

// The hidden sets of a layer number its sites once for each secret and player.
const _: () = assert!(Secret::ALL.len() * MAX_PLAYERS * MAX_SITES < 1 << 28);

impl State {
    /// The key of the pieces on the board and the few other things Java calls the state.
    pub fn positional_key(&self) -> u64 {
        let containers = self.containers.iter().enumerate();
        let mut key = containers.fold(0, |key, (i, c)| key ^ container_key(i, c));
        for (player, &colour) in self.players.order.iter().enumerate() {
            key ^= if colour == player { 0 } else { item(Part::Order, player, colour, 1) };
        }
        for (player, &team) in self.players.teams.iter().flat_map(|teams| teams.iter()).enumerate()
        {
            key ^= if team == player { 0 } else { item(Part::Team, player, team, 1) };
        }
        if self.temp != -1 {
            key ^= item(Part::Temp, 0, 0, u64::from(self.temp.cast_unsigned()));
        }
        key
    }

    /// The key of the whole situation: position, turn and player flags, and scores where the game
    /// hashes them. `active` has a bit for each player still in the game, and `scores` is indexed
    /// by player.
    pub fn situational_key(&self, active: u32, scores: &[i32]) -> u64 {
        let turn = &self.turn;
        let mut key = self.positional_key()
            ^ item(Part::Mover, 0, turn.mover, 1)
            ^ item(Part::Next, 0, turn.next, 1)
            ^ item(Part::Prev, 0, turn.prev, 1);
        let players = &self.players;
        for (part, mask) in [
            (Part::Active, active),
            (Part::Triggered, players.triggered),
            (Part::Stalemated, players.stalemated),
        ] {
            key ^= stored(part, 0, 0, u64::from(mask));
        }
        for &index in &self.pending.marks {
            key ^= item(Part::Pending, 0, index as usize, 1);
        }
        // Java has 16 entries for short runs and 16 more that longer runs cycle through.
        let turns = turn.same_player_turns;
        let run = if turns < 16 { turns } else { 16 + turns % 16 };
        key ^= item(Part::Turns, 0, 0, u64::from(run));
        let cap = 2 * players.count as u32 + 1;
        let passes = if turn.passes < cap { turn.passes } else { cap + turn.passes % cap };
        key ^= item(Part::Passes, 0, 0, u64::from(passes));
        key ^ self.score_key(scores) ^ self.key_slip
    }

    /// The part of the key for the scores, where the game hashes them.
    fn score_key(&self, scores: &[i32]) -> u64 {
        if !self.layout.features.flags.scores {
            return 0;
        }
        let keys =
            scores.iter().enumerate().take(self.players.count + 1).map(|(player, &score)| {
                // Java shares entries between large and negative scores.
                let entry = match score {
                    1025.. => 2048 + score % 1024,
                    ..0 => 2048 + (score.unsigned_abs() % 1024).cast_signed(),
                    _ => score,
                };
                stored(Part::Score, player, 0, u64::from(entry.cast_unsigned()))
            });
        keys.fold(0, |all, key| all ^ key)
    }

    /// Changes scores back in the way that leaves the key as it was with the new scores.
    pub(crate) fn forget_scores(&mut self, before: &[i32], after: &[i32]) {
        if before != after {
            self.key_slip ^= self.score_key(before) ^ self.score_key(after);
        }
    }
}
