//! The changes of a move while it is being made.

use std::ptr;

use super::{Action, Effect, Notes};

/// What a move has changed so far, with everything inside of it and everything that follows from it.
pub(crate) struct Made<'a> {
    /// The changes, in order.
    pub(crate) actions: Vec<Action>,
    /// How to take them back, if somebody asks for that.
    pub(crate) notes: Option<&'a mut Notes>,
    /// Which actions added pieces, and where their changes are in the list.
    added: Vec<(*const Action, usize)>,
}

impl<'a> Made<'a> {
    /// Nothing yet, with room for some changes.
    pub(crate) fn new(room: usize, notes: Option<&'a mut Notes>) -> Self {
        Self { actions: Vec::with_capacity(room), notes, added: vec![] }
    }

    /// Lists what an action has just changed.
    ///
    /// In Java, moves that were joined share their actions. An action that adds a piece remembers the
    /// level, so the last level shows wherever the same action is listed.
    pub(crate) fn push(&mut self, action: &Action, changed: Action) {
        if matches!(changed.effect, Effect::Add { .. }) {
            let same = self.added.iter().filter(|(other, _)| ptr::eq(*other, action));
            same.for_each(|&(_, index)| self.actions[index].clone_from(&changed));
            self.added.push((action, self.actions.len()));
        }
        self.actions.push(changed);
    }

    /// Lists what `make` changes. The moves that it makes share nothing with later ones.
    pub(crate) fn apart(&mut self, make: impl FnOnce(&mut Self)) {
        let before = self.added.len();
        make(self);
        self.added.truncate(before);
    }
}
