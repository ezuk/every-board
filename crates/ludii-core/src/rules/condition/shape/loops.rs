//! Whether pieces close a ring around something, or a line on tiles returns to its start.

use std::collections::BTreeSet;

use crate::board::{Area, Relation};
use crate::direction::{Direction, Relative};
use crate::equipment::{ComponentKind, TilePath};
use crate::language::Call;
use crate::region::Region;
use crate::rules::groups::{Group, exists};
use crate::rules::{Builder, Context, Directions, Int, Result, Role, Sites, View};
use crate::site::SiteType;

/// `(is Loop ...)`.
#[derive(Clone, Debug)]
pub struct Loop {
    kind: SiteType,
    /// The players whose pieces can be inside the ring. Anything can if there are none.
    surround: Vec<Role>,
    directions: Directions,
    /// The player or colour that the ring is made of.
    colour: Int,
    /// The last piece of the ring.
    start: Int,
    /// Where lines on tiles are followed from.
    region_start: Option<Sites>,
    /// Whether tiles are followed along their lines.
    path: bool,
}

/// What a ring is looked for with.
struct Ring {
    what: i32,
    colour: i32,
    owners: Vec<i32>,
}

impl Loop {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let (kind, from) = (self.kind, self.start.eval(ctx));
        if !exists(ctx, kind, from) {
            return false;
        }
        let what = ctx.play.state.what(kind, from);
        let colour = self.colour.eval(ctx);
        if what <= 0 {
            return false;
        }
        let component = ctx.game.equipment.component(what);
        if self.path && component.is_some_and(|c| matches!(c.kind, ComponentKind::Tile { .. })) {
            return self.follows_lines(from, ctx);
        }
        let owners = self.surround.iter().map(|role| role.number(ctx)).collect();
        let ring = Ring { what, colour, owners };
        let board = ctx.board();
        let outer: Region = board.area(kind, Area::Outer).iter().copied().collect();
        let mut around = vec![];
        for to in board.step(kind, from, kind, Direction::Adjacent) {
            let surrounded =
                ring.owners.is_empty() || ring.owners.contains(&ctx.play.state.who(kind, to));
            if surrounded && !outer.contains(to) {
                around.push(to);
            }
        }
        around.iter().rev().any(|&inside| {
            let found = self.inside(inside, &ring, &outer, ctx);
            found.is_some_and(|group| self.closes(&group, &ring, ctx))
        })
    }

    /// What can be reached from a site without crossing the ring, or nothing if that leads to the
    /// outside.
    fn inside(
        &self,
        from: i32,
        ring: &Ring,
        outer: &Region,
        ctx: &mut Context<'_>,
    ) -> Option<Group> {
        let (kind, board) = (self.kind, ctx.board());
        let mut group = Group::of(from);
        let mut next = 0;
        while let Some(&site) = group.sites.get(next) {
            next += 1;
            if !ctx.budget.spend(1) {
                return None;
            }
            for radial in board.radials(kind, site, Direction::Orthogonal) {
                for &to in &radial.sites()[1..] {
                    if group.contains(to) {
                        continue;
                    }
                    if ctx.play.state.what(kind, to) == ring.what {
                        break;
                    }
                    if ring.owners.is_empty() || ring.owners.contains(&ctx.play.state.who(kind, to))
                    {
                        group.add(to);
                    }
                    if outer.contains(to) {
                        return None;
                    }
                }
            }
        }
        Some(group)
    }

    /// Whether the sites around a group all have the right colour and hold two neighbouring pieces
    /// of the ring. Java asks no more than that.
    fn closes(&self, group: &Group, ring: &Ring, ctx: &mut Context<'_>) -> bool {
        let (kind, board) = (self.kind, ctx.board());
        let mut border = Group::default();
        let orthogonal = Directions::only(Direction::Orthogonal);
        group.border(ctx, kind, &orthogonal, |_, to| border.add(to));
        let mut sites = border.sites;
        if sites.iter().any(|&site| ctx.play.state.who(kind, site) != ring.colour) {
            return false;
        }
        // Java's walk: go to the first neighbour on the border, dropping dead ends, until as many
        // steps are taken as the border has sites.
        let (mut at, mut previous) = (0, 0);
        let mut walked: Vec<i32> = vec![];
        while let Some(&site) = sites.get(at) {
            if !ctx.budget.spend(1) {
                return false;
            }
            let directions = self.directions.eval(View::from(kind, site), ctx);
            let mut ways = directions.iter().flat_map(|&way| board.step(kind, site, kind, way));
            let ours = |to: i32| ctx.play.state.what(kind, to) == ring.what;
            let next = ways
                .find_map(|to| sites.iter().position(|&other| other == to).filter(|_| ours(to)));
            match next.filter(|_| ours(site)) {
                Some(next) => {
                    walked.push(site);
                    if walked.len() == sites.len() {
                        return true;
                    }
                    (previous, at) = (at, next);
                }
                None => {
                    sites.remove(at);
                    if let Some(index) = walked.iter().position(|&other| other == site) {
                        walked.remove(index);
                    }
                    at = previous;
                }
            }
        }
        false
    }

    /// Whether a line of the right colour leads from a tile back to the tile it started on.
    fn follows_lines(&self, from: i32, ctx: &mut Context<'_>) -> bool {
        let starts = match &self.region_start {
            Some(sites) => sites.eval(ctx).iter().collect(),
            None => vec![from],
        };
        starts.into_iter().any(|start| {
            let colour = self.colour.eval(ctx);
            line_returns(start, colour, ctx)
        })
    }
}

/// The paths of the tile on a cell, if there is a tile.
fn tile_paths<'a>(cell: i32, ctx: &Context<'a>) -> Option<&'a [TilePath]> {
    let component = ctx.game.equipment.component(ctx.play.state.what(SiteType::Cell, cell))?;
    match &component.kind {
        ComponentKind::Tile { paths, .. } => Some(paths.as_deref().unwrap_or_default()),
        _ => None,
    }
}

/// Whether the lines of a colour that leave a tile come back to it from another side.
fn line_returns(start: i32, colour: i32, ctx: &mut Context<'_>) -> bool {
    // Each tile to look at, with the tile that led there. Java looks at them again on every round
    // of a ring that misses the start, and never ends.
    let mut waiting = vec![(start, start)];
    let mut noted = BTreeSet::from([(start, start)]);
    let mut next = 0;
    while let Some(&(tile, origin)) = waiting.get(next) {
        next += 1;
        if !ctx.budget.spend(1) {
            return false;
        }
        for to in line_neighbours(tile, colour, ctx) {
            if to == origin {
                continue;
            }
            if to == start {
                return true;
            }
            if tile_paths(to, ctx).is_some() && noted.insert((to, tile)) {
                waiting.push((to, tile));
            }
        }
    }
    false
}

/// The cells that the lines of a colour on a tile lead to.
fn line_neighbours(tile: i32, colour: i32, ctx: &mut Context<'_>) -> Vec<i32> {
    let board = ctx.board();
    let sides = board.element(SiteType::Cell, 0).map_or(0, |cell| cell.edges.len() as i32);
    if sides == 0 {
        return vec![];
    }
    let forward = Directions::Relative {
        words: vec![Relative::Forward],
        of: Relation::Orthogonal,
        by_site: false,
    };
    let turns = ctx.play.state.rotation(SiteType::Cell, tile) * 2 / sides;
    let lines = tile_paths(tile, ctx).unwrap_or_default();
    let ends = lines.iter().filter(|path| path.colour == colour).flat_map(|p| [p.from, p.to]);
    let mut found = vec![];
    for side in ends {
        let view =
            View { rotation: Some((side + turns) % sides), ..View::from(SiteType::Cell, tile) };
        let way = forward.eval(view, ctx).first().copied();
        found.extend(
            way.and_then(|way| board.step(SiteType::Cell, tile, SiteType::Cell, way).next()),
        );
    }
    found
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Loop> {
    let args = b.args(call);
    let start: Option<Int> = args.get("start")?;
    let region_start: Option<Sites> = args.get("regionStart")?;
    let region_start = region_start.or_else(|| start.is_none().then(Sites::last_to));
    Ok(Loop {
        kind: args.kind("type")?,
        surround: args.list("surround", "surroundList")?,
        directions: args.or("directions", Directions::only(Direction::Adjacent))?,
        colour: args.or("colour", Int::mover())?,
        start: start.unwrap_or_else(Int::last_to),
        region_start,
        path: args.or("path", false)?,
    })
}
