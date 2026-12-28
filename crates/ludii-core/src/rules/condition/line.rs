//! Pieces in a line: `(is Line ...)`.

mod visible;

use visible::{Above, is_covered};

use crate::board::Radial;
use crate::direction::Direction;
use crate::game::Flags;
use crate::language::Call;
use crate::rules::{Bool, Builder, Context, Int, Result, Sites};
use crate::site::SiteType;

/// Whether pieces are in a line.
#[derive(Clone, Debug)]
pub struct InLine {
    kind: SiteType,
    length: Int,
    direction: Direction,
    /// The site the line goes through.
    through: Int,
    /// Or any of these sites.
    through_any: Option<Sites>,
    /// Whose pieces make the line.
    who: Option<Int>,
    /// Or which components. Without either, the one on the site the line goes through.
    whats: Vec<Int>,
    /// Whether longer lines do not count.
    exact: Bool,
    /// Whether the pieces have to touch.
    contiguous: Bool,
    /// What every site of the line has to pass, as `(to)`.
    test: Bool,
    /// Whether stacks are read level by level.
    by_level: Bool,
    /// Whether only the top of each stack counts.
    top: Bool,
    /// How many different components the line needs.
    distinct: Option<Int>,
    /// Whether to follow the line both ways from the site.
    both_ways: Bool,
    /// Whether the line has to be seen from above.
    visible: Bool,
}

/// What makes a line, worked out for one position.
struct Wanted {
    components: Vec<i32>,
    length: i32,
    exact: bool,
    contiguous: bool,
    distinct: i32,
}

/// A line of single pieces, as far as it has been followed.
#[derive(Clone)]
struct Line {
    /// How many pieces it has.
    count: i32,
    /// The different components among them.
    components: Vec<i32>,
    /// What is above the last of them, to see joins that are covered.
    above: Above,
}

impl Line {
    fn is_complete(&self, wanted: &Wanted) -> bool {
        self.count == wanted.length && wanted.distinct <= self.components.len() as i32
    }
}

/// How far a count along a radial of stacks has got.
#[derive(Clone, Copy)]
struct Climb {
    count: i32,
    /// The level to look at on the next site.
    level: i32,
    /// How much the level changes from site to site.
    rise: i32,
}

impl InLine {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        if ctx.play.state.layout().is_stacking() {
            self.in_stacks(ctx)
        } else if ctx.game.flags.has(Flags::PUZZLE) {
            self.in_puzzle(ctx)
        } else {
            self.in_sites(ctx)
        }
    }

    /// Whether every line that counts goes through a site.
    pub(super) fn needs(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        self.pivots(ctx) == [site]
    }

    /// The sites a line may go through.
    fn pivots(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        let Some(sites) = &self.through_any else { return vec![self.through.eval(ctx)] };
        let mut pivots: Vec<i32> = sites.eval(ctx).iter().collect();
        if !self.whats.is_empty() {
            let wanted: Vec<i32> = self.whats.iter().map(|what| what.eval(ctx)).collect();
            pivots.retain(|&site| {
                let holder = ctx.play.state.layout().container_of(site);
                wanted.contains(&self.what_in(holder, site, ctx))
            });
        }
        pivots
    }

    /// The component on a site, looked up in this container whatever the site is.
    fn what_in(&self, container: usize, site: i32, ctx: &Context<'_>) -> i32 {
        ctx.play.state.container(container).map_or(0, |held| held.what(self.kind, site))
    }

    /// The components that make up a line. `here` is the one on the site it goes through.
    fn components(&self, here: i32, ctx: &mut Context<'_>) -> Vec<i32> {
        if !self.whats.is_empty() {
            return self.whats.iter().map(|what| what.eval(ctx)).collect();
        }
        let Some(who) = &self.who else { return vec![here] };
        let who = who.eval(ctx);
        let layout = ctx.play.state.layout();
        let count = ctx.game.equipment.components.len() as i32;
        (1..count).filter(|&what| layout.owner(what) == who).collect()
    }

    /// Whether a number is past the last site that a line can go through.
    fn off_board(&self, site: i32, ctx: &Context<'_>) -> bool {
        let kind = if self.kind == SiteType::Cell { SiteType::Cell } else { SiteType::Vertex };
        ctx.board().element(kind, site).is_none()
    }

    /// Whether the site at `(to)` has to be seen from above. Java never asks that of a site whose
    /// number is that of a cell in a hand.
    fn needs_sight(&self, ctx: &mut Context<'_>) -> bool {
        self.visible.eval(ctx) && ctx.play.state.layout().container_of(ctx.vars.to) == 0
    }

    /// Whether the condition on the sites of a line holds for one of them.
    fn passes(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        ctx.vars.to = site;
        self.test.eval(ctx)
    }

    /// Lines of single pieces.
    fn in_sites(&self, ctx: &mut Context<'_>) -> bool {
        let contiguous = self.contiguous.eval(ctx);
        let distinct = self.distinct.as_ref().map_or(1, |distinct| distinct.eval(ctx));
        let board = ctx.board();
        // What is above the site that the line goes through. Java adds it to what is above the end
        // of the last line that it followed from the site before.
        let (mut above, mut last) = (Above::default(), Above::default());
        for pivot in self.pivots(ctx) {
            if pivot < 0 || !ctx.budget.spend(1) {
                return false;
            }
            let before = ctx.vars.to;
            if !self.passes(pivot, ctx) {
                ctx.vars.to = before;
                return false;
            }
            // Java leaves `(to)` on the pivot here and when the piece does not fit.
            if self.off_board(pivot, ctx) {
                return false;
            }
            // Java looks in the hand that has a cell with this number, even for a vertex or edge.
            let container = ctx.play.state.layout().container_of(pivot);
            let here = self.what_in(container, pivot, ctx);
            if self.needs_sight(ctx) {
                // Java forgets to put `(to)` back.
                if is_covered(self.kind, pivot, ctx) {
                    continue;
                }
                last.add(self.kind, pivot, ctx);
                above = last.clone();
            }
            let components = self.components(here, ctx);
            if !components.contains(&here) {
                continue;
            }
            let (length, exact) = (self.length.eval(ctx), self.exact.eval(ctx));
            let wanted = Wanted { components, length, exact, contiguous, distinct };
            let start = Line { count: 1, components: vec![here], above: above.clone() };
            for radial in board.distinct_radials(self.kind, pivot, self.direction) {
                let mut line = start.clone();
                let mut found = self.follow(radial, container, &wanted, &mut line, true, ctx);
                if let Some(opposite) = radial.opposite()
                    && !found
                    && self.both_ways.eval(ctx)
                {
                    line.above = start.above.clone();
                    found = self.follow(opposite, container, &wanted, &mut line, false, ctx);
                }
                if found || line.is_complete(&wanted) {
                    ctx.vars.to = before;
                    return true;
                }
                last = line.above;
            }
            ctx.vars.to = before;
        }
        false
    }

    /// Adds the pieces along a radial to a line, and says whether that settles the matter already.
    /// Java sees no covered joins on the way back from the site that the line goes through.
    fn follow(
        &self,
        radial: Radial<'_>,
        container: usize,
        wanted: &Wanted,
        line: &mut Line,
        ahead: bool,
        ctx: &mut Context<'_>,
    ) -> bool {
        let mut above = Above::default();
        for &site in &radial.sites()[1..] {
            if !ctx.budget.spend(1) {
                break;
            }
            ctx.vars.to = site;
            let mut hidden = false;
            if self.needs_sight(ctx) {
                if is_covered(self.kind, site, ctx) {
                    break;
                }
                above.add(self.kind, site, ctx);
                if ahead {
                    hidden = line.above.covers_join(&above);
                } else {
                    above.forget_sites();
                }
            }
            let what = self.what_in(container, site, ctx);
            if wanted.components.contains(&what) && self.test.eval(ctx) && !hidden {
                line.count += 1;
                line.above = std::mem::take(&mut above);
                if !line.components.contains(&what) {
                    line.components.push(what);
                }
                if !wanted.exact && line.is_complete(wanted) {
                    return true;
                }
            } else if wanted.contiguous {
                break;
            }
        }
        false
    }

    /// Lines in a deduction puzzle, where only sites with a settled value count.
    fn in_puzzle(&self, ctx: &mut Context<'_>) -> bool {
        let contiguous = self.contiguous.eval(ctx);
        let board = ctx.board();
        let settled = |site, ctx: &Context<'_>| ctx.settled(self.kind, site).is_some();
        for pivot in self.pivots(ctx) {
            if pivot < 0 || !ctx.budget.spend(1) {
                return false;
            }
            let before = ctx.vars.to;
            if !self.passes(pivot, ctx) {
                ctx.vars.to = before;
                return false;
            }
            if self.off_board(pivot, ctx) || !settled(pivot, ctx) {
                return false;
            }
            let here = ctx.play.state.what(self.kind, pivot);
            let wanted = if self.whats.is_empty() {
                vec![here]
            } else {
                self.whats.iter().map(|what| what.eval(ctx)).collect()
            };
            if !wanted.contains(&here) {
                return false;
            }
            let from = ctx.vars.from;
            let length = self.length.eval(ctx);
            let exact = self.exact.eval(ctx);
            for radial in board.distinct_radials(self.kind, pivot, self.direction) {
                let walk = |radial: Radial<'_>, count: &mut i32, ctx: &mut Context<'_>| {
                    for &site in &radial.sites()[1..] {
                        if !ctx.budget.spend(1) || !settled(site, ctx) {
                            break;
                        }
                        ctx.vars.to = site;
                        let what = ctx.play.state.what(self.kind, site);
                        let fits =
                            wanted.contains(&what) && (self.whats.is_empty() || site != from);
                        if fits && self.test.eval(ctx) {
                            *count += 1;
                            if !exact && *count == length {
                                return true;
                            }
                        } else if contiguous {
                            break;
                        }
                    }
                    false
                };
                let mut count = 1;
                let found = walk(radial, &mut count, ctx)
                    || match radial.opposite() {
                        Some(opposite) => {
                            let mut total = count;
                            walk(opposite, &mut total, ctx) || total == length
                        }
                        None => count == length,
                    };
                if found {
                    ctx.vars.to = before;
                    return true;
                }
            }
            ctx.vars.to = before;
        }
        false
    }

    /// Lines of stacks.
    fn in_stacks(&self, ctx: &mut Context<'_>) -> bool {
        let site = self.through.eval(ctx);
        let top = self.top.eval(ctx);
        if site < 0 {
            return false;
        }
        let here = ctx.play.state.what(self.kind, site);
        let wanted = self.components(here, ctx);
        let length = self.length.eval(ctx);
        if length == 1 {
            return true;
        }
        let exact = self.exact.eval(ctx);
        // Hands have no lines.
        let on_board = ctx.play.state.layout().container_of(site) == 0;
        let board = on_board.then(|| ctx.board()).into_iter();
        let radials =
            board.flat_map(|board| board.distinct_radials(self.kind, site, self.direction));
        if self.by_level.eval(ctx) {
            self.in_levels(site, radials, &wanted, (length, exact), ctx)
        } else {
            self.in_whole_stacks(site, radials, &wanted, (length, exact, top), ctx)
        }
    }

    /// Lines where a stack counts if it holds a wanted piece, or has one on top.
    fn in_whole_stacks<'a>(
        &self,
        site: i32,
        radials: impl Iterator<Item = Radial<'a>>,
        wanted: &[i32],
        (length, exact, top): (i32, bool, bool),
        ctx: &mut Context<'_>,
    ) -> bool {
        let holds = |site: i32, ctx: &Context<'_>| {
            let state = &ctx.play.state;
            if top {
                wanted.contains(&state.what(self.kind, site))
            } else {
                let height = state.stack_size(self.kind, site);
                (0..height).any(|level| wanted.contains(&state.what_at(self.kind, site, level)))
            }
        };
        if !holds(site, ctx) {
            return false;
        }
        // Java leaves `(to)` on the last site it looked at.
        for radial in radials {
            let walk = |radial: Radial<'_>, count: &mut i32, ctx: &mut Context<'_>| {
                for &site in &radial.sites()[1..] {
                    if !ctx.budget.spend(1) {
                        break;
                    }
                    let found = holds(site, ctx);
                    ctx.vars.to = site;
                    if !found || !self.test.eval(ctx) {
                        break;
                    }
                    *count += 1;
                    if !exact && *count == length {
                        return true;
                    }
                }
                false
            };
            let mut count = 1;
            let found = walk(radial, &mut count, ctx)
                || match radial.opposite() {
                    Some(opposite) => {
                        let mut total = count;
                        walk(opposite, &mut total, ctx) || total == length
                    }
                    None => count == length,
                };
            if found {
                return true;
            }
        }
        false
    }

    /// Lines at one level, or rising by a level from site to site.
    fn in_levels<'a>(
        &self,
        site: i32,
        radials: impl Iterator<Item = Radial<'a>>,
        wanted: &[i32],
        (length, exact): (i32, bool),
        ctx: &mut Context<'_>,
    ) -> bool {
        let height = ctx.play.state.stack_size(self.kind, site) as i32;
        let holds = |site: i32, level: i32, ctx: &Context<'_>| {
            let level = usize::try_from(level).unwrap_or(usize::MAX);
            wanted.contains(&ctx.play.state.what_at(self.kind, site, level))
        };
        // Downwards in the stack itself.
        if height >= length {
            let mut count = 1;
            for step in 0..length - 1 {
                if !ctx.budget.spend(1) || !holds(site, height - 2 - step, ctx) {
                    break;
                }
                count += 1;
                if !exact && count == length {
                    return true;
                }
            }
            if count == length {
                return true;
            }
        }
        let origin = height - 1;
        if origin < 0 {
            return false;
        }
        // Counts while each next site has a wanted piece at the next level.
        let climb = |sites: &[i32], climb: &mut Climb, ctx: &Context<'_>| {
            for &site in sites {
                let size = ctx.play.state.stack_size(self.kind, site) as i32;
                if climb.level < 0
                    || !ctx.budget.spend(1)
                    || size <= climb.level
                    || !holds(site, climb.level, ctx)
                {
                    break;
                }
                climb.count += 1;
                climb.level += climb.rise;
                if !exact && climb.count == length {
                    return true;
                }
            }
            false
        };
        for radial in radials {
            // Level, falling away from the site, and rising away from it.
            for rise in [0, -1, 1] {
                let mut ahead = Climb { count: 0, level: origin, rise };
                if climb(radial.sites(), &mut ahead, ctx) {
                    return true;
                }
                let Some(opposite) = radial.opposite() else {
                    if ahead.count == length {
                        return true;
                    }
                    continue;
                };
                // The other way the levels go on in the opposite sense.
                let mut back = Climb { count: ahead.count, level: origin - rise, rise: -rise };
                if climb(&opposite.sites()[1..], &mut back, ctx) {
                    return true;
                }
                // Java looks at the count of the first way only for falling lines.
                let total = if rise == -1 { ahead.count } else { back.count };
                if total == length {
                    return true;
                }
            }
        }
        false
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<InLine>> {
    if call.path() != "functions.booleans.is.Is" || call.word() != "Line" {
        return Ok(None);
    }
    let args = b.args(call);
    let whats = match args.get("what")? {
        Some(what) => vec![what],
        None => args.get("whats")?,
    };
    let flag = |name: &str, usual: bool| args.or(name, Bool::Const(usual));
    Ok(Some(InLine {
        kind: args.kind("type")?,
        length: args.get("length")?,
        direction: args.or("dirn", Direction::Adjacent)?,
        through: args.or("through", Int::last_to())?,
        through_any: args.get("throughAny")?,
        who: args.get("who")?,
        whats,
        exact: flag("exact", false)?,
        contiguous: args.unprepared_or("contiguous", Bool::Const(true))?,
        test: flag("if", true)?,
        by_level: flag("byLevel", false)?,
        top: flag("top", false)?,
        distinct: args.get("throughHowMuch")?,
        both_ways: flag("useOpposites", true)?,
        visible: flag("isVisible", false)?,
    }))
}
