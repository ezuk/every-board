//! What a player can choose.

use std::sync::Arc;

use super::{Action, Effect, Place};
use crate::rules::Then;
use crate::site::OFF;

/// A list of changes that are made together.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    /// The changes, in order.
    pub actions: Vec<Action>,
    /// Rules for what follows once the changes have been made. A move that was made has none left.
    pub then: Vec<Arc<Then>>,
    /// The site that the rules see as its origin. It can differ from [`Move::chosen_from`].
    pub from: i32,
    /// The site that the rules see as its destination. It can differ from [`Move::chosen_to`].
    pub to: i32,
    /// Sites passed over on the way.
    pub between: Vec<i32>,
    /// The player who makes it, or 0 during the setup.
    pub mover: i32,
    /// The lowest level of a stack that it takes along.
    pub level_min: i32,
    /// The highest level of a stack that it takes along.
    pub level_max: i32,
    /// The local state it was generated for, or [`OFF`].
    pub state: i32,
    /// The board edge it draws, or [`OFF`].
    pub edge: i32,
    /// Whether going from `from` to `to` differs from going back.
    pub oriented: bool,
    /// How often the rule that made it lists it. Rules around that one then add to it as often.
    pub copies: u8,
    /// Whether the effect of an `(apply ...)` comes first. In Java that effect and the rest are then
    /// moves of their own inside this one.
    pub led: bool,
}

impl Default for Move {
    fn default() -> Self {
        Self {
            actions: vec![],
            then: vec![],
            from: 0,
            to: 0,
            between: vec![],
            mover: 0,
            level_min: 0,
            level_max: 0,
            state: OFF,
            edge: OFF,
            oriented: true,
            copies: 1,
            led: false,
        }
    }
}

impl Move {
    /// A move made of one action, between the places of that action.
    pub fn new(action: Action) -> Self {
        let (from, to) = (action.effect.from(), action.effect.to());
        Self { actions: vec![action], from, to, ..Self::default() }
    }

    /// A copy of everything but the changes and what follows from them.
    pub(crate) fn without_changes(&self) -> Self {
        Self { actions: vec![], then: vec![], between: self.between.clone(), led: false, ..*self }
    }

    /// The pass of a player who has no other move.
    pub fn forced_pass(mover: i32) -> Self {
        let pass = Effect::Pass { forced: true }.chosen();
        Self { from: OFF, to: OFF, mover, ..Self::new(pass) }
    }

    /// The moves of all players as one, made by nobody in particular. What follows from a move comes
    /// right after it, unless it waits for everyone.
    pub fn together(moves: Vec<&Self>, players: i32) -> Self {
        let waits = |then: &&Arc<Then>| then.after_everyone;
        let all = moves.iter().flat_map(|m| &m.then).filter(waits).cloned().collect();
        let part = |m: &Self| {
            let mut m = m.clone();
            m.then.retain(|then| !then.after_everyone);
            m.inside()
        };
        let actions = moves.into_iter().map(part).collect();
        Self { actions, then: all, mover: players + 1, ..Self::default() }
    }

    /// This move as one action of another one.
    pub(crate) fn inside(self) -> Action {
        let decision = self.decision().is_some();
        Action { effect: Effect::Moves(self.into()), decision }
    }

    /// The first action that the player chose.
    pub fn decision(&self) -> Option<&Action> {
        self.actions.iter().find(|action| action.decision)
    }

    /// Takes over the level that a piece was added on when the move was tried out. Java tries the
    /// move itself and not a copy.
    pub fn keep_level(&mut self, made: &Self) {
        let Some(Action { effect: added @ Effect::Add { .. }, .. }) = made.decision() else {
            return;
        };
        let Some(chosen) = self.actions.iter_mut().find(|action| action.decision) else {
            return;
        };
        match &mut chosen.effect {
            Effect::Moves(inner) if inner.chosen() != Some(added) => {
                Arc::make_mut(inner).keep_level(made);
            }
            effect @ Effect::Add { .. } => effect.clone_from(added),
            _ => {}
        }
    }

    /// What the player chose, within the moves that this one consists of.
    fn chosen(&self) -> Option<&Effect> {
        match &self.decision()?.effect {
            Effect::Moves(inner) => inner.chosen(),
            effect => Some(effect),
        }
    }

    /// The site that the player picked first, or [`OFF`].
    pub fn chosen_from(&self) -> i32 {
        self.decision().map_or(OFF, |action| action.effect.from())
    }

    /// The site that the player picked last, or [`OFF`].
    pub fn chosen_to(&self) -> i32 {
        self.decision().map_or(OFF, |action| action.effect.to())
    }

    /// Where the last change that names a site came from, or [`OFF`].
    pub fn final_from(&self) -> i32 {
        let sites = self.actions.iter().rev().map(|action| action.effect.from());
        sites.into_iter().find(|&site| site != OFF).unwrap_or(OFF)
    }

    /// Where the last change that names a site went to, or [`OFF`].
    pub fn final_to(&self) -> i32 {
        let sites = self.actions.iter().rev().map(|action| action.effect.to());
        sites.into_iter().find(|&site| site != OFF).unwrap_or(OFF)
    }

    /// The places that the player picked.
    pub fn chosen_places(&self) -> Option<(Place, Place)> {
        match &self.decision()?.effect {
            Effect::Moves(inner) => inner.chosen_places(),
            effect => effect.places(),
        }
    }

    /// The levels that the player picked. The ground stands for a level that the change leaves open.
    pub fn chosen_levels(&self) -> (i32, i32) {
        let Some(action) = self.decision() else { return (0, 0) };
        match (&action.effect, self.chosen_places()) {
            (Effect::Moves(inner), _) => inner.chosen_levels(),
            // Java tells what it worked out here, even if the stack is not that high.
            (Effect::ShiftLevels { from, to, .. }, _) => (from.level, to.level),
            (_, Some((from, to))) => (from.told_level(), to.told_level()),
            (_, None) => (0, 0),
        }
    }

    /// Marks every action of some moves as chosen by the player, or as a consequence. A part that
    /// several of them share stays shared, and the last of them decides about it.
    pub(crate) fn set_decisions(moves: &mut [Self], is_chosen: impl Fn(usize) -> bool) {
        let mut marked = vec![];
        for (index, m) in moves.iter_mut().enumerate().rev() {
            m.mark(is_chosen(index), &mut marked);
        }
    }

    /// Marks every action. `marked` has the shared parts that are done, before and after.
    fn mark(&mut self, decision: bool, marked: &mut Vec<(Arc<Self>, Arc<Self>)>) {
        for action in &mut self.actions {
            action.decision = decision;
            let Effect::Moves(part) = &mut action.effect else { continue };
            if let Some(part) = Arc::get_mut(part) {
                part.mark(decision, marked);
                continue;
            }
            let known = marked.iter().find(|(before, _)| Arc::ptr_eq(before, part));
            let after = known.map(|(_, after)| after.clone()).unwrap_or_else(|| {
                let mut after = Self::clone(part);
                after.mark(decision, marked);
                let after = Arc::new(after);
                marked.push((part.clone(), after.clone()));
                after
            });
            action.decision = after.decision().is_some();
            *part = after;
        }
    }

    /// Whether the player's choice comes down to passing.
    pub fn is_pass(&self) -> bool {
        self.is_only(|effect| matches!(effect, Effect::Pass { .. }))
    }

    /// Whether the player's choice comes down to swapping sides.
    pub fn is_swap(&self) -> bool {
        self.is_only(|effect| matches!(effect, Effect::SwapPlayers { .. }))
    }

    /// Whether some action has this effect and the player chose no other.
    fn is_only(&self, wanted: fn(&Effect) -> bool) -> bool {
        let has = |action: &Action| match &action.effect {
            Effect::Moves(inner) => inner.is_only(wanted),
            effect => wanted(effect),
        };
        self.actions.iter().any(has) && self.actions.iter().all(|a| !a.decision || has(a))
    }
}
