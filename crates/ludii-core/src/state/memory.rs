//! Everything else that a game notes down.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::bits::Bits;
use super::layout::Features;
use crate::play::Log;

/// The longest list that a position will hold. Java has no limit.
pub(super) const MAX_REMEMBERED: usize = 1 << 16;

fn remember_in(list: &mut Vec<i32>, value: i32) {
    if list.len() < MAX_REMEMBERED {
        list.push(value);
    }
}

/// Takes the first occurrence of a value off a list.
fn forget_in(list: &mut Vec<i32>, value: i32) {
    if let Some(at) = list.iter().position(|&v| v == value) {
        list.remove(at);
    }
}

/// Everything else a game has noted down.
#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    /// Values remembered without a name.
    values: Vec<i32>,
    /// Named lists, in the order the names were first used.
    named: Vec<(Arc<str>, Vec<i32>)>,
    /// Each note with the number of its move and the player, in the order given. A later note for the
    /// same move and player replaces the earlier one. A game can gather thousands of them.
    notes: Log<((u32, usize), Arc<str>)>,
    map: Arc<BTreeMap<String, i32>>,
    visited: Bits,
    to_remove: Vec<i32>,
    /// Dominoes not yet drawn, by component.
    pub dominoes: Vec<i32>,
    /// Votes cast so far.
    pub votes: Vec<i32>,
    /// Propositions made so far.
    pub propositions: Vec<i32>,
    /// The proposition that was voted through, or -1.
    pub decided: i32,
    /// The position key saved by a "store state" action.
    pub stored_key: u64,
}

impl Memory {
    pub(crate) fn new(features: &Features) -> Self {
        let board = features.containers.first().map_or(0, |c| c.sites);
        let visited = if features.flags.visited { board.div_ceil(64) * 64 } else { 0 };
        Self {
            values: vec![],
            named: vec![],
            notes: Log::default(),
            map: Arc::default(),
            visited: Bits::new(visited),
            to_remove: vec![],
            dominoes: vec![],
            votes: vec![],
            propositions: vec![],
            decided: -1,
            stored_key: 0,
        }
    }

    /// Every note, as the number of its move, the player it is for and its text.
    pub fn notes(&self) -> impl Iterator<Item = (u32, usize, &str)> {
        let latest: BTreeMap<_, _> = self.notes.iter().map(|(at, text)| (*at, &**text)).collect();
        latest.into_iter().map(|((turn, player), text)| (turn, player, text))
    }

    /// The values remembered without a name, oldest first.
    pub fn values(&self) -> &[i32] {
        &self.values
    }

    /// The values remembered under a name.
    pub fn named(&self, name: &str) -> &[i32] {
        let list = self.named.iter().find(|(n, _)| &**n == name);
        list.map_or(&[], |(_, values)| values)
    }

    /// The names in use, in the order Java's `HashMap` lists them.
    pub fn names(&self) -> Vec<&str> {
        let mut capacity = 16_u32;
        while self.named.len() > capacity as usize * 3 / 4 {
            capacity *= 2;
        }
        let bucket = |name: &str| {
            let hash = name
                .encode_utf16()
                .fold(0_u32, |h, c| h.wrapping_mul(31).wrapping_add(u32::from(c)));
            (hash ^ hash >> 16) & (capacity - 1)
        };
        let mut names: Vec<&str> = self.named.iter().map(|(name, _)| &**name).collect();
        names.sort_by_key(|name| bucket(name));
        names
    }

    /// Remembers a value, under a name if one is given.
    pub fn remember(&mut self, name: Option<&str>, value: i32) {
        if let Some(list) = self.list(name) {
            remember_in(list, value);
        }
    }

    /// Remembers a value as the oldest of its list.
    pub(crate) fn recall(&mut self, name: Option<&str>, value: i32) {
        if let Some(list) = self.list(name).filter(|list| list.len() < MAX_REMEMBERED) {
            list.insert(0, value);
        }
    }

    /// The list with a name, which can be new, or the one without. There is no room for too many.
    fn list(&mut self, name: Option<&str>) -> Option<&mut Vec<i32>> {
        let Some(name) = name else { return Some(&mut self.values) };
        let at = self.named.iter().position(|(n, _)| &**n == name).unwrap_or(self.named.len());
        if at == self.named.len() && at < MAX_REMEMBERED {
            self.named.push((name.into(), vec![]));
        }
        self.named.get_mut(at).map(|(_, list)| list)
    }

    /// Forgets the first occurrence of a value. A name with nothing left is dropped.
    pub fn forget(&mut self, name: Option<&str>, value: i32) {
        let Some(name) = name else { return forget_in(&mut self.values, value) };
        if let Some(at) = self.named.iter().position(|(n, _)| &**n == name) {
            forget_in(&mut self.named[at].1, value);
            if self.named[at].1.is_empty() {
                self.named.remove(at);
            }
        }
    }

    /// Takes the first vote for a proposition back.
    pub(crate) fn withdraw_vote(&mut self, number: i32) {
        forget_in(&mut self.votes, number);
    }

    /// Takes a proposition back.
    pub(crate) fn withdraw_proposition(&mut self, number: i32) {
        forget_in(&mut self.propositions, number);
    }

    /// Lists the captured sites as they were before.
    pub(crate) fn return_captures(&mut self, before: &Self) {
        self.to_remove.clone_from(&before.to_remove);
    }

    /// Takes over the lists that Java changes back entry by entry.
    pub(super) fn keep_changes(&mut self, tried: &mut Self) {
        std::mem::swap(&mut self.values, &mut tried.values);
        std::mem::swap(&mut self.named, &mut tried.named);
        std::mem::swap(&mut self.map, &mut tried.map);
        std::mem::swap(&mut self.to_remove, &mut tried.to_remove);
        std::mem::swap(&mut self.votes, &mut tried.votes);
        std::mem::swap(&mut self.propositions, &mut tried.propositions);
    }

    /// The note a player was given at a move.
    pub fn note(&self, move_number: u32, player: usize) -> Option<&str> {
        let wanted = (move_number, player);
        self.notes.iter().rev().find(|(at, _)| *at == wanted).map(|(_, text)| &**text)
    }

    /// Gives a player a note.
    pub fn add_note(&mut self, move_number: u32, player: usize, text: &str) {
        self.notes.push(((move_number, player), text.into()));
    }

    /// A named value, or -1.
    pub fn named_value(&self, name: &str) -> i32 {
        self.map.get(name).copied().unwrap_or(-1)
    }

    /// All named values, by name.
    pub fn named_values(&self) -> impl Iterator<Item = (&str, i32)> {
        self.map.iter().map(|(name, &value)| (name.as_str(), value))
    }

    /// Sets a named value.
    pub fn set_named_value(&mut self, name: &str, value: i32) {
        Arc::make_mut(&mut self.map).insert(name.into(), value);
    }

    /// Gives a named value back what it was. Java takes -1 to mean that there was none.
    pub(crate) fn set_named_value_back(&mut self, name: &str, old: i32) {
        if old == -1 {
            Arc::make_mut(&mut self.map).remove(name);
        } else {
            self.set_named_value(name, old);
        }
    }

    /// Whether a site has been visited this turn.
    pub fn is_visited(&self, site: i32) -> bool {
        usize::try_from(site).is_ok_and(|site| self.visited.get(site))
    }

    /// All sites that have been visited this turn, in hands as well.
    pub fn visited(&self) -> impl Iterator<Item = i32> {
        self.visited.iter().map(|site| site as i32)
    }

    /// Marks a site as visited or not.
    pub fn set_visited(&mut self, site: i32, visited: bool) {
        if let Ok(site) = usize::try_from(site) {
            self.visited.set(site, visited);
        }
    }

    /// Forgets all visits.
    pub fn clear_visited(&mut self) {
        self.visited = Bits::new(self.visited.len());
    }

    /// Sites whose pieces go at the end of the capture sequence.
    pub fn to_remove(&self) -> &[i32] {
        &self.to_remove
    }

    /// Adds a site to be cleared later.
    pub fn add_to_remove(&mut self, site: i32) {
        remember_in(&mut self.to_remove, site);
    }

    /// Takes the first occurrence of a site off that list.
    pub fn keep(&mut self, site: i32) {
        forget_in(&mut self.to_remove, site);
    }

    /// Empties that list.
    pub fn clear_to_remove(&mut self) {
        self.to_remove.clear();
    }
}
