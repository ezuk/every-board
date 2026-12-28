//! Tiles that have to match.

use crate::board::Relation;
use crate::direction::Direction;
use crate::equipment::{ComponentKind, TilePath};
use crate::language::Call;
use crate::rules::{Builder, Context, Int, Result};
use crate::site::{OFF, SiteType};

/// Whether tiles fit their neighbours.
#[derive(Clone, Debug)]
pub enum Tiles {
    /// Whether the colours on the sides of the tile on a cell are those of the sides they touch.
    SidesMatch(Int),
    /// Whether the numbers of the domino on a cell are those next to them.
    PipsMatch(Int),
}

impl Tiles {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::SidesMatch(at) => {
                let site = at.eval(ctx);
                site != OFF && sides_match(site, ctx)
            }
            Self::PipsMatch(at) => {
                let site = at.eval(ctx);
                pips_match(site, ctx)
            }
        }
    }
}

/// The colours along one side of the tile on a cell, as it lies. Nothing if it is not a tile.
fn colours(site: i32, side: usize, sides: usize, ctx: &Context<'_>) -> Option<Vec<i32>> {
    let state = &ctx.play.state;
    let what = usize::try_from(state.what(SiteType::Cell, site)).ok().filter(|&what| what > 0)?;
    let component = ctx.game.equipment.components.get(what)?;
    let ComponentKind::Tile { slots_per_side, slots, paths, .. } = &component.kind else {
        return None;
    };
    let board = ctx.board();
    let [adjacent, orthogonal] = [Relation::Adjacent, Relation::Orthogonal]
        .map(|relation| board.directions(SiteType::Cell, relation).len());
    let turns =
        state.rotation(SiteType::Cell, site) as usize / (adjacent / orthogonal.max(1)).max(1);
    // Which side of the tile it was before the tile was turned.
    let side = (side + sides - turns % sides) % sides;
    // Without a word about it, every side has one place for a path.
    let places = match (slots_per_side, slots) {
        (Some(each), _) => *each,
        (None, Some(slots)) => slots.get(side).copied().unwrap_or(0),
        (None, None) => 1,
    };
    let mut colours = vec![0; usize::try_from(places).unwrap_or(0).min(sides * sides)];
    for &TilePath { from, from_slot, to, to_slot, colour } in paths.iter().flatten() {
        for (end, slot) in [(from, from_slot), (to, to_slot)] {
            if usize::try_from(end) == Ok(side)
                && let Some(place) = usize::try_from(slot).ok().and_then(|at| colours.get_mut(at))
            {
                *place = colour;
            }
        }
    }
    Some(colours)
}

fn sides_match(site: i32, ctx: &mut Context<'_>) -> bool {
    if ctx.play.state.what(SiteType::Cell, site) == 0 {
        return false;
    }
    let Some(sides) = ctx.game.equipment.board.sides_per_cell() else { return true };
    let board = ctx.board();
    let ways = board.directions(SiteType::Cell, Relation::Orthogonal);
    for &next in board.neighbours(SiteType::Cell, site, Relation::Orthogonal) {
        if !ctx.budget.spend(1) {
            return false;
        }
        if ctx.play.state.what(SiteType::Cell, next) == 0 {
            continue;
        }
        let towards = |way: &Direction| {
            board.step(SiteType::Cell, site, SiteType::Cell, *way).any(|to| to == next)
        };
        let side = ways.iter().position(|way| towards(&way.direction())).unwrap_or(ways.len());
        if side >= sides {
            continue;
        }
        let here = colours(site, side, sides, ctx);
        let there = colours(next, (side + sides / 2) % sides, sides, ctx);
        let (Some(here), Some(there)) = (here, there) else { continue };
        // The places along a side are counted in opposite orders from its two tiles.
        if here.len() > there.len() || here.iter().zip(there.iter().rev()).any(|(a, b)| a != b) {
            return false;
        }
    }
    true
}

fn pips_match(site: i32, ctx: &mut Context<'_>) -> bool {
    let state = &ctx.play.state;
    let large = &state.layout().features().large;
    let what = state.what(SiteType::Cell, site);
    if large.domino(what).is_none() {
        return true;
    }
    let cells = large.covers(what, site, state.state(SiteType::Cell, site)).unwrap_or_default();
    let Some(held) = state.container(0) else { return true };
    let board = ctx.board();
    let value = |cell| held.value(SiteType::Cell, cell);
    let occupied = |cell| held.count(SiteType::Cell, cell) != 0;

    // The cells of other dominoes next to this one, once for each side that they touch.
    let mut around = vec![];
    for &cell in &cells {
        for next in board.step(SiteType::Cell, cell, SiteType::Cell, Direction::Orthogonal) {
            if cells.contains(&next) {
                continue;
            }
            if !held.is_empty(SiteType::Cell, next) && value(next) != value(cell) {
                return false;
            }
            if occupied(next) {
                around.push(next);
            }
        }
    }
    if ctx.play.move_number() <= 1 {
        return true;
    }
    // No line through these cells may hold more than two of them, and the last pair found has to
    // be equally full.
    let mut matched = false;
    for &cell in &around {
        let mut row = vec![cell];
        for radial in board.radials(SiteType::Cell, cell, Direction::Orthogonal) {
            let further = radial.sites().iter().skip(1);
            if !ctx.budget.spend(further.len() as u32) {
                return false;
            }
            row.extend(further.filter(|next| around.contains(next)));
            if row.len() > 2 {
                return false;
            }
            if let &[first, second] = row.as_slice() {
                let count = |cell| held.count(SiteType::Cell, cell);
                matched = count(first) == count(second);
            }
        }
    }
    matched
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Tiles>> {
    let at = || b.args(call).or("value", Int::last_to());
    Ok(Some(match (call.path(), call.word()) {
        ("functions.booleans.is.Is", "SidesMatch") => Tiles::SidesMatch(at()?),
        ("functions.booleans.is.Is", "PipsMatch") => Tiles::PipsMatch(at()?),
        _ => return Ok(None),
    }))
}
