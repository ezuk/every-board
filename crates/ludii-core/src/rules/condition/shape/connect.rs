//! Whether groups reach, or can still reach, several regions.

use std::ops::ControlFlow;

use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::groups::{Group, exists};
use crate::rules::named::Lists;
use crate::rules::{Builder, Context, Directions, Int, Result, Role, Sites, StaticRegion};
use crate::site::SiteType;

/// The regions that have to be connected.
#[derive(Clone, Debug)]
enum Targets {
    /// Given one by one.
    Listed(Vec<Sites>),
    /// Every region of one kind that the board has.
    Board(StaticRegion),
    /// Those that the equipment gives to a player.
    Owned(Role),
}

/// `(is Connected ...)`.
#[derive(Clone, Debug)]
pub struct Connected {
    kind: SiteType,
    /// The site whose group is meant.
    at: Int,
    /// How many regions it has to touch. All of them if not said.
    number: Option<Int>,
    directions: Directions,
    targets: Targets,
}

/// `(is Blocked ...)`.
#[derive(Clone, Debug)]
pub struct Blocked {
    kind: SiteType,
    number: Option<Int>,
    directions: Directions,
    targets: Targets,
}

impl Targets {
    fn role(&self) -> Option<Role> {
        match self {
            Self::Owned(role) => Some(*role),
            _ => None,
        }
    }

    /// The sites of each region. `owner` is the player that owned regions are looked up for.
    fn regions(&self, owner: i32, ctx: &mut Context<'_>) -> Vec<Region> {
        match self {
            Self::Listed(regions) => regions.iter().map(|region| region.eval(ctx)).collect(),
            Self::Board(kind) => board_regions(*kind, ctx),
            Self::Owned(_) => {
                let owned = ctx.game.regions.iter().filter(|region| region.owner == owner);
                owned.flat_map(|region| region.parts(ctx)).collect()
            }
        }
    }
}

/// The regions of the board that a word stands for. Java has sixteen sides, one for each compass
/// direction, and only eight of them can have sites. Java's order of sides changes from run to run,
/// which shows only when a site on several sides brings the count to its goal.
fn board_regions(wanted: StaticRegion, ctx: &Context<'_>) -> Vec<Region> {
    let mut lists = Lists::new(wanted);
    lists.fill(ctx.game, false, ctx.budget);
    let regions = lists.all.iter().map(|sites| sites.iter().copied().collect());
    let mut regions: Vec<Region> = regions.collect();
    if matches!(wanted, StaticRegion::Sides | StaticRegion::SidesNoCorners) {
        regions.resize(16, Region::new());
    }
    regions
}

/// Counts the regions that hold a site and takes them off the list. True once `needed` are
/// counted.
fn reaches(regions: &mut Vec<Region>, site: i32, count: &mut i32, needed: i32) -> bool {
    for index in (0..regions.len()).rev() {
        if regions[index].contains(site) {
            *count += 1;
            regions.remove(index);
        }
        if *count == needed {
            return true;
        }
    }
    false
}

impl Connected {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let (kind, from) = (self.kind, self.at.eval(ctx));
        if !exists(ctx, kind, from) {
            return false;
        }
        let who = ctx.play.state.who(kind, from);
        if who <= 0 {
            return false;
        }
        let player = self.targets.role().map(|role| role.number(ctx));
        let mut regions = self.targets.regions(player.unwrap_or(who), ctx);
        let needed = self.number.as_ref().map_or(regions.len() as i32, |number| number.eval(ctx));
        let mut count = 0;
        if reaches(&mut regions, from, &mut count, needed) {
            return true;
        }
        if player.is_some_and(|player| player != who) {
            return false;
        }
        let found = Group::of(from).grow_until(ctx, kind, &self.directions, |ctx, _, to| {
            if ctx.play.state.who(kind, to) != who {
                return ControlFlow::Continue(false);
            }
            let mut touched = regions.iter().any(|region| region.contains(to));
            touched = touched && reaches(&mut regions, to, &mut count, needed);
            if touched { ControlFlow::Break(()) } else { ControlFlow::Continue(true) }
        });
        found.is_break()
    }
}

impl Blocked {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let kind = self.kind;
        let player = self.targets.role().map(|role| role.number(ctx));
        let who = player.unwrap_or_else(|| ctx.mover());
        let mut regions = self.targets.regions(who, ctx);
        // Java drops the empty regions of the board, and only those.
        if matches!(self.targets, Targets::Board(_)) {
            regions.retain(|region| !region.is_empty());
        }
        let needed = self.number.as_ref().map_or(regions.len() as i32, |number| number.eval(ctx));
        let Some((first, others)) = regions.split_first() else { return true };
        let open = |ctx: &Context<'_>, site: i32| {
            ctx.play.state.who(kind, site) == who || ctx.play.state.what(kind, site) == 0
        };
        for from in first.iter() {
            let mut left = others.to_vec();
            let mut count = 1;
            if count == needed {
                return false;
            }
            if !exists(ctx, kind, from) || !open(ctx, from) {
                continue;
            }
            let found = Group::of(from).grow_until(ctx, kind, &self.directions, |ctx, _, to| {
                if !open(ctx, to) {
                    return ControlFlow::Continue(false);
                }
                for index in (0..left.len()).rev() {
                    if left[index].contains(to) {
                        count += 1;
                        left.remove(index);
                    }
                    if count == needed {
                        return ControlFlow::Break(());
                    }
                }
                ControlFlow::Continue(true)
            });
            if found.is_break() {
                return false;
            }
        }
        true
    }
}

/// The regions that the call asks for.
fn targets(call: &Call, b: &Builder<'_>) -> Result<Targets> {
    let args = b.args(call);
    if args.has("regions") {
        return Ok(Targets::Listed(args.get("regions")?));
    }
    if args.has("role") {
        return Ok(Targets::Owned(args.get("role")?));
    }
    Ok(Targets::Board(args.get("regionType")?))
}

pub(super) fn connected(call: &Call, b: &Builder<'_>) -> Result<Connected> {
    let args = b.args(call);
    Ok(Connected {
        kind: args.kind("type")?,
        at: args.unprepared_or("at", Int::last_to())?,
        number: args.get("number")?,
        directions: args.or("directions", Directions::only(Direction::Adjacent))?,
        targets: targets(call, b)?,
    })
}

pub(super) fn blocked(call: &Call, b: &Builder<'_>) -> Result<Blocked> {
    let args = b.args(call);
    args.pass_over(&["at"]);
    Ok(Blocked {
        kind: args.kind("type")?,
        number: args.get("number")?,
        directions: args.or("directions", Directions::only(Direction::Adjacent))?,
        targets: targets(call, b)?,
    })
}
