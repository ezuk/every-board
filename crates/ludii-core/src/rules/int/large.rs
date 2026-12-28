//! Numbers about tiles and pieces that cover several sites.

use crate::board::Relation;
use crate::direction::Facing;
use crate::equipment::{ComponentKind, TilePath};
use crate::language::Call;
use crate::rules::{Builder, Context, Int, Result, Sites};
use crate::site::{OFF, SiteType};

/// Something about a piece that covers several sites.
#[derive(Clone, Debug)]
pub enum Large {
    /// How many rows or columns the paths of one colour reach from where they start.
    PathExtent {
        /// The colour of the paths.
        colour: Int,
        /// The cells to start from.
        from: Sites,
    },
}

impl Large {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::PathExtent { colour, from } => {
                let mut extent = 0;
                for start in from.eval(ctx).iter() {
                    let colour = colour.eval(ctx);
                    let Some(reached) = reach(start, colour, ctx) else { break };
                    extent = extent.max(reached);
                }
                extent
            }
        }
    }
}

/// The paths drawn on the tile on a cell, if there is a tile.
fn paths<'a>(site: i32, ctx: &Context<'a>) -> Option<&'a [TilePath]> {
    let what = ctx.play.state.what(SiteType::Cell, site);
    let component = ctx.game.equipment.components.get(usize::try_from(what).ok()?)?;
    match &component.kind {
        ComponentKind::Tile { paths, .. } if what > 0 => Some(paths.as_deref().unwrap_or_default()),
        _ => None,
    }
}

/// The farthest row or column, counted from `start`, that the paths of a colour lead to from the
/// tile there. Nothing if there is no tile.
fn reach(start: i32, colour: i32, ctx: &mut Context<'_>) -> Option<i32> {
    paths(start, ctx)?;
    let board = ctx.board();
    let first = board.element(SiteType::Cell, start)?;
    let (row, column) = (first.row, first.column);
    let sides = ctx.game.equipment.board.sides_per_cell()? as i32;
    let mut extent = 0;
    // Each tile is listed with the tile that led to it, which it does not lead back to.
    let mut tiles = vec![(start, start)];
    let mut index = 0;
    while let Some(&(site, origin)) = tiles.get(index) {
        index += 1;
        let turns = ctx.play.state.rotation(SiteType::Cell, site) * 2 / sides;
        for path in paths(site, ctx).unwrap_or_default() {
            if path.colour != colour {
                continue;
            }
            for side in [path.from, path.to] {
                if !ctx.budget.spend(1) {
                    return None;
                }
                let next = side_of(site, (side + turns) % sides, ctx);
                let Some(element) = next.and_then(|next| board.element(SiteType::Cell, next))
                else {
                    continue;
                };
                let next = next.unwrap_or(OFF);
                extent = extent.max((element.row - row).abs()).max((element.column - column).abs());
                let listed = tiles.iter().any(|&(tile, _)| tile == next);
                // Java lists a tile again when a path comes round to it, and never finishes on a
                // loop. Listing it once reaches as far.
                if origin != next && !listed && paths(next, ctx).is_some() {
                    tiles.push((next, site));
                }
            }
        }
    }
    Some(extent)
}

/// The cell beyond one side of the piece on a cell, the sides counted clockwise from where the
/// piece faces.
fn side_of(site: i32, side: i32, ctx: &Context<'_>) -> Option<i32> {
    let board = ctx.board();
    let ways = board.directions(SiteType::Cell, Relation::Orthogonal);
    let what = usize::try_from(ctx.play.state.what(SiteType::Cell, site)).ok()?;
    let facing = ctx.game.equipment.components.get(what)?.facing.unwrap_or(Facing::NORTH);
    let next = |way: Facing| {
        let turns = std::iter::successors(Some(way.right()), |way| Some(way.right()));
        // No family of directions has more members than this.
        turns.take(18).find(|way| ways.contains(way))
    };
    let way = (0..side).try_fold(facing, |way, _| next(way))?;
    let way = Some(way).filter(|way| ways.contains(way))?;
    board.step(SiteType::Cell, site, SiteType::Cell, way.direction()).next()
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Large>> {
    if call.path() != "functions.ints.tile.PathExtent" {
        return Ok(None);
    }
    let args = b.args(call);
    let colour = args.or("colour", Int::mover())?;
    let from = match (args.get::<Option<Int>>("start")?, args.get("regionStart")?) {
        (Some(start), _) => Sites::one(start),
        (None, Some(sites)) => sites,
        (None, None) => Sites::last_to(),
    };
    Ok(Some(Large::PathExtent { colour, from }))
}
