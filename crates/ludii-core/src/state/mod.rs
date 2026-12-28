//! What is where during a game: the pieces on every site and everything else that changes.
//!
//! [`Layout`] is made once from a game's [`Features`] and says how to store it. [`State`] is plain
//! data: cloning it gives an independent copy, and containers are copied only when one is written to.
//! Looking ahead changes it in place and then puts back what was overwritten.
//! The behaviour follows Java's `State` and container states, quirks included.
//!
//! No call here takes a work budget: none costs more than one walk over the whole position, and
//! sizes are limited when the layout is made. The rules that call them do the charging.

mod bits;
mod chunks;
mod container;
mod copy_on_write;
mod flat;
mod kept;
mod key;
mod large;
mod layout;
mod lists;
mod memory;
mod owned;
mod pending;
mod players;
mod puzzle;
mod site;
mod stacked;
#[cfg(test)]
mod tests;
mod tracks;
mod turn;

use std::sync::Arc;

pub use container::Container;
pub use copy_on_write::CopyOnWrite;
use kept::Rewind;
pub use large::LargePieces;
pub(crate) use large::domino_cells;
pub use layout::{
    ContainerShape, Features, Flags, Layout, MAX_COMPONENTS, MAX_PLAYERS, MAX_SITES, Ranges,
    Storage,
};
pub use memory::Memory;
pub use owned::{Location, Owned, Ownership};
pub use pending::Pending;
pub use players::Players;
pub use site::{Change, Piece, Secret, SiteType};
pub use tracks::Tracks;
pub use turn::{Dice, Turn};

/// The small parts of a state, which are copied whole to look ahead.
#[derive(Debug)]
pub(crate) struct Small {
    temp: i32,
    turn: Turn,
    players: CopyOnWrite<Players>,
    dice: CopyOnWrite<Dice>,
    pub(crate) pending: Pending,
    pub(crate) memory: CopyOnWrite<Memory>,
    pot: i32,
    trump: i32,
    key_slip: u64,
}

/// Everything that changes during a game.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    layout: Arc<Layout>,
    containers: Vec<Arc<Container>>,
    temp: i32,
    /// Where each player's pieces are.
    pub owned: Owned,
    /// Counts along looping tracks.
    pub tracks: Tracks,
    /// Turn order and counters.
    pub turn: Turn,
    /// Flags and values of the players.
    pub players: CopyOnWrite<Players>,
    /// Dice faces and totals.
    pub dice: CopyOnWrite<Dice>,
    /// Values waiting for the next move.
    pub pending: Pending,
    /// Remembered values, notes, votes and other lists.
    pub memory: CopyOnWrite<Memory>,
    /// Money in the pot.
    pub pot: i32,
    /// The trump suit, or -1.
    pub trump: i32,
    /// How far Java's key of the situation is off by now.
    key_slip: u64,
}

impl State {
    /// The empty position, before any start rule has run.
    pub fn new(layout: Arc<Layout>) -> Self {
        let features = &layout.features;
        let containers = layout.specs.iter().map(|spec| Arc::new(Container::new(spec.clone())));
        let dice = Dice {
            sum: vec![0; features.dice_hands.len()],
            current: features.dice_hands.iter().map(|&n| vec![0; n]).collect(),
            all_equal: false,
        };
        let mut state = Self {
            containers: containers.collect(),
            temp: -1,
            owned: Owned::new(layout.clone()),
            tracks: Tracks::new(layout.clone()),
            turn: Turn::first(features),
            players: Players::new(features).into(),
            dice: dice.into(),
            pending: Pending::new(features),
            memory: Memory::new(features).into(),
            pot: 0,
            trump: -1,
            key_slip: 0,
            layout,
        };
        state.open_centre();
        state.memory.dominoes = state.layout.features.large.pile().to_vec();
        state
    }

    /// A boardless game starts with its central cell playable.
    fn open_centre(&mut self) {
        let features = &self.layout.features;
        if let Some(centre) = features.centre.filter(|_| features.flags.boardless)
            && let Ok(centre) = i32::try_from(centre)
            && self.is_empty(SiteType::Cell, centre)
            && let Some(board) = self.container_mut(0)
        {
            board.set_playable(centre, true);
        }
    }

    /// Starts to remember what is overwritten.
    pub(crate) fn begin(&mut self) -> Small {
        self.each_list(&mut |list| list.begin());
        let Self {
            temp,
            turn,
            players,
            dice,
            pending,
            memory,
            pot,
            trump,
            key_slip,
            // These remember what is overwritten themselves, and the layout never changes.
            containers: _,
            owned: _,
            tracks: _,
            layout: _,
        } = self;
        Small {
            temp: *temp,
            turn: turn.clone(),
            players: players.clone(),
            dice: dice.clone(),
            pending: pending.clone(),
            memory: memory.clone(),
            pot: *pot,
            trump: *trump,
            key_slip: *key_slip,
        }
    }

    /// Puts everything back as it was at the last [`begin`](Self::begin).
    pub(crate) fn back(&mut self, small: Small) {
        self.each_list(&mut |list| list.back());
        self.temp = small.temp;
        self.turn = small.turn;
        self.players = small.players;
        self.dice = small.dice;
        self.pending = small.pending;
        self.memory = small.memory;
        self.pot = small.pot;
        self.trump = small.trump;
        self.key_slip = small.key_slip;
    }

    /// The lists that are too long to copy whole.
    fn each_list(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        self.each_container(act);
        self.owned.each_list(act);
        self.tracks.each_list(act);
    }

    fn each_container(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        self.containers.iter_mut().for_each(|c| Arc::make_mut(c).each_list(act));
    }

    /// The description of the storage.
    pub fn layout(&self) -> &Arc<Layout> {
        &self.layout
    }

    /// One container, by its number in the equipment.
    pub fn container(&self, index: usize) -> Option<&Container> {
        self.containers.get(index).map(Arc::as_ref)
    }

    /// One container, to change it. Copies it first if another state shares it.
    pub fn container_mut(&mut self, index: usize) -> Option<&mut Container> {
        self.containers.get_mut(index).map(Arc::make_mut)
    }

    /// The container of a site: cells may be in a hand, other sites are on the board.
    pub fn container_index(&self, kind: impl Into<Option<SiteType>>, site: i32) -> usize {
        match kind.into() {
            Some(SiteType::Cell) | None => self.layout.container_of(site),
            Some(_) => 0,
        }
    }

    fn at(&self, kind: Option<SiteType>, site: i32) -> Option<&Container> {
        self.container(self.container_index(kind, site))
    }

    /// The temporary value, or -1.
    pub fn temp(&self) -> i32 {
        self.temp
    }

    /// Sets the temporary value, within the range Java can hash.
    pub fn set_temp(&mut self, value: i32) {
        let features = &self.layout.features;
        let count = if self.layout.is_stacking() { 1 } else { features.max_count.max(1) };
        let highest = features.total_default_sites as i64 * i64::from(count) - 1;
        self.temp = value.clamp(-5, i32::try_from(highest).unwrap_or(i32::MAX));
    }

    /// Makes what is in the containers and lists now stay when it goes back.
    pub(crate) fn keep_changes(&mut self, before: &mut Small) {
        self.each_container(&mut |list| list.settle());
        before.players.triggered = self.players.triggered;
        before.memory.keep_changes(&mut self.memory);
    }

    /// Makes what trying a move has noted stay when it goes back.
    pub(crate) fn keep_marks(&mut self, before: &mut Small) {
        before.players.stalemated = self.players.stalemated;
        std::mem::swap(&mut before.pending, &mut self.pending);
        before.key_slip = self.key_slip;
    }

    /// Saves the current position's key, as the "store state" action does.
    pub fn store_position(&mut self) {
        self.memory.stored_key = self.positional_key();
    }
}

/// Getters on the state find the container from the site.
macro_rules! getters {
    ($($(#[$doc:meta])* $name:ident($($arg:ident: $type:ty),*) -> $result:ty = $none:expr;)*) => {
        impl State {
            $(
                $(#[$doc])*
                pub fn $name(
                    &self,
                    kind: impl Into<Option<SiteType>>,
                    site: i32,
                    $($arg: $type),*
                ) -> $result {
                    let kind = kind.into();
                    self.at(kind, site).map_or($none, |c| c.$name(kind, site, $($arg),*))
                }
            )*
        }
    };
}

getters! {
    /// The component on top of a site.
    what() -> i32 = 0;
    /// The owner of the piece on top of a site.
    who() -> i32 = 0;
    /// The number of pieces on a site.
    count() -> i32 = 0;
    /// The local state on top of a site.
    state() -> i32 = 0;
    /// The rotation on top of a site.
    rotation() -> i32 = 0;
    /// The piece value on top of a site.
    value() -> i32 = 0;
    /// The component at a level of a stack.
    what_at(level: usize) -> i32 = 0;
    /// The owner at a level of a stack.
    who_at(level: usize) -> i32 = 0;
    /// The local state at a level of a stack.
    state_at(level: usize) -> i32 = 0;
    /// The rotation at a level of a stack.
    rotation_at(level: usize) -> i32 = 0;
    /// The piece value at a level of a stack.
    value_at(level: usize) -> i32 = 0;
    /// The height of the stack on a site.
    stack_size() -> usize = 0;
    /// Whether a site is in the set of empty sites.
    is_empty() -> bool = false;
}
