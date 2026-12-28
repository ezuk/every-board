//! Sites along straight lines: `(sites Direction ...)`, `(sites LineOfSight ...)` and
//! `(sites Between ...)`.

use super::Origins;
use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::range::INFINITY;
use crate::rules::words::Sight;
use crate::rules::{Bool, Builder, Context, Directions, Int, Result, View};
use crate::site::{OFF, SiteType};

/// Sites on the lines from others.
#[derive(Clone, Debug)]
pub enum Lines {
    /// Each line from each origin, until something stops it.
    Direction {
        kind: SiteType,
        origins: Origins,
        directions: Directions,
        with_origins: Bool,
        stop: Bool,
        with_stop: Bool,
        distance: Int,
    },
    /// What can be seen from a site.
    Sight { kind: SiteType, sight: Sight, at: Int, directions: Directions },
    /// The sites on the line from one site to another.
    Between {
        kind: SiteType,
        from: Int,
        with_from: Bool,
        to: Int,
        with_to: Bool,
        test: Bool,
        directions: Directions,
    },
}

impl Lines {
    /// Whether a site is one of them. Follows only the lines that lead there.
    pub(super) fn contains(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        self.sites(Some(site), ctx).contains(site)
    }

    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        self.sites(None, ctx)
    }

    /// With `only`, other sites may be left out.
    fn sites(&self, only: Option<i32>, ctx: &mut Context<'_>) -> Region {
        let board = ctx.board();
        let mut found = Region::new();
        match self {
            Self::Direction {
                kind,
                origins,
                directions,
                with_origins,
                stop,
                with_stop,
                distance,
            } => {
                let origins = origins.eval(ctx);
                let distance = usize::try_from(distance.eval(ctx)).unwrap_or(0);
                for origin in origins.iter() {
                    if only.is_some_and(|to| to != origin && !board.in_line(*kind, origin, to)) {
                        continue;
                    }
                    let before = ctx.vars.to;
                    if with_origins.eval(ctx) {
                        found.insert(origin);
                    }
                    if ctx.play.state.layout().container_of(origin) == 0 {
                        let ways = directions.eval(View::from(*kind, origin), ctx);
                        for &way in ways.iter() {
                            for radial in board.radials(*kind, origin, way) {
                                if only.is_some_and(|only| !radial.leads_to(only)) {
                                    continue;
                                }
                                for &to in radial.sites().iter().skip(1).take(distance) {
                                    if !ctx.budget.spend(1) {
                                        return found;
                                    }
                                    ctx.vars.to = to;
                                    if stop.eval(ctx) {
                                        if with_stop.eval(ctx) {
                                            found.insert(to);
                                        }
                                        break;
                                    }
                                    found.insert(to);
                                }
                            }
                        }
                    }
                    ctx.vars.to = before;
                }
            }
            Self::Sight { kind, sight, at, directions } => {
                let from = at.eval(ctx);
                if board.element(*kind, from).is_none()
                    || ctx.play.state.layout().container_of(from) > 0
                {
                    return found;
                }
                let ways = directions.eval(View::from(*kind, from), ctx);
                for &way in ways.iter() {
                    for radial in board.radials(*kind, from, way) {
                        if !ctx.budget.spend(1) {
                            return found;
                        }
                        look(*sight, *kind, radial.sites(), &mut found, ctx);
                    }
                }
            }
            Self::Between { kind, from, with_from, to, with_to, test, directions } => {
                let from = from.eval(ctx);
                if from <= OFF {
                    return found;
                }
                let to = to.eval(ctx);
                if board.element(*kind, from).is_none() || board.element(*kind, to).is_none() {
                    return found;
                }
                let before = (ctx.vars.from, ctx.vars.to, ctx.vars.between);
                (ctx.vars.from, ctx.vars.to) = (from, to);
                if with_from.eval(ctx) {
                    found.insert(from);
                }
                if with_to.eval(ctx) {
                    found.insert(to);
                }
                let ways = directions.eval(View::from(*kind, from), ctx);
                let mut radials = ways.iter().flat_map(|&way| board.radials(*kind, from, way));
                let line = radials.find_map(|radial| {
                    if !ctx.budget.spend(1) {
                        return None;
                    }
                    ctx.vars.between = before.2;
                    let sites = radial.sites();
                    let end = sites.iter().skip(1).position(|&site| site == to)?;
                    Some(sites.get(1..=end).unwrap_or_default())
                });
                for &between in line.unwrap_or_default().iter().rev() {
                    ctx.vars.between = between;
                    if test.eval(ctx) {
                        found.insert(between);
                    }
                }
                (ctx.vars.from, ctx.vars.to, ctx.vars.between) = before;
            }
        }
        found
    }
}

/// Adds what can be seen along one line, which starts at the site of the viewer.
fn look(sight: Sight, kind: SiteType, line: &[i32], found: &mut Region, ctx: &Context<'_>) {
    let mut previous = None;
    for (index, &to) in line.iter().enumerate().skip(1) {
        let empty = ctx.play.state.what(kind, to) == 0;
        match sight {
            Sight::Empty if empty => found.insert(to),
            Sight::Piece if !empty => found.insert(to),
            Sight::Farthest if !empty => found.extend(previous),
            Sight::Farthest if index + 1 == line.len() => found.insert(to),
            _ => {}
        }
        if !empty {
            break;
        }
        previous = Some(to);
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Lines>> {
    let args = b.args(call);
    let adjacent = || args.or("directions", Directions::only(Direction::Adjacent));
    let no = Bool::Const(false);
    Ok(Some(match call.word() {
        "Direction" => Lines::Direction {
            kind: args.kind("type")?,
            origins: Origins::build(call, "from", b)?,
            directions: adjacent()?,
            with_origins: args.or("included", no.clone())?,
            stop: args.or("stop", no.clone())?,
            with_stop: args.or("stopIncluded", no)?,
            distance: args.or("distance", Int::Const(INFINITY))?,
        },
        "LineOfSight" => {
            args.pass_over(&["typeLoc"]);
            Lines::Sight {
                kind: b.default_site,
                sight: args.or("typeLoS", Sight::Piece)?,
                at: args.or("at", Int::last_to())?,
                directions: adjacent()?,
            }
        }
        "Between" if !call.has_parameter("moves") => Lines::Between {
            kind: args.kind("type")?,
            from: args.get("from")?,
            with_from: args.or("fromIncluded", no.clone())?,
            to: args.get("to")?,
            with_to: args.or("toIncluded", no)?,
            test: args.or("cond", Bool::Const(true))?,
            directions: adjacent()?,
        },
        _ => return Ok(None),
    }))
}
