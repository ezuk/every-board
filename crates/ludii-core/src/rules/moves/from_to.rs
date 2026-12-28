//! Moves from any site to any other.

use super::parts::{From, To, asks_where_to, holds};
use crate::language::{Arg, Call};
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::{Bool, Builder, Context, Int, Result, Role};
use crate::site::{OFF, SiteType};

/// Moves pieces between sites that the rule names.
#[derive(Clone, Debug)]
pub(super) struct FromTo {
    from: From,
    to: To,
    /// Whether the kind of site that pieces arrive on was written out. If not, it follows from the
    /// container of the site.
    kind_written: bool,
    /// How many pieces go.
    count: Option<Int>,
    /// Whether a copy goes and the piece stays.
    copy: Option<Bool>,
    /// Whether the whole stack goes.
    stack: bool,
    /// Who makes the move, if not the mover.
    mover: Option<Role>,
    /// Whether nothing depends on the destination that was tried before.
    apart: bool,
}

/// A site that a piece can leave.
#[derive(Clone, Copy)]
struct Origin {
    /// Its container.
    container: usize,
    /// Its kind and number.
    at: Place,
    /// The component on it.
    what: i32,
}

/// What the moves of one piece have in common, wherever it goes.
#[derive(Clone, Copy)]
struct Trip {
    origin: Origin,
    /// Whether a copy goes.
    copy: bool,
    /// How many pieces go, if the rule says so.
    count: Option<i32>,
    /// Whether players choose these moves.
    chosen: bool,
    /// Where the rules thought they were before this rule.
    before: i32,
}

impl FromTo {
    pub(super) fn ends_at_to(&self) -> bool {
        self.to.is_at_to()
    }

    /// With `only`, moves to other sites may be left out.
    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        let only = only.filter(|_| self.apart);
        let before = (ctx.vars.from, ctx.vars.to);
        let sources = self.from.at.sites(ctx);
        let mut moves = vec![];
        for site in sources {
            if !ctx.budget.spend(1) {
                break;
            }
            let Some(origin) = self.origin(site, ctx) else { continue };
            ctx.vars.from = site;
            let copy = self.copy.as_ref().is_some_and(|copy| copy.eval(ctx));
            // Java forgets to put `from` back when this does not hold.
            if !holds(self.from.test.as_ref(), ctx) {
                continue;
            }
            let large = ctx.game.equipment.components.get(origin.what as usize);
            let large = large.is_some_and(|c| c.is_large());
            let targets = match only {
                Some(only) if !large => Vec::from_iter(self.to.at.has(only, ctx).then_some(only)),
                _ => self.to.at.sites(ctx),
            };
            let count = self.count.as_ref().map(|count| count.eval(ctx));
            ctx.vars.from = before.0;
            if large {
                self.large(origin, targets, chosen, ctx, &mut moves);
                continue;
            }
            let trip = Trip { origin, copy, count, chosen, before: before.0 };
            ctx.steadily(|ctx| {
                for to in targets {
                    if !ctx.budget.spend(1) {
                        break;
                    }
                    self.arrive(trip, to, ctx, &mut moves);
                }
            });
        }
        (ctx.vars.from, ctx.vars.to) = before;
        let mover = self.mover.map_or(ctx.mover(), |role| role.number(ctx));
        moves.iter_mut().for_each(|m| m.mover = mover);
        moves
    }

    /// The piece on a site, if there is one.
    fn origin(&self, site: i32, ctx: &Context<'_>) -> Option<Origin> {
        let state = &ctx.play.state;
        let container = state.layout().container_of(site);
        let kind = if container > 0 { SiteType::Cell } else { self.from.kind };
        let what = state.container(container)?.what(kind, site);
        let at = Place::new(kind, site);
        (what > 0).then_some(Origin { container, at, what })
    }

    /// The height of the stack that a piece leaves. Java asks for it with the kind of site that the
    /// rule names, or in some places with the one that the site really has.
    fn height(origin: Origin, kind: SiteType, ctx: &Context<'_>) -> i32 {
        let container = ctx.play.state.container(origin.container);
        container.map_or(0, |container| container.stack_size(kind, origin.at.site) as i32)
    }

    /// The moves to one destination, if the rule allows it.
    fn arrive(&self, trip: Trip, to: i32, ctx: &mut Context<'_>, moves: &mut Vec<Move>) {
        let origin = trip.origin;
        let kind = match self.to.kind {
            kind if self.kind_written => kind,
            kind => ctx.play.state.layout().kind_at(kind, to),
        };
        let effect = self.effect(trip, Place::new(kind, to), ctx);
        let site = origin.at.site;
        (ctx.vars.from, ctx.vars.to) = (site, to);
        if !holds(self.to.test.as_ref(), ctx) {
            return;
        }
        ctx.vars.from = trip.before;

        let mut m = Move::new(Action { effect, decision: trip.chosen });
        (m.from, m.to) = (site, to);
        if ctx.play.state.layout().is_stacking() {
            (m.level_min, m.level_max) = self.levels(origin, ctx);
        }
        if let Some(rotations) = &self.to.rotations {
            for rotation in rotations.eval(ctx) {
                if !ctx.budget.spend(1) {
                    return;
                }
                // Java's copy of a move leaves the levels behind.
                let mut turned = Move { level_min: 0, level_max: 0, ..m.clone() };
                let at = Place::new(self.to.kind, to);
                turned.actions.push(Effect::SetRotation { at, rotation }.follows());
                moves.push(turned);
            }
            return;
        }
        let apply = self.to.apply.as_ref();
        if apply.is_none_or(|apply| holds(apply.test.as_ref(), ctx)) {
            // Java leaves these set, and the next destination can see them.
            (ctx.vars.from, ctx.vars.to) = (site, to);
            if let Some(apply) = apply {
                m = apply.lead_regardless(m, ctx);
                (m.from, m.to) = (site, to);
            }
        }
        moves.push(m);
    }

    /// The lowest and highest level of the stack that the move takes along.
    fn levels(&self, origin: Origin, ctx: &mut Context<'_>) -> (i32, i32) {
        let top = |ctx: &Context<'_>| Self::height(origin, origin.at.kind, ctx) - 1;
        let level = match &self.from.level {
            Some(level) => (level.eval(ctx), level.eval(ctx)),
            None => (top(ctx), top(ctx)),
        };
        if self.stack { (0, top(ctx)) } else { level }
    }

    /// The change that takes the piece there.
    fn effect(&self, trip: Trip, to: Place, ctx: &mut Context<'_>) -> Effect {
        let Trip { origin, copy, count, .. } = trip;
        let level = |level: &Int, ctx: &mut Context<'_>| level.eval(ctx).max(OFF);
        let mut shift = Shift { stack: self.stack, ..Shift::new(origin.at, to) };
        // Which change records a level at the start depends on the kind of change that Java makes.
        if let Some(to_level) = &self.to.level {
            shift.from.level = match &self.from.level {
                _ if self.stack => 0,
                Some(from_level) => level(from_level, ctx),
                None => OFF,
            };
            shift.to.level = level(to_level, ctx);
        } else if let Some(from_level) = &self.from.level {
            shift.from.level = level(from_level, ctx);
            shift.stack = false;
        } else if let Some(count) = count {
            let from = origin.at;
            if !ctx.play.state.layout().is_stacking() && !self.stack {
                return Effect::ShiftCount { from, to, count };
            }
            // Rules can ask for the lowest levels that the pieces leave and reach.
            let lowest = Self::height(origin, from.kind, ctx) - count;
            let above = ctx.play.state.stack_size(to.kind, to.site) as i32;
            return Effect::ShiftLevels {
                from: Place { level: lowest, ..from },
                to: Place { level: above, ..to },
                levels: count,
            };
        } else if copy {
            let top = Self::height(origin, self.from.kind, ctx) - 1;
            shift.from.level = if self.stack { 0 } else { top.max(OFF) };
            shift.stack = false;
            return Effect::Copy(shift);
        } else if self.stack {
            shift.from.level = 0;
        }
        Effect::Shift(shift)
    }

    /// The moves of a piece that covers several sites: every way to put it down that stays on the
    /// destinations and the sites it covers now. A domino only has to stay where it may be played.
    fn large(
        &self,
        origin: Origin,
        mut targets: Vec<i32>,
        chosen: bool,
        ctx: &mut Context<'_>,
        moves: &mut Vec<Move>,
    ) {
        let (site, what) = (origin.at.site, origin.what);
        let large = ctx.play.state.layout().features().large.clone();
        let held = ctx.play.state.container(origin.container);
        // Java reads the piece with the kind of site that the rule names.
        let now = held.map_or(0, |held| held.state(self.from.kind, site));
        let walks = ctx.game.equipment.components.get(what as usize).and_then(|c| c.walks.as_ref());
        let states = walks.map_or(0, |walks| walks.len() as i32 * 4);
        let covered = large.covers(what, site, now).unwrap_or_default();
        targets.extend(covered.into_iter().skip(1));
        let domino = large.domino(what).is_some();
        let from = Place::new(self.from.kind, site);
        for &to in targets.iter().filter(|&&to| to >= 0) {
            for state in 0..states {
                if !ctx.budget.spend(1) {
                    return;
                }
                let cells = large.covers(what, to, state).unwrap_or_default();
                let Some(&first) = cells.first() else { continue };
                let fits = if domino {
                    let held = &ctx.play.state;
                    let holder = held.container(held.layout().container_of(first));
                    let open = |&cell| holder.is_some_and(|holder| holder.is_playable(cell));
                    ctx.play.move_number() == 0 || cells.iter().all(open)
                } else {
                    cells.iter().all(|&cell| cell == site || targets.contains(&cell))
                };
                if !fits || (site == to && now == state) {
                    continue;
                }
                let shift = Shift { state, ..Shift::new(from, Place::new(self.to.kind, to)) };
                let mut m = Move::new(Action { effect: Effect::Shift(shift), decision: chosen });
                // Java does not look at the condition of the effect here.
                if let Some(apply) = &self.to.apply {
                    m = apply.lead_regardless(m, ctx);
                }
                (m.from, m.to, m.state) = (site, to, state);
                moves.push(m);
            }
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<FromTo> {
    let args = b.args(call);
    let (from, to): (From, To) = (args.get("from")?, args.get("to")?);
    let has_levels = from.level.is_some() || to.level.is_some();
    let mut parts: Vec<&Arg> =
        ["from", "copy", "count"].iter().map(|part| call.peek(part)).collect();
    if let Some(end) = call.peek("to").call().filter(|_| !to.is_at_to()) {
        parts.extend(["region", "loc"].iter().map(|part| end.peek(part)));
    }
    Ok(FromTo {
        apart: !has_levels && !parts.into_iter().any(asks_where_to),
        kind_written: args.call("to")?.has("type"),
        from,
        to,
        count: args.get("count")?,
        copy: args.get("copy")?,
        stack: args.or("stack", false)?,
        mover: args.get("mover")?,
    })
}
