//! How pieces go from one place to another.
//!
//! The order of the steps follows Java, because the lists of owned pieces decide the order of later
//! moves.

use super::{Place, Shift};
use crate::site::{OFF, SiteType};
use crate::state::{Change, Location, Piece, Secret, State};

impl State {
    /// Moves a piece or a whole stack.
    pub(super) fn shift(&mut self, shift: &Shift) {
        let top = [shift.from.level, shift.to.level] == [OFF; 2];
        let covered = if top { self.large_cells(shift.from) } else { None };
        if shift.stack {
            self.shift_stack(shift);
        } else if covered.is_none() && self.layout().is_stacking() {
            self.shift_level(shift);
        } else {
            self.shift_flat(shift, covered);
        }
    }

    /// The cells that the piece on a site covers, if it covers several.
    fn large_cells(&self, at: Place) -> Option<Vec<i32>> {
        let (what, state) = (self.what(at.kind, at.site), self.state(at.kind, at.site));
        self.layout().features().large.covers(what, at.site, state)
    }

    /// Moves one piece where pieces do not stack. A large one leaves the cells that it `covered`.
    fn shift_flat(&mut self, shift: &Shift, covered: Option<Vec<i32>>) {
        let Shift { from, to, .. } = *shift;
        let what = self.what(from.kind, from.site);
        let count = self.count(from.kind, from.site);
        if what == 0 && count == 0 {
            return;
        }
        let given = |given: i32, kept: i32| if given == OFF { kept } else { given };
        let kept_state = if what == 0 { OFF } else { self.state(from.kind, from.site) };
        let state = given(shift.state, kept_state);
        let rotation = given(shift.rotation, self.rotation(from.kind, from.site));
        // Where dominoes form a line, Java writes this value for everything that moves.
        let lines = self.layout().features().large.line_of_play();
        let value = if lines { 1 } else { given(shift.value, self.value(from.kind, from.site)) };

        if count == 1 {
            self.take_all(from);
            self.disown(what, from);
            if let Some(cells) = &covered {
                self.uncover(self.container_index(from.kind, from.site), what, cells);
            }
        } else {
            let value = if lines { value } else { OFF };
            self.set(from, Change { count: count - 1, value, ..Change::KEEP });
        }

        // Java writes these before the piece itself, one at a time.
        self.set(to, Change { state, ..Change::KEEP });
        self.set(to, Change { rotation, ..Change::KEEP });
        self.set(to, Change { value, ..Change::KEEP });
        let there = self.what(to.kind, to.site);
        let counted = self.layout().requires_count();
        if there != 0 && (!counted || there != what) {
            self.disown(there, to);
        }
        let already = self.count(to.kind, to.site);
        if there == what && already > 0 {
            let count = if counted { already + 1 } else { 1 };
            self.set(to, Change { count, ..Change::KEEP });
        } else {
            let who = self.layout().owner(what);
            self.set(to, Change { who, what, count: 1, ..Change::KEEP });
        }
        let alone = self.count(to.kind, to.site) == 1;
        if alone {
            self.own(what, to, 0);
        }
        // Java forgets that the piece is large if others stay behind and it joins others.
        if covered.is_some() && (count == 1 || alone) {
            self.settle_large(what, to, shift.state);
        }
        self.follow_tracks(what, from.site, to.site, 1);
        if self.layout().features().flags.hidden {
            self.carry_secrets(from, to);
        }
    }

    /// Covers the cells of a large piece that has just arrived. They follow from the local state
    /// that the change names.
    fn settle_large(&mut self, what: i32, to: Place, state: i32) {
        let large = &self.layout().features().large;
        let lines = large.line_of_play();
        let cells = large.covers(what, to.site, state).unwrap_or_default();
        let container = self.container_index(to.kind, to.site);
        let each = if lines { what } else { 1 };
        self.cover(container, what, &cells, each, lines && container == 0);
        if lines && container == 0 {
            self.open_line_of_play(what, to.kind);
        }
    }

    /// What was hidden about a piece stays hidden where it arrives.
    fn carry_secrets(&mut self, from: Place, to: Place) {
        let left_empty = self.what(from.kind, from.site) == 0;
        for player in 1..=self.layout().features().players {
            for secret in Secret::ALL {
                let hidden = self.at_place(from).is_some_and(|container| {
                    container.is_hidden(from.kind, from.site, 0, player, secret)
                });
                if let Some(container) = self.at_place_mut(to) {
                    container.set_hidden(to.kind, to.site, 0, player, secret, hidden);
                }
                if left_empty && let Some(container) = self.at_place_mut(from) {
                    container.set_hidden(from.kind, from.site, 0, player, secret, false);
                }
            }
        }
    }

    /// Moves one piece of a stack.
    fn shift_level(&mut self, shift: &Shift) {
        let Shift { from, to, state, rotation, value, .. } = *shift;
        if from.site == to.site {
            return;
        }
        let mut piece = match usize::try_from(from.level) {
            Ok(level) => self.piece_at(from, level),
            Err(_) => Piece { what: self.what(from.kind, from.site), ..Piece::default() },
        };
        piece.who = self.layout().owner(piece.what);
        self.take_level(from);
        let left = self.stack_size(from.kind, from.site);
        if left == 0 {
            self.set_empty(from, true);
        }
        let what = piece.what;
        let given = Piece { state, rotation, value, ..piece };
        // Java's decks lose cards that are moved from the top.
        let keeps_top = !self.layout().features().flags.card;
        match (usize::try_from(from.level), usize::try_from(to.level)) {
            (Err(_), Err(_)) if keeps_top => {
                if let Some(container) = self.at_place_mut(to) {
                    container.add(to.kind, to.site, what, piece.who);
                }
            }
            (Err(_), Ok(level)) if keeps_top => self.insert(to, level, given),
            (Err(_), _) => {}
            (Ok(_), Err(_)) => {
                let or = |given: i32, kept: i32| if given == OFF { kept } else { given };
                let piece = Piece {
                    state: or(state, piece.state),
                    rotation: or(rotation, piece.rotation),
                    value: or(value, piece.value),
                    ..piece
                };
                self.push(to, piece);
            }
            (Ok(_), Ok(level)) => {
                self.raise_owned(to, level, true);
                // Java always inserts into the cells here.
                self.insert(Place { kind: SiteType::Cell, ..to }, level, given);
                self.own(what, to, to.level);
                self.set_empty(to, false);
                if self.layout().owner(what) != 0 {
                    self.disown_level(what, from, from.level);
                }
                return self.follow_tracks(what, from.site, to.site, 1);
            }
        }
        let height = self.stack_size(to.kind, to.site);
        if height > 0 {
            self.set_empty(to, false);
        }
        self.own(what, to, height as i32 - 1);
        let level = if from.level < 0 { left as i32 } else { from.level };
        self.disown_level(what, from, level);
        self.follow_tracks(what, from.site, to.site, 1);
    }

    /// Moves a whole stack. Java leaves the counts along tracks alone here.
    fn shift_stack(&mut self, shift: &Shift) {
        let Shift { from, to, state, rotation, value, .. } = *shift;
        if from.site == to.site {
            return;
        }
        let size = self.stack_size(from.kind, from.site);
        let pieces: Vec<Piece> = (0..size).map(|level| self.piece_at(from, level)).collect();
        for &piece in &pieces {
            match usize::try_from(to.level) {
                Ok(level) => self.insert(to, level, Piece { state, rotation, value, ..piece }),
                Err(_) => self.push(to, piece),
            }
        }
        for piece in &pieces {
            if self.layout().owner(piece.what) != 0 {
                self.disown(piece.what, from);
            }
        }
        if let Some(container) = self.at_place_mut(from) {
            container.remove_stack(from.kind, from.site);
        }
        self.set_empty(from, true);
        self.set_empty(to, false);
        let height = self.stack_size(to.kind, to.site);
        for level in height.saturating_sub(size)..height {
            let what = self.what_at(to.kind, to.site, level);
            if self.layout().owner(what) != 0 {
                self.own(what, to, level as i32);
            }
        }
    }

    /// Moves some of the pieces counted at a site.
    pub(super) fn shift_count(&mut self, from: Place, to: Place, count: i32) {
        let (left_at, put_at) = (self.by_number(from), self.by_number(to));
        let what = self.what(left_at.kind, from.site);
        let who = self.layout().owner(what);
        let left = self.count(left_at.kind, from.site).saturating_sub(count);
        if left <= 0 {
            self.take_all(left_at);
        } else {
            self.set_by_number(from, Change { count: left, ..Change::KEEP });
        }
        // Pieces that do not fit, or that meet another kind of piece, are gone.
        let already = self.count(put_at.kind, to.site);
        let most = i64::from(self.layout().features().max_count);
        if already == 0 {
            self.set_by_number(to, Change { who, what, count, ..Change::KEEP });
        } else if self.what(put_at.kind, to.site) == what
            && i64::from(already) + i64::from(count) <= most
        {
            self.set_by_number(to, Change { count: already + count, ..Change::KEEP });
        }
        // Java lists the pieces under the kinds of site that the rule names, even in a hand.
        if who != 0 {
            if self.count(left_at.kind, from.site) == 0 {
                self.disown(what, from);
            }
            self.own(what, to, 0);
        }
        self.follow_tracks(what, from.site, to.site, count);
    }

    /// Moves the top pieces of a stack, keeping their order.
    pub(super) fn shift_levels(&mut self, from: Place, to: Place, levels: i32) {
        let (left_at, put_at) = (self.by_number(from), self.by_number(to));
        let size = self.stack_size(left_at.kind, from.site);
        let Ok(levels) = usize::try_from(levels) else { return };
        if self.what(left_at.kind, from.site) == 0 || size < levels {
            return;
        }
        let mut taken = vec![];
        for level in (size - levels..size).rev() {
            let piece = self.piece_at(left_at, level);
            self.disown_level(piece.what, from, level as i32);
            self.take_all(left_at);
            taken.push(piece);
        }
        if self.stack_size(left_at.kind, from.site) == 0 {
            self.set_empty(left_at, true);
        }
        let height = self.stack_size(put_at.kind, to.site);
        for (piece, level) in taken.into_iter().rev().zip(height as i32..) {
            self.push(put_at, piece);
            self.own(piece.what, to, level);
        }
        if height == 0 && levels > 0 {
            self.set_empty(put_at, false);
        }
    }

    /// Puts a copy of a piece somewhere else, by moving it and putting it back.
    pub(super) fn copy(&mut self, shift: &Shift) {
        let Shift { from, to, state, rotation, value, .. } = *shift;
        let count = self.count(from.kind, from.site);
        self.shift(shift);
        let (what, who) = (self.what(to.kind, to.site), self.who(to.kind, to.site));
        if !self.layout().is_stacking() {
            let change = Change {
                who,
                what,
                count,
                state: self.state(to.kind, to.site),
                rotation: self.rotation(to.kind, to.site),
                value: self.value(to.kind, to.site),
            };
            self.set(from, change);
            return self.own(what, from, 0);
        }
        // Java compares the level with the height of the other stack.
        let height = self.stack_size(to.kind, to.site) as i32;
        match usize::try_from(from.level).ok().filter(|_| from.level != height) {
            Some(level) => {
                self.insert(from, level, Piece { what, who, state, rotation, value });
                self.own(what, from, from.level);
            }
            None => {
                if let Some(container) = self.at_place_mut(from) {
                    container.add(from.kind, from.site, what, who);
                }
                self.own(what, from, self.stack_size(from.kind, from.site) as i32 - 1);
            }
        }
    }

    /// Everything about one level of a stack.
    pub(super) fn piece_at(&self, at: Place, level: usize) -> Piece {
        Piece {
            what: self.what_at(at.kind, at.site, level),
            who: self.who_at(at.kind, at.site, level),
            state: self.state_at(at.kind, at.site, level),
            rotation: self.rotation_at(at.kind, at.site, level),
            value: self.value_at(at.kind, at.site, level),
        }
    }

    /// Takes the named level, or the top one. Returns the component.
    pub(super) fn take_level(&mut self, at: Place) -> i32 {
        let level = usize::try_from(at.level).ok();
        self.at_place_mut(at).map_or(0, |container| match level {
            Some(level) => container.remove_at(at.kind, at.site, level),
            None => container.remove(at.kind, at.site),
        })
    }

    /// Clears a flat site, or takes the top of a stack. Returns the component.
    pub(super) fn take_all(&mut self, at: Place) -> i32 {
        self.take_level(Place { level: OFF, ..at })
    }

    /// Puts a piece on top of a stack.
    pub(super) fn push(&mut self, at: Place, piece: Piece) {
        if let Some(container) = self.at_place_mut(at) {
            container.add_piece(at.kind, at.site, piece);
        }
    }

    /// Puts a piece in at a level of a stack.
    pub(super) fn insert(&mut self, at: Place, level: usize, piece: Piece) {
        if let Some(container) = self.at_place_mut(at) {
            container.insert(at.kind, at.site, level, piece);
        }
    }

    /// Lists the pieces from `level` upwards one level higher, to make room.
    ///
    /// With `lowering`, each step also lowers whatever is listed above it, pieces just raised
    /// included. Java does so in one of the two places that need this, and gets wrong levels.
    pub(super) fn raise_owned(&mut self, at: Place, level: usize, lowering: bool) {
        for above in (level..self.stack_size(at.kind, at.site)).rev() {
            let what = self.what_at(at.kind, at.site, above);
            let who = self.who_at(at.kind, at.site, above) as usize;
            let above = above as i32;
            if lowering {
                self.owned.remove_at(who, what, at.site, above, at.kind);
            } else {
                self.owned.remove_at_quietly(who, what, at.site, above, at.kind);
            }
            let location = Location { site: at.site, level: above + 1, kind: at.kind };
            self.owned.add(who, what, location);
        }
    }

    /// Lists a piece with its owner. Component 0 is not listed.
    pub(super) fn own(&mut self, what: i32, at: Place, level: i32) {
        if what != 0 {
            let owner = self.layout().owner(what) as usize;
            self.owned.add(owner, what, Location { site: at.site, level, kind: at.kind });
        }
    }

    /// Takes a component at a site off its owner's list.
    pub(super) fn disown(&mut self, what: i32, at: Place) {
        if what != 0 {
            let owner = self.layout().owner(what) as usize;
            self.owned.remove(owner, what, at.site, at.kind);
        }
    }

    /// Takes a component at one level off its owner's list and lowers those above.
    pub(super) fn disown_level(&mut self, what: i32, at: Place, level: i32) {
        if what != 0 {
            let owner = self.layout().owner(what) as usize;
            self.owned.remove_at(owner, what, at.site, level, at.kind);
        }
    }

    /// Keeps the counts along tracks up to date when pieces move.
    fn follow_tracks(&mut self, what: i32, from: i32, to: i32, count: i32) {
        if what == 0 {
            return;
        }
        for track in 0..self.tracks.len() {
            let starts = self.tracks.positions_of(track, from);
            let start = starts.iter().copied().find(|&p| self.tracks.count(track, what, p) > 0);
            let entered = starts.is_empty();
            let first = self.tracks.positions_of(track, to).first().copied();
            if let Some(start) = start {
                let ahead = self.tracks.positions_after(track, to, start).first().copied();
                self.tracks.add(track, what, -count, start);
                if let Some(end) = ahead.or(first) {
                    self.tracks.add(track, what, count, end);
                }
            } else if let Some(first) = first.filter(|_| entered) {
                // Java counts one piece here, even when several arrive.
                self.tracks.add(track, what, 1, first);
            }
        }
    }
}
