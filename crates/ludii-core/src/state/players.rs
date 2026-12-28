//! What a position says about each player.

use super::layout::{Features, MAX_PLAYERS};
use std::sync::Arc;

/// What is known about each player. Players are numbered from 1.
///
/// Methods ignore players who do not exist. Copies share the lists until they are written to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Players {
    pub(crate) count: usize,
    pub(crate) triggered: u32,
    pub(crate) stalemated: u32,
    pub(crate) order: Arc<[usize]>,
    pub(crate) teams: Option<Arc<[usize]>>,
    values: Arc<[i32]>,
    amounts: Arc<[i32]>,
    phases: Arc<[usize]>,
}

fn flag(mask: u32, player: usize) -> bool {
    player < 32 && mask >> player & 1 != 0
}

impl Players {
    pub(crate) fn new(features: &Features) -> Self {
        let count = features.players;
        Self {
            count,
            triggered: 0,
            stalemated: 0,
            order: (0..=count).collect(),
            teams: features.flags.team.then(|| (0..=count).collect()),
            values: vec![-1; count + 2].into(),
            amounts: vec![0; if features.flags.bet { count + 1 } else { 0 }].into(),
            phases: features.phases.as_slice().into(),
        }
    }

    /// Sets a player's bit. Java has one for nobody, too.
    fn put(mask: &mut u32, count: usize, player: usize, on: bool) {
        if player <= count {
            *mask = *mask & !(1 << player) | u32::from(on) << player;
        }
    }

    /// Whether a player has been triggered.
    pub fn is_triggered(&self, player: usize) -> bool {
        flag(self.triggered, player)
    }

    /// Records a trigger for a player.
    pub fn set_triggered(&mut self, player: usize, on: bool) {
        Self::put(&mut self.triggered, self.count, player, on);
    }

    /// Forgets all triggers.
    pub fn clear_triggers(&mut self) {
        self.triggered = 0;
    }

    /// Whether a player has no legal move.
    pub fn is_stalemated(&self, player: usize) -> bool {
        flag(self.stalemated, player)
    }

    /// Records whether a player has no legal move.
    pub fn set_stalemated(&mut self, player: usize, on: bool) {
        Self::put(&mut self.stalemated, self.count, player, on);
    }

    /// Forgets all stalemates.
    pub fn clear_stalemates(&mut self) {
        self.stalemated = 0;
    }

    /// The colour a player has after any swaps.
    pub fn current_order(&self, player: usize) -> usize {
        self.order.get(player).copied().unwrap_or(player)
    }

    /// The player who now has a colour.
    pub fn original_order(&self, colour: usize) -> Option<usize> {
        self.order.iter().skip(1).position(|&c| c == colour).map(|i| i + 1)
    }

    /// Java's `playerToAgent`.
    pub fn agent(&self, player: usize) -> Option<usize> {
        match self.order.get(player) {
            Some(&colour) if colour != player => self.original_order(player),
            _ => Some(player),
        }
    }

    /// Exchanges the colours of two players.
    pub fn swap_order(&mut self, first: usize, second: usize) {
        // Java uses entry 0 for a colour it cannot find.
        let find = |colour| self.original_order(colour).unwrap_or(0);
        let (a, b) = (find(first), find(second));
        Arc::make_mut(&mut self.order).swap(a, b);
    }

    /// Whether any player has swapped colours.
    pub fn order_has_changed(&self) -> bool {
        self.order.iter().enumerate().skip(1).any(|(p, &colour)| p != colour)
    }

    /// The team a player is in, in games with teams.
    pub fn team(&self, player: usize) -> Option<usize> {
        self.teams.as_ref()?.get(player).copied()
    }

    /// Moves a player to a team.
    pub fn set_team(&mut self, player: usize, team: usize) {
        if let Some(slot) =
            self.teams.as_mut().and_then(|teams| Arc::make_mut(teams).get_mut(player))
        {
            *slot = team.min(MAX_PLAYERS);
        }
    }

    /// The value set for a player, or -1.
    pub fn value(&self, player: usize) -> i32 {
        self.values.get(player).copied().unwrap_or(-1)
    }

    /// Sets a value for a player.
    pub fn set_value(&mut self, player: usize, value: i32) {
        if let Some(slot) = Arc::make_mut(&mut self.values).get_mut(player) {
            *slot = value;
        }
    }

    /// The amount a player has bet.
    pub fn amount(&self, player: usize) -> i32 {
        self.amounts.get(player).copied().unwrap_or(0)
    }

    /// Sets a player's amount, in games with bets.
    pub fn set_amount(&mut self, player: usize, amount: i32) {
        if let Some(slot) = Arc::make_mut(&mut self.amounts).get_mut(player).filter(|_| player > 0)
        {
            *slot = amount;
        }
    }

    /// The phase a player is in.
    pub fn phase(&self, player: usize) -> usize {
        self.phases.get(player).copied().unwrap_or(0)
    }

    /// Moves a player to a phase.
    pub fn set_phase(&mut self, player: usize, phase: usize) {
        if self.phases.get(player).is_some_and(|&old| old != phase)
            && let Some(slot) = Arc::make_mut(&mut self.phases).get_mut(player)
        {
            *slot = phase;
        }
    }
}
