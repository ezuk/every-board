//! What each action does to a game in progress.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::{Effect, Log, Move, Place, Standing};
use crate::region::Region;
use crate::site::{OFF, SiteType};
use crate::state::{Change, Container, Piece, Secret, Small, State, domino_cells};

/// Everything that changes during a game. A clone is an independent copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Play {
    /// What is where, and whose turn it is.
    pub state: State,
    /// Results so far.
    pub standing: Standing,
    /// Every move, those of the setup included.
    pub moves: Log<Arc<Move>>,
    /// How many of the moves belong to the setup.
    pub setup_moves: usize,
    /// Keys of earlier positions, as far as the rules need them.
    pub positions: Log<u64>,
    /// Keys of the positions of this turn, as far as the rules need them.
    pub turn_positions: Vec<u64>,
    /// How the match stood before this round, if the game is part of one.
    pub tally: Option<Arc<Tally>>,
    /// The board sites on which each component stood after the setup, by component.
    pub start_sites: Arc<Vec<Region>>,
    /// What the pieces of each component carried after the setup, by component.
    pub start_numbers: Arc<Vec<StartNumbers>>,
    /// The sites whose values a deduction puzzle asks for.
    pub variables: Arc<[i32]>,
    /// Costs that the rules have given to parts of the board.
    pub costs: Arc<BTreeMap<(SiteType, i32), i32>>,
    /// Phases that the rules have given to parts of the board.
    pub phases: Arc<BTreeMap<(SiteType, i32), i32>>,
}

/// The different numbers that the pieces of one component carried after the setup. There are none if
/// it had no pieces then.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartNumbers {
    /// Their local states.
    pub states: BTreeSet<i32>,
    /// Their values.
    pub values: BTreeSet<i32>,
}

/// How a match stands between two rounds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// How many rounds are over.
    pub rounds: usize,
    /// The score of each player. Nobody comes first.
    pub scores: Vec<i32>,
}

/// The dice of a game, as far as changes need to know them.
#[derive(Clone, Debug, Default)]
pub struct DiceSet {
    /// The container of each hand of dice.
    pub containers: Vec<usize>,
    /// How many faces the dice of each hand have.
    pub sides: Vec<i32>,
    /// The faces of each component. Empty for anything but a die.
    pub faces: Vec<Vec<i32>>,
}

/// A number as an index. Negative numbers become an index that nothing has.
pub(super) fn index(number: i32) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}

/// What it takes to go back to an earlier point of a game.
#[derive(Debug)]
pub(crate) struct Before {
    pub(super) state: Small,
    pub(super) standing: Standing,
    moves: usize,
    positions: usize,
    turn_positions: Vec<u64>,
}

impl Play {
    /// Starts to remember what is overwritten.
    pub(crate) fn begin(&mut self) -> Before {
        let Self {
            state,
            standing,
            moves,
            positions,
            turn_positions,
            // Only the start of a game writes these.
            setup_moves: _,
            tally: _,
            start_sites: _,
            start_numbers: _,
            variables: _,
            costs: _,
            phases: _,
        } = self;
        Before {
            state: state.begin(),
            standing: standing.clone(),
            moves: moves.len(),
            positions: positions.len(),
            turn_positions: turn_positions.clone(),
        }
    }

    /// Puts the game back as it was at the last [`begin`](Self::begin).
    pub(crate) fn back(&mut self, before: Before) {
        self.state.back(before.state);
        self.standing = before.standing;
        self.moves.cut(before.moves);
        self.positions.cut(before.positions);
        self.turn_positions = before.turn_positions;
    }

    /// A game where nothing has happened yet.
    pub fn new(state: State) -> Self {
        let players = state.layout().features().players;
        Self {
            state,
            standing: Standing::new(players),
            moves: Log::default(),
            setup_moves: 0,
            positions: Log::default(),
            turn_positions: vec![],
            tally: None,
            start_sites: Arc::default(),
            start_numbers: Arc::default(),
            variables: Arc::default(),
            costs: Arc::default(),
            phases: Arc::default(),
        }
    }

    /// The site that the last move went to, or [`OFF`].
    pub fn last_to(&self) -> i32 {
        self.moves.last().map_or(OFF, |m| m.to)
    }

    /// What it costs to be on a site.
    pub fn cost(&self, kind: SiteType, site: i32) -> i32 {
        self.costs.get(&(kind, site)).copied().unwrap_or(0)
    }

    /// The phase that the setup has given to a site, if any.
    pub fn phase(&self, kind: SiteType, site: i32) -> Option<i32> {
        self.phases.get(&(kind, site)).copied()
    }

    /// How many moves have been made since the setup.
    pub fn move_number(&self) -> usize {
        self.moves.len().saturating_sub(self.setup_moves)
    }

    /// Makes one change.
    pub fn change(&mut self, effect: &Effect, dice: &DiceSet) {
        let move_number = self.move_number();
        let state = &mut self.state;
        match *effect {
            Effect::Moves(ref inner) => {
                inner.actions.iter().for_each(|action| self.change(&action.effect, dice));
            }

            Effect::Shift(ref shift) => state.shift(shift),
            Effect::ShiftCount { from, to, count } => state.shift_count(from, to, count),
            Effect::ShiftLevels { from, to, levels } => state.shift_levels(from, to, levels),
            Effect::Copy(ref shift) => state.copy(shift),
            Effect::Add { at, what, count, state: local, rotation, value, .. } => {
                let who = state.layout().owner(what);
                state.put(at, Change { who, what, count, state: local, rotation, value });
            }
            Effect::Insert { at, what, state: local } => state.put_between(at, what, local),
            Effect::Remove(at) => state.take(at),
            Effect::RemoveLater { site, .. } => state.memory.add_to_remove(site),
            Effect::Promote { at, what } => state.promote(at, what),
            Effect::Select { .. } | Effect::Pass { .. } | Effect::NextInstance => {}

            Effect::SetState { at, state: local } => state.set_state(at, local),
            Effect::SetValue { at, value } => state.set_value(at, value),
            Effect::SetRotation { at, rotation } => {
                state.set_by_number(at, Change { rotation, ..Change::KEEP });
            }
            Effect::SetCount { at, what, count } => state.set_count(at, what, count),
            Effect::SetCost { at, cost } => {
                Arc::make_mut(&mut self.costs).insert((at.kind, at.site), cost);
            }
            Effect::SetPhase { at, phase } => {
                Arc::make_mut(&mut self.phases).insert((at.kind, at.site), phase);
            }
            Effect::Hide { secret, at, player, hidden } => state.hide(secret, at, player, hidden),

            Effect::Solve { at, value } => {
                state.variables(|board| board.decide(at.kind, at.site, value));
            }
            Effect::Toggle { at, value } => {
                state.variables(|board| board.toggle(at.kind, at.site, value));
            }
            Effect::Reset { at, values } => {
                state.variables(|board| board.reset_variable(at.kind, at.site, values));
            }

            Effect::Note { ref message, player } => {
                let number = u32::try_from(move_number).unwrap_or(u32::MAX);
                state.memory.add_note(number, index(player), message);
            }
            Effect::Propose { number, .. } => state.memory.propositions.push(number),
            Effect::Vote { number, .. } => state.vote(number),
            Effect::Bet { player, amount } | Effect::SetAmount { player, amount } => {
                state.players.set_amount(index(player), amount);
            }
            Effect::SwapPlayers { first, second } => {
                state.players.swap_order(index(first), index(second));
            }

            Effect::SetNextPlayer(player) => state.turn.next = index(player.max(0)),
            Effect::SetCounter(counter) => state.turn.counter = counter,
            Effect::SetTemp(value) => state.set_temp(value),
            Effect::SetPot(pot) => state.pot = pot,
            Effect::SetPending(value) => state.pending.set(value),
            Effect::SetTrump(suit) => state.trump = suit,
            Effect::SetScore { player, score, add } => {
                if let Some(total) = Arc::make_mut(&mut self.standing.scores).get_mut(index(player))
                {
                    *total = if add { total.wrapping_add(score) } else { score };
                }
            }
            Effect::SetPlayerValue { player, value } => {
                state.players.set_value(index(player), value);
            }
            Effect::JoinTeam { team, player } => state.players.set_team(index(player), index(team)),
            Effect::SetVar { ref name, value } => state.memory.set_named_value(name, value),
            Effect::Remember { ref name, value } => state.memory.remember(name.as_deref(), value),
            Effect::Forget { ref name, value } => state.memory.forget(name.as_deref(), value),
            Effect::StorePosition => state.store_position(),
            Effect::Trigger { player, .. } => state.players.set_triggered(index(player), true),

            Effect::RollDie { site, state: face } => state.roll(site, face, dice),
            Effect::UseDie { hand, die, .. } => {
                let hand = state.dice.current.get_mut(index(hand));
                if let Some(face) = hand.and_then(|hand| hand.get_mut(index(die))) {
                    *face = 0;
                }
            }
            Effect::SetDiceEqual(equal) => {
                state.dice.all_equal = equal;
                state.dice.sum = state.dice.current.iter().map(|hand| hand.iter().sum()).collect();
            }
        }
    }
}

impl State {
    /// The container that holds a place.
    pub(super) fn at_place(&self, at: Place) -> Option<&Container> {
        self.container(self.container_index(at.kind, at.site))
    }

    /// The container that holds a place, to change it.
    pub(super) fn at_place_mut(&mut self, at: Place) -> Option<&mut Container> {
        self.container_mut(self.container_index(at.kind, at.site))
    }

    /// The place that has this number, whatever kind of site a rule calls it. Java finds the
    /// container for many changes in this way.
    pub(super) fn by_number(&self, at: Place) -> Place {
        Place { kind: self.layout().kind_at(at.kind, at.site), ..at }
    }

    /// Writes some fields of the place that has this number. Java's stacks in a hand leave out a
    /// change that names a vertex or an edge.
    pub(super) fn set_by_number(&mut self, at: Place, change: Change) {
        let held = self.by_number(at);
        if held.kind == at.kind || !self.layout().is_stacking() {
            self.set(held, change);
        }
    }

    /// Writes some fields of a site.
    pub(super) fn set(&mut self, at: Place, change: Change) {
        if let Some(container) = self.at_place_mut(at) {
            container.set_site(at.kind, at.site, change);
        }
    }

    /// Records whether a site is empty.
    pub(super) fn set_empty(&mut self, at: Place, empty: bool) {
        if let Some(container) = self.at_place_mut(at) {
            container.set_empty(at.kind, at.site, empty);
        }
    }

    /// Changes the variables of a puzzle, which are all on the board.
    fn variables(&mut self, change: impl FnOnce(&mut Container)) {
        if let Some(board) = self.container_mut(0) {
            change(board);
        }
    }

    /// How many sites of a kind the board has.
    pub(crate) fn board_sites(&self, kind: SiteType) -> usize {
        let features = self.layout().features();
        match kind {
            SiteType::Cell => features.cells,
            SiteType::Vertex => features.vertices,
            SiteType::Edge => features.edges,
        }
    }

    /// Says exactly where a piece will end up: on top of the stack, and in a hand when the board has
    /// no site with that number.
    pub(crate) fn settle(&self, effect: &mut Effect) {
        let on_top = matches!(effect, Effect::Add { .. }) && self.layout().is_stacking();
        let (Effect::Add { at, .. } | Effect::Insert { at, .. } | Effect::SetCount { at, .. }) =
            effect
        else {
            return;
        };
        if at.site < 0 {
            return;
        }
        *at = self.on_board_or_cell(*at);
        if on_top {
            at.level = self.stack_size(at.kind, at.site) as i32;
        }
    }

    /// A place on the board, or the cell with that number if the board has no such site.
    pub(super) fn on_board_or_cell(&self, at: Place) -> Place {
        let beyond = usize::try_from(at.site).is_ok_and(|site| site >= self.board_sites(at.kind));
        Place { kind: if beyond { SiteType::Cell } else { at.kind }, ..at }
    }

    /// Puts a piece on a site.
    fn put(&mut self, at: Place, piece: Change) {
        if at.site < 0 {
            return;
        }
        let at = self.on_board_or_cell(at);
        let Change { who, what, count, state, rotation, value } = piece;
        if self.layout().is_stacking() {
            if [state, rotation, value] == [OFF; 3] {
                if let Some(container) = self.at_place_mut(at) {
                    container.add(at.kind, at.site, what, who);
                }
            } else {
                let [state, rotation, value] = [state, rotation, value].map(|n| n.max(0));
                self.push(at, Piece { what, who, state, rotation, value });
            }
            self.set_empty(at, false);
            self.own(what, at, self.stack_size(at.kind, at.site) as i32 - 1);
            self.enter_tracks(what, at.site, count);
        }
        // Java goes on to do this for stacks too.
        if self.what(at.kind, at.site) == 0 {
            // Java gives every new piece of a domino game the value 1.
            let large = &self.layout().features().large;
            let (dominoes, is_domino) = (large.has_dominoes(), large.domino(what).is_some());
            self.set(at, Change { value: if dominoes { 1 } else { value }, ..piece });
            self.own(what, at, 0);
            if is_domino {
                self.memory.dominoes.retain(|&other| other != what);
            }
            self.put_large(at, what, state);
        } else {
            let before = self.count(at.kind, at.site);
            let count =
                if self.layout().requires_count() { before.saturating_add(count) } else { 1 };
            self.set(at, Change { who: OFF, what: OFF, count, ..piece });
        }
        self.enter_tracks(what, at.site, count);
    }

    /// Marks the other cells of a large piece that has been put on the board.
    fn put_large(&mut self, at: Place, what: i32, state: i32) {
        let large = &self.layout().features().large;
        let Some(cells) = large.covers(what, at.site, state) else { return };
        let domino = large.domino(what).is_some();
        if self.layout().container_of(at.site) != 0 {
            return;
        }
        self.cover(0, what, &cells, 1, true);
        if let (true, Some(board)) = (domino, self.container_mut(0)) {
            domino_cells(&cells).into_iter().for_each(|cell| board.set_playable(cell, false));
        }
    }

    /// Puts a piece into a stack, below the pieces from its level upwards.
    fn put_between(&mut self, at: Place, what: i32, state: i32) {
        let at = self.on_board_or_cell(at);
        let who = self.layout().owner(what);
        let piece = Piece { what, who, state, rotation: OFF, value: OFF };
        let level = usize::try_from(at.level).unwrap_or(0);
        if level == self.stack_size(at.kind, at.site) {
            self.insert(at, level, piece);
            self.set_empty(at, false);
            self.own(what, at, self.stack_size(at.kind, at.site) as i32 - 1);
        } else {
            self.raise_owned(at, level, false);
            self.insert(at, level, piece);
            self.own(what, at, level as i32);
        }
        self.enter_tracks(what, at.site, 1);
    }

    /// Takes a piece away.
    fn take(&mut self, at: Place) {
        let held = self.by_number(at);
        let what = self.take_level(held);
        let left = self.stack_size(held.kind, held.site);
        if self.layout().is_stacking() {
            if what > 0 {
                self.disown_level(what, at, if at.level < 0 { left as i32 } else { at.level });
            }
            if left == 0 {
                self.set_empty(held, true);
            }
        } else if what > 0 {
            self.disown(what, at);
        }
        self.leave_tracks(what, at.site);
    }

    /// Turns a piece into another component.
    fn promote(&mut self, at: Place, what: i32) {
        let level = usize::try_from(at.level).ok();
        let old = match level {
            Some(level) => self.what_at(at.kind, at.site, level),
            None => self.what(at.kind, at.site),
        };
        let owned = |state: &Self, what| state.layout().owner(what) != 0;
        // Java gives no owner to a piece that replaces nothing.
        let who = if old < 1 { 0 } else { self.layout().owner(what) };
        if !self.layout().is_stacking() {
            if owned(self, old) {
                self.disown(old, at);
            }
            self.take_all(at);
            self.set(at, Change { who, what, count: 1, ..Change::KEEP });
            if owned(self, what) {
                self.own(what, at, 0);
            }
            return;
        }
        let left = self.replace(at, what);
        let listed = if level.is_some() { at.level } else { left as i32 };
        // A piece that stood alone stays on its old owner's list.
        if left != 0 && owned(self, old) {
            self.disown_level(old, at, listed);
        }
        if owned(self, what) {
            self.own(what, at, listed);
        }
    }

    /// Takes a piece out of a stack and puts another one on top. Returns the height in between.
    pub(super) fn replace(&mut self, at: Place, what: i32) -> usize {
        if let Some(container) = self.at_place_mut(at) {
            match usize::try_from(at.level) {
                Ok(level) => container.remove_shifting(at.site, level),
                Err(_) => container.remove(at.kind, at.site),
            };
        }
        let left = self.stack_size(at.kind, at.site);
        let who = self.layout().owner(what);
        // Java names the cell with this number here, whatever the kind of site.
        let cell = Place { kind: SiteType::Cell, ..at };
        if left == 0 {
            self.set_empty(cell, true);
        }
        if let Some(container) = self.at_place_mut(at) {
            container.add(at.kind, at.site, what, who);
        }
        self.set_empty(cell, false);
        left
    }

    /// The level to change, if this game stacks and the action names a level.
    pub(super) fn named_level(&self, at: Place) -> Option<usize> {
        usize::try_from(at.level).ok().filter(|_| self.layout().is_stacking())
    }

    pub(super) fn set_state(&mut self, at: Place, state: i32) {
        if let Some(level) = self.named_level(at) {
            if level < self.stack_size(at.kind, at.site) {
                let piece = self.piece_at(at, level);
                self.take_level(at);
                self.insert(at, level, Piece { state, ..piece });
            }
            return;
        }
        let (first, sites) = self.sites_around(at);
        if index(at.site) < first + sites {
            self.set(at, Change { state, ..Change::KEEP });
        }
    }

    /// The first site of the container that holds a place, and how many sites of that kind it has.
    pub(super) fn sites_around(&self, at: Place) -> (usize, usize) {
        let container = self.container_index(at.kind, at.site);
        match self.layout().features().containers.get(container) {
            Some(shape) if container > 0 => (shape.first_site, shape.sites),
            _ => (0, self.board_sites(at.kind)),
        }
    }

    pub(super) fn set_value(&mut self, at: Place, value: i32) {
        let Some(level) = self.named_level(at) else {
            return self.set_by_number(at, Change { value, ..Change::KEEP });
        };
        let at = self.by_number(at);
        if level < self.stack_size(at.kind, at.site) {
            let piece = self.piece_at(at, level);
            if let Some(container) = self.at_place_mut(at) {
                container.remove_shifting(at.site, level);
            }
            self.insert(at, level, Piece { value, ..piece });
        }
    }

    pub(super) fn set_count(&mut self, at: Place, what: i32, count: i32) {
        let at = self.on_board_or_cell(at);
        if count > 0 {
            if self.count(at.kind, at.site) == 0 {
                self.own(what, at, 0);
            }
            self.set(at, Change { what, count, ..Change::KEEP });
        } else {
            let what = self.take_all(at);
            if what > 0 {
                self.disown(what, at);
            }
            self.leave_tracks(what, at.site);
        }
    }

    pub(super) fn hide(&mut self, secret: Secret, at: Place, player: i32, hidden: bool) {
        let level = usize::try_from(at.level).unwrap_or(0);
        let at = self.by_number(at);
        if let Some(container) = self.at_place_mut(at) {
            container.set_hidden(at.kind, at.site, level, index(player), secret, hidden);
        }
    }

    /// Counts a vote. Once everyone has voted, a majority decides.
    fn vote(&mut self, number: i32) {
        let players = self.layout().features().players;
        self.memory.votes.push(number);
        if self.memory.votes.len() != players {
            return;
        }
        let votes = std::mem::take(&mut self.memory.votes);
        let count = |choice: i32| votes.iter().filter(|&&vote| vote == choice).count();
        // The first of several equal choices counts.
        let most = votes.iter().rev().max_by_key(|&&vote| count(vote));
        if let Some(&choice) = most.filter(|&&choice| count(choice) > players / 2) {
            self.memory.decided = choice;
        }
        self.memory.propositions.clear();
    }

    /// Shows a face of a die.
    fn roll(&mut self, site: i32, face: i32, dice: &DiceSet) {
        let Ok(side) = usize::try_from(face) else { return };
        self.set(Place::new(SiteType::Cell, site), Change { state: face, ..Change::KEEP });
        let container = self.container_index(SiteType::Cell, site);
        let Some(hand) = dice.containers.iter().position(|&c| c == container) else { return };
        let first = self.layout().features().containers.get(container).map_or(0, |c| c.first_site);
        let what = index(self.what(SiteType::Cell, site));
        let shown = dice.faces.get(what).and_then(|faces| faces.get(side)).copied();
        let die = index(site).checked_sub(first);
        let slot = die.and_then(|die| self.dice.current.get_mut(hand)?.get_mut(die));
        if let (Some(slot), Some(shown)) = (slot, shown) {
            *slot = shown;
        }
    }

    /// Counts pieces that arrive on tracks from elsewhere.
    fn enter_tracks(&mut self, what: i32, site: i32, count: i32) {
        for track in 0..self.tracks.len() {
            if let Some(&position) = self.tracks.positions_of(track, site).first() {
                self.tracks.add(track, what, count, position);
            }
        }
    }

    /// Takes a piece off every position of its site. A count can go below zero, as in Java.
    fn leave_tracks(&mut self, what: i32, site: i32) {
        if what <= 0 {
            return;
        }
        for track in 0..self.tracks.len() {
            for position in self.tracks.positions_of(track, site).to_vec() {
                self.tracks.add(track, what, -1, position);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::Shift;
    use crate::state::{ContainerShape, Features, Flags, Layout, Location};

    /// Nine cells and a hand of two. Components 1 and 3 belong to player 1, and 2 to player 2.
    fn game(flags: Flags) -> Play {
        let features = Features {
            players: 2,
            containers: vec![
                ContainerShape { sites: 9, first_site: 0, hand: false },
                ContainerShape { sites: 2, first_site: 9, hand: true },
            ],
            cells: 9,
            total_default_sites: 11,
            owners: vec![0, 1, 2, 1],
            flags: Flags { cell: true, ..flags },
            max_count: 9,
            max_local_states: 4,
            max_rotations: 4,
            max_value: 1024,
            ..Features::default()
        };
        Play::new(State::new(Layout::new(features).expect("a small game").into()))
    }

    fn flat() -> Play {
        game(Flags { count: true, local_state: true, ..Flags::default() })
    }

    fn stacks() -> Play {
        game(Flags { stacking: true, local_state: true, ..Flags::default() })
    }

    fn cell(site: i32) -> Place {
        Place::new(SiteType::Cell, site)
    }

    fn level(site: i32, level: i32) -> Place {
        Place::at_level(SiteType::Cell, site, level)
    }

    impl Play {
        fn does(&mut self, effect: Effect) {
            self.change(&effect, &DiceSet::default());
        }

        fn adds(&mut self, site: i32, whats: &[i32]) {
            for &what in whats {
                let [state, rotation, value] = [OFF; 3];
                let at = cell(site);
                self.does(Effect::Add { at, what, count: 1, state, rotation, value, stack: false });
            }
        }

        fn stack(&self, site: i32) -> Vec<i32> {
            let size = self.state.stack_size(SiteType::Cell, site);
            (0..size).map(|level| self.state.what_at(SiteType::Cell, site, level)).collect()
        }

        fn listed(&self, player: usize, what: i32) -> Vec<(i32, i32)> {
            let locations = self.state.owned.locations(player, what);
            locations.iter().map(|&Location { site, level, .. }| (site, level)).collect()
        }
    }

    #[test]
    fn a_piece_captures_by_moving_onto_another() {
        let mut play = flat();
        play.adds(0, &[1]);
        play.adds(4, &[2]);
        play.does(Effect::SetState { at: cell(0), state: 2 });
        play.does(Effect::Shift(Shift::new(cell(0), cell(4))));
        let state = &play.state;
        assert_eq!((state.what(SiteType::Cell, 4), state.who(SiteType::Cell, 4)), (1, 1));
        assert_eq!(state.state(SiteType::Cell, 4), 2);
        assert!(state.is_empty(SiteType::Cell, 0) && !state.is_empty(SiteType::Cell, 4));
        assert_eq!((play.listed(1, 1), play.listed(2, 2)), (vec![(4, 0)], vec![]));
    }

    #[test]
    fn equal_pieces_are_counted_together() {
        let mut play = flat();
        play.adds(9, &[1, 1, 1]);
        assert_eq!(play.state.count(SiteType::Cell, 9), 3);
        play.does(Effect::Shift(Shift::new(cell(9), cell(3))));
        play.does(Effect::ShiftCount { from: cell(9), to: cell(3), count: 2 });
        assert_eq!(play.state.count(SiteType::Cell, 3), 3);
        assert!(play.state.is_empty(SiteType::Cell, 9));
        play.does(Effect::SetCount { at: cell(3), what: 1, count: 0 });
        assert!(play.state.is_empty(SiteType::Cell, 3));
    }

    #[test]
    fn stacks_move_whole_and_piece_by_piece() {
        let mut play = stacks();
        play.adds(0, &[1, 2, 3]);
        play.does(Effect::Shift(Shift::new(cell(0), cell(1))));
        assert_eq!((play.stack(0), play.stack(1)), (vec![1, 2], vec![3]));
        play.does(Effect::Shift(Shift { stack: true, ..Shift::new(cell(0), cell(1)) }));
        assert_eq!((play.stack(0), play.stack(1)), (vec![], vec![3, 1, 2]));
        assert_eq!((play.listed(1, 1), play.listed(2, 2)), (vec![(1, 1)], vec![(1, 2)]));
        assert!(play.state.is_empty(SiteType::Cell, 0));
        play.does(Effect::ShiftLevels { from: cell(1), to: cell(5), levels: 2 });
        assert_eq!((play.stack(1), play.stack(5)), (vec![3], vec![1, 2]));
        play.does(Effect::Remove(level(5, 0)));
        assert_eq!((play.stack(5), play.listed(2, 2)), (vec![2], vec![(5, 0)]));
    }

    #[test]
    fn a_stack_that_goes_below_a_level_is_turned_over() {
        let mut play = stacks();
        play.adds(0, &[1, 2]);
        play.adds(1, &[3]);
        let shift = Shift { stack: true, ..Shift::new(cell(0), level(1, 0)) };
        play.does(Effect::Shift(shift));
        assert_eq!(play.stack(1), [2, 1, 3]);
    }

    /// Checked by running Java.
    #[test]
    fn moving_below_a_stack_leaves_wrong_levels_as_in_java() {
        let mut play = stacks();
        play.adds(0, &[1, 1, 1]);
        play.adds(1, &[1]);
        play.does(Effect::Shift(Shift::new(level(1, 0), level(0, 0))));
        assert_eq!(play.stack(0), [1, 1, 1, 1]);
        let mut levels = play.listed(1, 1);
        levels.sort_unstable();
        assert_eq!(levels, [(0, 0), (0, 1), (0, 1), (0, 1)]);
    }

    #[test]
    fn inserting_below_a_stack_raises_the_others() {
        let mut play = stacks();
        play.adds(0, &[1, 1, 1]);
        play.does(Effect::Insert { at: level(0, 0), what: 1, state: OFF });
        assert_eq!(play.listed(1, 1), [(0, 3), (0, 2), (0, 1), (0, 0)]);
    }

    /// Checked by running Java.
    #[test]
    fn promoting_a_lone_piece_leaves_its_old_entry_as_in_java() {
        let mut play = stacks();
        play.adds(0, &[1]);
        play.does(Effect::Promote { at: cell(0), what: 3 });
        assert_eq!(play.stack(0), [3]);
        assert_eq!((play.listed(1, 1), play.listed(1, 3)), (vec![(0, 0)], vec![(0, 0)]));
    }

    #[test]
    fn a_majority_decides_a_vote() {
        let mut play = flat();
        let vote = |number| Effect::Vote { text: "".into(), number };
        play.does(vote(1));
        play.does(vote(2));
        assert_eq!((play.state.memory.decided, play.state.memory.votes.len()), (OFF, 0));
        play.does(vote(2));
        play.does(vote(2));
        assert_eq!(play.state.memory.decided, 2);
    }

    #[test]
    fn ignores_places_and_players_that_do_not_exist() {
        for mut play in [flat(), stacks()] {
            play.adds(0, &[1]);
            for site in [-5, OFF, 11, 40, i32::MAX] {
                let (here, gone) = (cell(0), cell(site));
                let (what, state, rotation, value) = (99, 7, 7, 7);
                play.does(Effect::Shift(Shift::new(gone, here)));
                play.does(Effect::Shift(Shift { stack: true, ..Shift::new(gone, here) }));
                play.does(Effect::ShiftCount { from: gone, to: gone, count: i32::MAX });
                play.does(Effect::ShiftLevels { from: gone, to: here, levels: site });
                play.does(Effect::Copy(Shift::new(gone, gone)));
                play.does(Effect::Add {
                    at: gone,
                    what,
                    count: 3,
                    state,
                    rotation,
                    value,
                    stack: true,
                });
                play.does(Effect::Insert { at: level(site, site), what, state });
                play.does(Effect::Remove(level(site, 3)));
                play.does(Effect::Promote { at: gone, what });
                play.does(Effect::SetState { at: gone, state });
                play.does(Effect::SetValue { at: level(site, 2), value });
                play.does(Effect::SetCount { at: gone, what, count: 5 });
                play.does(Effect::SetScore { player: site, score: 1, add: true });
                play.does(Effect::SetNextPlayer(site));
                play.does(Effect::JoinTeam { team: site, player: site });
                play.does(Effect::RollDie { site, state: site });
                play.does(Effect::UseDie { hand: site, die: site, site });
            }
        }
    }
}
