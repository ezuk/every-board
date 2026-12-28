//! What a game needs to store of a position.

use super::{Flags, Game};
use crate::board::{Area, Relation};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::{Component, ComponentKind, ContainerKind, Equipment};
use crate::language::{Arg, Call};
use crate::play::{DiceSet, Play};
use crate::rules::{Builder, Context, Mode, Needs, Phase, Range, Result, Role, Vars};
use crate::site::SiteType;
use crate::state::{self, ContainerShape, Features, LargePieces, Ranges, State};

/// The largest value that a piece can have without saying so.
const VALUE_LIMIT: u32 = 1024;

/// Everything that can be known before the setup is.
pub(super) fn features(
    equipment: &Equipment,
    phases: &[Phase],
    mode: Mode,
    dice: &DiceSet,
    flags: Flags,
) -> Features {
    let board = &equipment.board.topology;
    let containers = equipment.containers.iter().map(|container| ContainerShape {
        sites: container.sites,
        first_site: container.first_site,
        hand: container.kind != ContainerKind::Board,
    });
    let phase_of = |player: i32| {
        let starts = |phase: &Phase| phase.owner == Role::Shared || phase.owner.owner() == player;
        // Java gives nobody no phase of their own.
        let found = phases.iter().position(starts).filter(|_| player > 0);
        found.unwrap_or(0)
    };
    let neighbours = |cell| {
        let around = board.neighbours(SiteType::Cell, cell, Relation::Adjacent).iter();
        around.map(|&cell| cell as usize).collect()
    };
    let boardless = flags.has(Flags::BOARDLESS);
    let cells = if boardless { 0..board.cells.len() as i32 } else { 0..0 };
    let centre = board.area(SiteType::Cell, Area::Centre).first();
    let looped = equipment.board.tracks.iter().any(|track| track.crosses_itself);
    let tracks = equipment.board.tracks.iter().filter(|_| looped);
    let turned =
        [SiteType::Cell, SiteType::Vertex].map(|kind| board.directions(kind, Relation::All));
    let highest = equipment.components.iter().map(|component| component.max_value).max();
    Features {
        players: equipment.players as usize,
        containers: containers.collect(),
        cells: board.cells.len(),
        vertices: board.vertices.len(),
        edges: board.edges.len(),
        total_default_sites: equipment.total_default_sites(),
        owners: equipment.components.iter().map(|component| component.owner as u8).collect(),
        flags: state::Flags { simulation: mode == Mode::Simulation, ..kinds(flags) },
        max_count: equipment.total_default_sites() as u32,
        max_local_states: 0,
        max_rotations: turned.map(<[_]>::len).into_iter().max().unwrap_or(0) as u32,
        max_value: VALUE_LIMIT.max(highest.unwrap_or(0).max(0) as u32),
        adjacent: cells.map(neighbours).collect(),
        centre: centre.filter(|_| boardless).map(|&cell| cell as usize),
        tracks: tracks.map(|track| track.stops.iter().map(|stop| stop.site).collect()).collect(),
        dice_hands: dice.containers.iter().map(|&hand| equipment.containers[hand].sites).collect(),
        phases: (0..=equipment.players).map(phase_of).collect(),
        ranges: Ranges::default(),
        large: LargePieces::new(
            &equipment.board,
            &equipment.components,
            flags.has(Flags::LINE_OF_PLAY),
        ),
    }
}

/// Makes room for what the setup and the pieces need.
pub(super) fn make_room(features: &mut Features, needs: Needs, equipment: &Equipment) {
    let kept = kinds(needs.flags);
    features.flags.count |= kept.count;
    features.flags.local_state |= kept.local_state;
    features.flags.rotation |= kept.rotation;
    features.flags.piece_value |= kept.piece_value;
    let pieces = || equipment.components.iter().skip(1);
    let largest = |size: fn(&Component) -> i32| pieces().map(size).max();
    let count = largest(|piece| piece.max_count).unwrap_or(0).max(needs.count);
    let stacking = features.flags.stacking || features.flags.card || features.flags.large_stack;
    features.max_count = match (stacking, features.large.has_dominoes()) {
        (true, _) => 1,
        (_, true) => equipment.components.len() as u32,
        _ => features.max_count.max(count.max(0) as u32),
    };
    let shapes = |piece: &Component| {
        if let ComponentKind::Die { count, .. } = piece.kind {
            return count;
        }
        piece.walks.as_ref().map_or(0, |walks| walks.len() as i32 * 4)
    };
    let states = needs.state.max(largest(shapes).unwrap_or(0));
    let states = if states > 2 { states } else { equipment.players + 1 };
    let states = states.max(largest(|piece| piece.max_state).unwrap_or(0));
    features.max_local_states = states.max(0) as u32;
}

/// `(values ...)` of a board: the numbers that can go on one kind of site in a deduction puzzle.
pub(super) struct Values<'a> {
    call: &'a Call,
    kind: SiteType,
    range: Range,
}

pub(super) fn values<'a>(board: Option<&'a Call>, b: &Builder<'_>) -> Result<Vec<Values<'a>>> {
    let Some(board) = board.filter(|board| board.has_parameter("values")) else {
        return Ok(vec![]);
    };
    let one = board.arg("values").call().into_iter();
    let read = |call| {
        let args = b.args(call);
        let range: Range = args.get("range")?;
        if !range.is_fixed() {
            return Err(b.invalid(call, "The values of a board have to be plain numbers"));
        }
        Ok(Values { call, kind: args.get("type")?, range })
    };
    one.chain(board.arg("valuesArray").calls()).map(read).collect()
}

/// Works out the limits of the values, before anything is on the board.
pub(super) fn ranges(
    values: &[Values<'_>],
    b: &Builder<'_>,
    game: &Game,
    chance: &mut dyn Chance,
    budget: &Budget,
) -> Result<Ranges> {
    let mut play = Play::new(State::new(game.layout.clone()));
    let ctx = &mut Context { game, play: &mut play, chance, budget, vars: Vars::default() };
    let mut ranges = Ranges::default();
    for Values { call, kind, range } in values {
        let range = range.eval(ctx);
        if range.0 < 0 {
            return Err(b.invalid(call, "The values of a puzzle cannot be below 0"));
        }
        match kind {
            SiteType::Cell => ranges.cell = range,
            SiteType::Edge => ranges.edge = range,
            SiteType::Vertex => ranges.vertex = range,
        }
    }
    Ok(ranges)
}

/// Whether the board asks for stacks of any height.
pub(super) fn large_stack(board: Option<&Call>) -> bool {
    board.is_some_and(|board| {
        board.has_parameter("largeStack") && *board.arg("largeStack") == Arg::Bool(true)
    })
}

/// The kinds of storage that the flags of a game call for.
fn kinds(flags: Flags) -> state::Flags {
    let has = |flag| flags.has(flag);
    state::Flags {
        cell: has(Flags::CELL),
        vertex: has(Flags::VERTEX),
        edge: has(Flags::EDGE),
        graph: has(Flags::GRAPH),
        stacking: has(Flags::STACKING),
        card: has(Flags::CARD),
        large_stack: false,
        count: has(Flags::COUNT),
        local_state: has(Flags::SITE_STATE) || has(Flags::LARGE_PIECE),
        rotation: has(Flags::ROTATION),
        piece_value: has(Flags::VALUE) || has(Flags::DOMINOES),
        hidden: has(Flags::HIDDEN),
        boardless: has(Flags::BOARDLESS),
        puzzle: has(Flags::PUZZLE),
        pending: has(Flags::PENDING),
        bet: has(Flags::BET),
        visited: has(Flags::VISITED),
        sequence_capture: has(Flags::SEQUENCE_CAPTURE),
        vote: has(Flags::VOTE),
        value_map: has(Flags::MAP_VALUE),
        team: has(Flags::TEAM),
        remembering: has(Flags::REMEMBERING),
        scores: has(Flags::HASH_SCORES),
        simulation: false,
    }
}
