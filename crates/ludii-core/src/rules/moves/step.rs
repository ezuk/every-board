//! Moves to a neighbouring site.

use super::parts::{At, From, To, carry, holds, or_usual};
use super::travel::unwanted;
use crate::direction::Direction;
use crate::language::Call;
use crate::play::{Move, Place};
use crate::rules::{Builder, Context, Directions, Result, View};
use crate::site::{OFF, SiteType};

/// Moves a piece one step.
#[derive(Clone, Debug)]
pub(super) struct Step {
    from: From,
    directions: Directions,
    to: To,
    /// Whether the whole stack goes.
    stack: bool,
}

impl Step {
    pub(super) fn lines(&self) -> Option<SiteType> {
        self.from.lines()
    }

    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        // Java finds no moves from a set of sites.
        let At::Site(start) = &self.from.at else { return vec![] };
        let before = (ctx.vars.from, ctx.vars.to);
        let (kind, site) = (self.from.kind, start.eval(ctx));
        let board = ctx.board();
        if board.element(kind, site).is_none() {
            return vec![];
        }
        // Most pieces are nowhere near the site. A test could leave something behind, though.
        let steps = board.steps(kind, site);
        let near = |only| steps.iter().any(|step| step.kind() == kind && step.to() == only);
        if self.from.test.is_none() && !only.is_none_or(near) {
            return vec![];
        }
        let directions = self.directions.eval(View::from(kind, site), ctx);
        let level = self.from.level.as_ref().map_or(OFF, |level| level.eval(ctx));
        if level < OFF {
            return vec![];
        }
        ctx.vars.from = site;
        // Java forgets to put `from` back when this does not hold.
        if !holds(self.from.test.as_ref(), ctx) {
            return vec![];
        }
        let mover = ctx.mover();
        let from = Place::at_level(kind, site, level);
        let mut moves: Vec<Move> = vec![];
        let steps = directions.iter().flat_map(|&way| board.step(kind, site, kind, way));
        for to in steps {
            if unwanted(only, to) {
                continue;
            }
            ctx.vars.to = to;
            if !ctx.budget.spend(1) || !holds(self.to.test.as_ref(), ctx) {
                continue;
            }
            if moves.iter().any(|m| (m.from, m.to) == (site, to)) {
                continue;
            }
            let mut m = carry(from, Place::new(kind, to), self.stack, chosen, ctx);
            if let Some(apply) = &self.to.apply {
                m = apply.lead(m, ctx);
            }
            moves.push(Move { from: site, to, mover, ..m });
        }
        (ctx.vars.from, ctx.vars.to) = before;
        moves
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Step> {
    let args = b.args(call);
    Ok(Step {
        from: or_usual(call, "from", b, From::usual)?,
        directions: args.or("directions", Directions::only(Direction::Adjacent))?,
        to: args.get("to")?,
        stack: args.or("stack", false)?,
    })
}
