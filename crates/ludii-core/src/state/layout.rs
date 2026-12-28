//! The part of the storage that never changes during a game.

use std::fmt;
use std::sync::Arc;

use super::large::LargePieces;
use super::owned::{Ownership, Slots};
use super::site::{Limits, SiteType};
use super::tracks::TrackSites;
use crate::error::{Error, ErrorKind, Stage};

/// Most players a game can have.
pub const MAX_PLAYERS: usize = 16;
/// Most sites of one type on a board, and most in all containers together.
pub const MAX_SITES: usize = 1 << 16;
/// Most containers.
const MAX_CONTAINERS: usize = 256;
/// Most sites to store. A hand in a graph game has its own copy of the board's vertices and edges.
const MAX_STORED_SITES: usize = 1 << 19;
/// Most components.
pub const MAX_COMPONENTS: usize = 1 << 12;
/// Most local states or rotations of a piece. Java cannot store more than this either.
const MAX_STATES: u32 = u16::MAX as u32 - 2;
/// Most values a puzzle variable can choose from.
const MAX_CHOICES: usize = 1 << 12;
/// Most values to store for all variables together.
const MAX_STORED_CHOICES: usize = 1 << 24;

/// Which of Java's `GameType` flags and predicates hold for a game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// Some rule or piece of equipment uses cells.
    pub cell: bool,
    /// Uses vertices.
    pub vertex: bool,
    /// Uses edges.
    pub edge: bool,
    /// Java's `Graph` flag, which some rules set on their own.
    pub graph: bool,
    /// Java's `Stacking` flag.
    pub stacking: bool,
    /// Uses cards.
    pub card: bool,
    /// The board asks for large stacks.
    pub large_stack: bool,
    /// Java's `Count` flag.
    pub count: bool,
    /// Uses local states, or has large pieces.
    pub local_state: bool,
    /// Uses rotations.
    pub rotation: bool,
    /// Uses piece values, or has dominoes.
    pub piece_value: bool,
    /// Has hidden information.
    pub hidden: bool,
    /// The board has no edge, and sites open up as pieces arrive.
    pub boardless: bool,
    /// A deduction puzzle.
    pub puzzle: bool,
    /// Uses pending values.
    pub pending: bool,
    /// Uses bets.
    pub bet: bool,
    /// Remembers the sites visited in a turn.
    pub visited: bool,
    /// Removes captured pieces at the end of a sequence.
    pub sequence_capture: bool,
    /// Uses votes.
    pub vote: bool,
    /// Uses named values.
    pub value_map: bool,
    /// Uses teams.
    pub team: bool,
    /// Uses named remembered values.
    pub remembering: bool,
    /// Scores are part of the situation.
    pub scores: bool,
    /// The game runs by itself, so that nobody is to move.
    pub simulation: bool,
}

/// A container as the equipment describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContainerShape {
    /// Java's `numSites`.
    pub sites: usize,
    /// The number of its first site.
    pub first_site: usize,
    /// Whether it is a hand, a dice bag or a deck.
    pub hand: bool,
}

/// The values a puzzle's variables range over, as (lowest, highest) for each site type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ranges {
    /// Range of cell variables.
    pub cell: (i32, i32),
    /// Range of vertex variables.
    pub vertex: (i32, i32),
    /// Range of edge variables.
    pub edge: (i32, i32),
}

impl Ranges {
    /// The range of one kind of variable.
    pub fn of(&self, kind: SiteType) -> (i32, i32) {
        match kind {
            SiteType::Cell => self.cell,
            SiteType::Vertex => self.vertex,
            SiteType::Edge => self.edge,
        }
    }
}

/// Everything about a game that decides how its position is stored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Features {
    /// Number of players.
    pub players: usize,
    /// The containers, board first.
    pub containers: Vec<ContainerShape>,
    /// Cells of the board.
    pub cells: usize,
    /// Vertices of the board.
    pub vertices: usize,
    /// Edges of the board.
    pub edges: usize,
    /// Java's `totalDefaultSites`.
    pub total_default_sites: usize,
    /// The owner of each component, starting with the empty component 0. A deduction puzzle's
    /// pieces count too, although Java drops them once the storage is made.
    pub owners: Vec<u8>,
    /// Flags and predicates.
    pub flags: Flags,
    /// Java's `maxCount`.
    pub max_count: u32,
    /// Java's `maximalLocalStates`.
    pub max_local_states: u32,
    /// Java's `maximalRotationStates`.
    pub max_rotations: u32,
    /// Java's `maximalValue`.
    pub max_value: u32,
    /// The neighbours of each board cell. Needed for boardless games only.
    pub adjacent: Vec<Vec<usize>>,
    /// The central cell, where a boardless game starts.
    pub centre: Option<usize>,
    /// The sites of each track in order. Empty unless some track loops back on itself.
    pub tracks: Vec<Vec<i32>>,
    /// The number of dice in each dice hand.
    pub dice_hands: Vec<usize>,
    /// The phase each player starts in, indexed by player. Empty without phases.
    pub phases: Vec<usize>,
    /// Variable ranges, for puzzles.
    pub ranges: Ranges,
    /// The pieces that cover several sites.
    pub large: LargePieces,
}

/// How one container stores its sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storage {
    /// One piece, or a pile of equal pieces, on each site.
    Flat,
    /// A stack of up to 31 pieces on each site.
    Stacks {
        /// Whether states, rotations and values are stored beside owners.
        full: bool,
    },
    /// A stack of any height on each site, for cards and large stacks.
    LargeStacks,
    /// A set of still possible values for each variable.
    Puzzle {
        /// Java's large variant, used when there are many values or components.
        large: bool,
    },
}

/// The fixed description of one container.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Spec {
    pub(crate) storage: Storage,
    /// Which site types have their own layer, indexed by [`SiteType`].
    pub(crate) layers: [bool; 3],
    /// Number of sites in each layer.
    pub(crate) lengths: [usize; 3],
    /// Number of sites that exist, and so start empty. Java keeps room for as many cells as the
    /// board has sites of its default type, even on a board without cells.
    pub(crate) existing: [usize; 3],
    /// Java's `numSites`, which for a board may count sites of another type.
    pub(crate) sites: usize,
    pub(crate) first_site: i32,
    pub(crate) hand: bool,
    pub(crate) players: usize,
    pub(crate) hidden: bool,
    pub(crate) limits: Limits,
    /// Whether the game is boardless, for its hands too.
    pub(crate) boardless: bool,
    /// Neighbours of each cell, on a boardless board.
    pub(crate) adjacent: Option<Vec<Vec<usize>>>,
    /// Number of values that each site type's variables start with, in a puzzle.
    pub(crate) choices: [usize; 3],
    /// Number of values that those variables have room for.
    pub(crate) room: [usize; 3],
}

/// The unchanging description of a game's storage, shared by all its states.
pub struct Layout {
    pub(crate) features: Features,
    pub(crate) specs: Vec<Arc<Spec>>,
    pub(crate) owned_rule: Ownership,
    pub(crate) slots: Slots,
    pub(crate) tracks: Vec<TrackSites>,
}

/// A layout is only equal to itself.
impl PartialEq for Layout {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

// Every position holds these, and those of a game without a board are long. So a position that is
// written out only names them.
impl fmt::Debug for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layout")
    }
}

impl fmt::Debug for Spec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Spec")
    }
}

fn too_large(what: &str) -> Error {
    Error::new(ErrorKind::TooLarge, Stage::Building, format!("Too many {what}"))
}

impl Layout {
    /// Works out how to store a game. Fails if the game is beyond the size limits.
    pub fn new(features: Features) -> Result<Self, Error> {
        check(&features)?;
        let specs: Vec<Spec> = (0..features.containers.len()).map(|i| spec(&features, i)).collect();
        check_storage(&specs)?;
        let specs = specs.into_iter().map(Arc::new).collect();
        let slots = Slots::new(features.players, &features.owners);
        let owned_rule = Ownership::choose(&features.flags, stacking(&features.flags), &slots);
        let tracks = features.tracks.iter().map(|sites| TrackSites::new(sites)).collect();
        Ok(Self { specs, owned_rule, slots, tracks, features })
    }

    /// The features the layout was made from.
    pub fn features(&self) -> &Features {
        &self.features
    }

    /// Whether pieces can be stacked.
    pub fn is_stacking(&self) -> bool {
        stacking(&self.features.flags)
    }

    /// Whether flat sites keep a count of their pieces.
    pub fn requires_count(&self) -> bool {
        requires_count(&self.features)
    }

    /// Whether the variables of a puzzle on this kind of site have only one value from the start.
    pub(crate) fn starts_settled(&self, kind: SiteType) -> bool {
        self.specs.first().is_some_and(|board| board.choices[kind.layer()] == 1)
    }

    /// Whether some player owns more than one kind of piece, or there are many kinds.
    pub fn requires_item_indices(&self) -> bool {
        requires_item_indices(&self.features)
    }

    /// How a container stores its sites.
    pub fn storage(&self, container: usize) -> Option<Storage> {
        self.specs.get(container).map(|spec| spec.storage)
    }

    /// The container that a cell number belongs to; the board if it belongs to none.
    pub fn container_of(&self, site: i32) -> usize {
        let inside = |c: &ContainerShape| {
            usize::try_from(site).is_ok_and(|s| s >= c.first_site && s - c.first_site < c.sites)
        };
        self.features.containers.iter().skip(1).position(inside).map_or(0, |i| i + 1)
    }

    /// The kind of a site that a rule names by number. Hands only have cells.
    pub fn kind_at(&self, kind: SiteType, site: i32) -> SiteType {
        if self.container_of(site) > 0 { SiteType::Cell } else { kind }
    }

    /// Which site types a container keeps separately, indexed by [`SiteType`].
    pub fn layers(&self, container: usize) -> Option<[bool; 3]> {
        self.specs.get(container).map(|spec| spec.layers)
    }

    /// How the lists of each player's pieces behave.
    pub fn ownership(&self) -> Ownership {
        self.owned_rule
    }

    /// The owner of a component; 0 for no component.
    pub fn owner(&self, what: i32) -> i32 {
        let owner = usize::try_from(what).ok().and_then(|w| self.features.owners.get(w));
        owner.copied().map_or(0, i32::from)
    }
}

fn check(features: &Features) -> Result<(), Error> {
    let sizes = [features.cells, features.vertices, features.edges, features.total_default_sites];
    if features.players > MAX_PLAYERS {
        return Err(too_large("players"));
    }
    if features.owners.len() > MAX_COMPONENTS {
        return Err(too_large("components"));
    }
    if features.max_local_states.max(features.max_rotations) > MAX_STATES {
        return Err(too_large("local states or rotations"));
    }
    if features.containers.len() > MAX_CONTAINERS {
        return Err(too_large("containers"));
    }
    let containers = features.containers.iter();
    let sites = containers.clone().fold(0_usize, |sum, c| sum.saturating_add(c.sites));
    let sizes = sizes.into_iter().chain(containers.map(|c| c.first_site)).chain([sites]);
    if sizes.max() > Some(MAX_SITES) {
        return Err(too_large("sites"));
    }
    let tracks: usize = features.tracks.iter().map(Vec::len).sum();
    if tracks > MAX_SITES || tracks.saturating_mul(features.owners.len()) > 1 << 22 {
        return Err(too_large("track positions"));
    }
    if features.dice_hands.iter().fold(0_usize, |a, &b| a.saturating_add(b)) > MAX_SITES {
        return Err(too_large("dice"));
    }
    if features.adjacent.iter().map(Vec::len).sum::<usize>() > 64 * MAX_SITES {
        return Err(too_large("neighbours"));
    }
    if features.flags.puzzle {
        let Ranges { cell, vertex, edge } = features.ranges;
        if [cell, vertex, edge].iter().any(|r| choices(r.0.min(0), r.1) > MAX_CHOICES) {
            return Err(too_large("puzzle values"));
        }
    }
    Ok(())
}

/// Limits the memory that one position takes.
fn check_storage(specs: &[Spec]) -> Result<(), Error> {
    let layers =
        || specs.iter().flat_map(|spec| (0..3).filter(|&i| spec.layers[i]).map(move |i| (spec, i)));
    if layers().map(|(spec, i)| spec.lengths[i]).sum::<usize>() > MAX_STORED_SITES {
        return Err(too_large("sites"));
    }
    if layers().map(|(spec, i)| spec.lengths[i] * spec.room[i]).sum::<usize>() > MAX_STORED_CHOICES
    {
        return Err(too_large("puzzle values"));
    }
    Ok(())
}

/// How many whole numbers there are from `low` to `high`.
fn choices(low: i32, high: i32) -> usize {
    let count = i64::from(high) - i64::from(low) + 1;
    usize::try_from(count.max(0)).unwrap_or(usize::MAX)
}

fn stacking(flags: &Flags) -> bool {
    flags.stacking || flags.card || flags.large_stack
}

fn requires_count(f: &Features) -> bool {
    !stacking(&f.flags) && (f.containers.iter().any(|c| c.hand) || f.flags.count)
}

fn requires_item_indices(f: &Features) -> bool {
    let owned = |p: usize| f.owners.iter().skip(1).filter(|&&o| usize::from(o) == p).count();
    f.players + 1 < f.owners.len() || (0..=f.players).any(|p| owned(p) > 1)
}

/// Follows `ContainerStateFactory`.
fn storage(f: &Features, hand: bool) -> (Storage, bool) {
    let flags = &f.flags;
    let graph = flags.graph && !hand;
    if flags.puzzle {
        let many = |(low, high): (i32, i32)| choices(low, high) > 31;
        // Java sizes vertex variables by the cell range here.
        let large = f.owners.len() > 31 || many(f.ranges.edge) || many(f.ranges.cell);
        return (Storage::Puzzle { large }, false);
    }
    if flags.card {
        return (Storage::LargeStacks, false);
    }
    if flags.large_stack {
        return (Storage::LargeStacks, graph);
    }
    if stacking(flags) {
        let full =
            hand || graph || flags.local_state || flags.piece_value || requires_item_indices(f);
        return (Storage::Stacks { full }, graph);
    }
    (Storage::Flat, flags.graph)
}

fn spec(f: &Features, index: usize) -> Spec {
    let shape = f.containers[index];
    let flags = &f.flags;
    let (storage, graph) = storage(f, shape.hand);
    let mut layers = [true, graph, graph];
    if storage == Storage::Flat && graph && !shape.hand {
        match (flags.vertex, flags.cell, flags.edge) {
            (true, false, false) => layers = [false, true, false],
            (false, false, true) => layers = [false, false, true],
            _ => {}
        }
    }
    let cells = if index == 0 { f.cells } else { shape.sites };
    let existing = [cells, f.vertices, f.edges];
    let mut lengths = existing;
    if !flags.puzzle {
        lengths[0] = cells.max(shape.sites);
    }

    let (mut variables, mut room) = ([0; 3], [0; 3]);
    if let Storage::Puzzle { large } = storage {
        let ranges = [f.ranges.cell, f.ranges.vertex, f.ranges.edge];
        variables = ranges.map(|(low, high)| choices(if large { low } else { 0 }, high));
        if large {
            // Values are not shifted down by the lowest one, so they may lie past the first ones.
            room = ranges.map(|(low, high)| choices(low.min(0), high));
        } else {
            // Java rounds each variable up to a power of two bits. It cannot play a puzzle that
            // has more than 31 values here, but there is no need to refuse it.
            room = variables.map(|n| if n == 0 { 0 } else { n.next_power_of_two() });
        }
        layers = [true; 3];
    }
    Spec {
        storage,
        layers,
        lengths,
        existing,
        sites: shape.sites,
        first_site: i32::try_from(shape.first_site).unwrap_or(0),
        hand: shape.hand,
        players: f.players,
        hidden: flags.hidden,
        limits: limits(f, storage, shape.hand),
        boardless: flags.boardless,
        adjacent: (flags.boardless && index == 0).then(|| f.adjacent.clone()),
        choices: variables,
        room,
    }
}

fn number(n: impl TryInto<i32>) -> i32 {
    n.try_into().unwrap_or(i32::MAX)
}

/// The largest value of each field. Java throws at anything larger.
fn limits(f: &Features, storage: Storage, hand: bool) -> Limits {
    let flags = &f.flags;
    let stored = |on: bool, limit: i32| if on { limit } else { 0 };
    let components = number(f.owners.len().saturating_sub(1));
    let players = number(f.players);
    let (states, rotations) = (number(f.max_local_states), number(f.max_rotations));
    match storage {
        Storage::Flat => {
            let counts = requires_count(f);
            let indices = requires_item_indices(f);
            let distinct = hand || counts || indices || flags.local_state || flags.graph;
            Limits {
                what: stored(distinct, if hand || indices { components } else { players }),
                who: players + 1,
                count: stored(counts, number(f.max_count).max(1)),
                state: stored(hand || flags.local_state, states.saturating_add(2)),
                rotation: stored(flags.rotation, rotations),
                value: stored(flags.piece_value, number(f.max_value)),
            }
        }
        Storage::Stacks { full } => Limits {
            what: components,
            who: players + 1,
            count: 0,
            state: stored(full, states),
            rotation: stored(full, rotations),
            value: stored(full, 1024),
        },
        Storage::LargeStacks | Storage::Puzzle { .. } => Limits {
            what: i32::MAX,
            who: i32::MAX,
            count: 0,
            state: i32::MAX,
            rotation: i32::MAX,
            value: i32::MAX,
        },
    }
}

impl Spec {
    pub(crate) fn is_large_puzzle(&self) -> bool {
        self.storage == Storage::Puzzle { large: true }
    }

    /// Where a site of a layer is kept.
    pub(crate) fn at(&self, layer: SiteType, site: i32) -> Option<usize> {
        let first = if layer == SiteType::Cell { self.first_site } else { 0 };
        usize::try_from(site.checked_sub(first)?).ok()
    }

    /// The layer that a question about a site type is answered from. It may not exist.
    pub(crate) fn asked(&self, kind: Option<SiteType>) -> SiteType {
        if self.hand { SiteType::Cell } else { kind.unwrap_or(SiteType::Cell) }
    }
}
