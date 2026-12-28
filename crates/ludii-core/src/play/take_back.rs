//! Taking changes back as Java does.
//!
//! Java tries some moves out on the game itself, and then takes their changes back one by one. Not
//! every change is taken back in full, and a stack keeps traces of what lay on it. Whatever stays
//! is part of the game from then on.

use std::rc::Rc;

use super::change::{Before, index};
use super::{Effect, Place, Play, Shift};
use crate::site::{OFF, SiteType};
use crate::state::{Change, Piece, Secret, State};

/// Takes one change back.
type WayBack = Rc<dyn Fn(&mut State)>;

/// How to take back the changes of a move that is tried, once or several times.
///
/// An action of Java remembers what was there when it was made for the first time. When the same move
/// is tried again, that is what comes back, even if the try before has left something else there.
#[derive(Default)]
pub(crate) struct Notes {
    /// What takes back each change of this try.
    way_back: Vec<WayBack>,
    /// What takes back each of the actions that are the same in every try.
    first: Vec<WayBack>,
    /// How many of these actions have been made in this try.
    made: usize,
    /// Whether the next change is one of them, and not one of a rule that is worked out anew.
    pub(crate) lasting: bool,
}

impl Notes {
    /// Gets ready for another try of the same move.
    pub(crate) fn start(&mut self) {
        (self.made, self.lasting) = (0, true);
    }

    /// Notes how to take back a change that is about to be made.
    pub(crate) fn note(&mut self, state: &State, effect: &Effect) {
        let mut way_back = state.way_back(effect);
        if self.lasting {
            match self.first.get_mut(self.made) {
                Some(first) if state.clears_when_taken_back(effect) => *first = way_back.clone(),
                Some(first) => way_back = first.clone(),
                None => self.first.push(way_back.clone()),
            }
            self.made += 1;
        }
        self.way_back.push(way_back);
    }

    /// Adds changes that are taken back after all others, in the order in which they were made.
    pub(crate) fn put_last(&mut self, changes: Self) {
        self.way_back.splice(0..0, changes.way_back.into_iter().rev());
    }
}

/// Everything on one site.
struct Contents {
    at: Place,
    count: i32,
    pieces: Vec<Piece>,
    /// Whether each secret of each level is kept from each player.
    hidden: Vec<Effect>,
}

impl Play {
    /// Changes what there is to go back to, so that it keeps what Java does not restore when it takes
    /// a move back.
    pub(crate) fn keep_traces(&mut self, before: &mut Before, notes: &mut Notes) {
        let (state, small) = (&mut self.state, &mut before.state);
        state.forget_scores(&before.standing.scores, &self.standing.scores);
        state.pending.restore(&small.pending);
        if state.can_take_back() {
            state.memory.return_captures(&small.memory);
            notes.way_back.iter().rev().for_each(|step| step(state));
            state.keep_changes(small);
        }
        state.keep_marks(small);
        notes.way_back.clear();
    }
}

impl State {
    /// Whether single changes can be taken back here. Large pieces and puzzles are restored as they
    /// were.
    fn can_take_back(&self) -> bool {
        let features = self.layout().features();
        !features.large.any() && !features.flags.puzzle
    }

    /// Whether Java clears the site when it takes this change back, whatever was there. It does so once
    /// a piece has been added to an empty flat site.
    fn clears_when_taken_back(&self, effect: &Effect) -> bool {
        let Effect::Add { at, .. } = *effect else { return false };
        let at = self.on_board_or_cell(at);
        !self.layout().is_stacking() && self.what(at.kind, at.site) == 0
    }

    /// What takes a change back, to be asked for just before the change is made.
    fn way_back(&self, effect: &Effect) -> WayBack {
        match *effect {
            Effect::Shift(Shift { from, to, stack, .. })
                if stack || from.level != OFF || to.level != OFF =>
            {
                let (left, reached) = (self.levels(from), self.levels(to));
                Rc::new(move |state| state.shift_back(&left, &reached))
            }
            Effect::Shift(Shift { from, to, .. })
            | Effect::ShiftCount { from, to, .. }
            | Effect::ShiftLevels { from, to, .. } => {
                let (left, reached) = (self.contents(from), self.contents(to));
                Rc::new(move |state| state.shift_back(&left, &reached))
            }
            Effect::Add { at, .. } => {
                let at = self.on_board_or_cell(at);
                if self.clears_when_taken_back(effect) {
                    return Rc::new(move |state| {
                        state.take_all(at);
                        state.note_if_empty(at);
                    });
                }
                let before = self.contents(at);
                Rc::new(move |state| {
                    state.restore(&[&before]);
                    state.note_if_empty(before.at);
                })
            }
            Effect::Remove(at) => {
                let before = self.contents(self.by_number(at));
                Rc::new(move |state| {
                    state.restore(&[&before]);
                    state.note_if_taken(before.at);
                })
            }
            Effect::Insert { at, .. } => {
                let at = self.on_board_or_cell(at);
                Rc::new(move |state| {
                    state.take_level(at);
                    state.note_if_empty(at);
                })
            }
            Effect::Promote { at, .. } => {
                let old = usize::try_from(at.level).ok();
                let what = old.map(|level| self.what_at(at.kind, at.site, level));
                let what = what.unwrap_or_else(|| self.what(at.kind, at.site));
                let old = Piece { what, ..self.top(at) };
                Rc::new(move |state| state.demote(at, old))
            }
            Effect::Copy(Shift { to, .. }) => {
                let to = self.on_board_or_cell(to);
                Rc::new(move |state| state.take_copy(to))
            }
            Effect::SetState { at, .. } => {
                let old = self.named_piece(at).state;
                Rc::new(move |state| state.set_state_back(at, old))
            }
            Effect::SetValue { at, .. } => {
                let old = self.named_piece(self.by_number(at)).value;
                Rc::new(move |state| state.set_value(at, old))
            }
            Effect::RollDie { site, .. } => {
                let at = Place::new(SiteType::Cell, site);
                let state = self.state(at.kind, site);
                Rc::new(move |all| all.set(at, Change { state, ..Change::KEEP }))
            }
            Effect::SetRotation { at, .. } => {
                let rotation = self.top(self.by_number(at)).rotation;
                Rc::new(move |state| state.set_by_number(at, Change { rotation, ..Change::KEEP }))
            }
            // Java names the new component again.
            Effect::SetCount { at, what, .. } => {
                let at = self.on_board_or_cell(at);
                let old = self.count(at.kind, at.site);
                Rc::new(move |state| state.set_count(at, what, old))
            }
            Effect::Hide { secret, at, player, .. } => {
                let old = self.hides(secret, at, player);
                Rc::new(move |state| state.hide(secret, at, player, old))
            }
            Effect::Trigger { player, .. } => {
                Rc::new(move |state| state.players.set_triggered(index(player), false))
            }
            Effect::RemoveLater { site, .. } => Rc::new(move |state| state.memory.keep(site)),
            Effect::SetVar { ref name, .. } => {
                let (name, old) = (name.clone(), self.memory.named_value(name));
                Rc::new(move |state| state.memory.set_named_value_back(&name, old))
            }
            Effect::Remember { ref name, value } => {
                let name = name.clone();
                Rc::new(move |state| state.memory.forget(name.as_deref(), value))
            }
            Effect::Forget { ref name, value } => {
                let name = name.clone();
                Rc::new(move |state| state.memory.recall(name.as_deref(), value))
            }
            Effect::Propose { number, .. } => {
                Rc::new(move |state| state.memory.withdraw_proposition(number))
            }
            Effect::Vote { number, .. } => {
                let (votes, propositions) =
                    (self.memory.votes.clone(), self.memory.propositions.clone());
                Rc::new(move |state| {
                    if state.memory.votes.is_empty() {
                        state.memory.votes.clone_from(&votes);
                        state.memory.propositions.clone_from(&propositions);
                    } else {
                        state.memory.withdraw_vote(number);
                    }
                })
            }
            _ => Rc::new(|_| {}),
        }
    }

    /// Everything that is on a site now, except what the lower levels of a stack hide. Java forgets
    /// that for changes that name no level.
    fn contents(&self, at: Place) -> Contents {
        if !self.layout().is_stacking() {
            return self.contents_of(at, 1);
        }
        let mut found = self.levels(at);
        let top = found.pieces.len() as i32 - 1;
        for secret in &mut found.hidden {
            if let Effect::Hide { at, hidden, .. } = secret {
                *hidden &= at.level == top;
            }
        }
        found
    }

    /// Everything on each level of a site now. An empty site has none, not even a value.
    fn levels(&self, at: Place) -> Contents {
        self.contents_of(at, self.stack_size(at.kind, at.site))
    }

    fn contents_of(&self, at: Place, levels: usize) -> Contents {
        let mut hidden = vec![];
        if self.layout().features().flags.hidden {
            for level in 0..levels {
                let at = Place { level: level as i32, ..at };
                for player in 1..=self.layout().features().players as i32 {
                    for secret in Secret::ALL {
                        let kept = self.hides(secret, at, player);
                        hidden.push(Effect::Hide { secret, at, player, hidden: kept });
                    }
                }
            }
        }
        Contents {
            at,
            count: self.count(at.kind, at.site),
            pieces: (0..levels).map(|level| self.piece_at(at, level)).collect(),
            hidden,
        }
    }

    fn hides(&self, secret: Secret, at: Place, player: i32) -> bool {
        let level = usize::try_from(at.level).unwrap_or(0);
        let at = self.by_number(at);
        self.at_place(at).is_some_and(|container| {
            container.is_hidden(at.kind, at.site, level, index(player), secret)
        })
    }

    /// The piece on top of a site.
    fn top(&self, at: Place) -> Piece {
        Piece {
            what: self.what(at.kind, at.site),
            who: self.who(at.kind, at.site),
            state: self.state(at.kind, at.site),
            rotation: self.rotation(at.kind, at.site),
            value: self.value(at.kind, at.site),
        }
    }

    /// The piece at the level that an action names, or else the one on top.
    fn named_piece(&self, at: Place) -> Piece {
        match self.named_level(at) {
            Some(level) => self.piece_at(at, level),
            None => self.top(at),
        }
    }

    /// Takes everything off a site. The height says how many levels to take.
    fn clear(&mut self, at: Place, height: usize) {
        if self.layout().is_stacking() {
            for level in (0..height).rev() {
                self.take_level(Place { level: level as i32, ..at });
            }
        } else {
            self.take_all(at);
        }
    }

    /// Puts everything on a site again.
    fn refill(&mut self, before: &Contents) {
        let at = before.at;
        for &piece in &before.pieces {
            if self.layout().is_stacking() {
                self.push(at, piece);
            } else {
                let Piece { what, who, state, rotation, value } = piece;
                self.set(at, Change { who, what, count: before.count, state, rotation, value });
            }
        }
        for secret in &before.hidden {
            if let Effect::Hide { secret, at, player, hidden } = *secret {
                self.hide(secret, at, player, hidden);
            }
        }
    }

    /// Gives sites back what was on them. Stacks go one after the other, and flat sites are all
    /// cleared first.
    fn restore(&mut self, sites: &[&Contents]) {
        let heights: Vec<usize> =
            sites.iter().map(|site| self.stack_size(site.at.kind, site.at.site)).collect();
        if self.layout().is_stacking() {
            for (site, height) in sites.iter().zip(heights) {
                self.clear(site.at, height);
                self.refill(site);
            }
        } else {
            sites.iter().for_each(|site| self.clear(site.at, 1));
            sites.iter().for_each(|site| self.refill(site));
        }
    }

    fn shift_back(&mut self, left: &Contents, reached: &Contents) {
        self.restore(&[left, reached]);
        self.note_if_empty(reached.at);
        self.note_if_taken(left.at);
    }

    /// Lists a site as empty if nothing is there.
    fn note_if_empty(&mut self, at: Place) {
        if self.stack_size(at.kind, at.site) == 0 {
            self.set_empty(at, true);
        }
    }

    /// Lists a site as taken if something is there.
    fn note_if_taken(&mut self, at: Place) {
        if self.stack_size(at.kind, at.site) != 0 {
            self.set_empty(at, false);
        }
    }

    /// Turns a promoted piece back. There is only one of it then, and in a stack it goes on top.
    fn demote(&mut self, at: Place, old: Piece) {
        let Piece { what, state, rotation, value, .. } = old;
        if self.layout().is_stacking() {
            self.replace(at, what);
            return;
        }
        let who = if self.what(at.kind, at.site) < 1 { 0 } else { self.layout().owner(what) };
        self.take_all(at);
        self.set(at, Change { who, what, count: 1, state, rotation, value });
    }

    /// Takes a copy away. If there were several pieces, Java clears what else it knew about them.
    fn take_copy(&mut self, at: Place) {
        if self.layout().is_stacking() {
            let top = self.stack_size(at.kind, at.site) as i32 - 1;
            let level = if at.level == OFF { top } else { at.level };
            self.take_level(Place { level, ..at });
            self.note_if_empty(at);
            return;
        }
        let count = self.count(at.kind, at.site);
        if count <= 1 {
            self.take_all(at);
        } else {
            let count = if self.layout().requires_count() { count - 1 } else { 1 };
            self.set(at, Change { who: OFF, what: OFF, count, ..Change::CLEAR });
        }
    }

    /// Sets a local state back. Java leaves most hands out, because it compares the number of the site
    /// with the size of the hand.
    fn set_state_back(&mut self, at: Place, state: i32) {
        let (_, sites) = self.sites_around(at);
        let known = self.named_level(at).is_some() || index(at.site) < sites;
        if known {
            self.set_state(at, state);
        }
    }
}
