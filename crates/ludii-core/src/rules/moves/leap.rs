//! Moves along a fixed path, such as that of a knight.

use super::parts::{At, From, To, holds, or_usual};
use super::travel::unwanted;
use crate::board::Element;
use crate::direction::{Direction, Facing};
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::walk::Walk;
use crate::rules::{Bool, Builder, Context, Result};
use crate::site::OFF;

/// Moves a piece to the end of a walk.
#[derive(Clone, Debug)]
pub(super) struct Leap {
    from: From,
    walk: Walk,
    /// Whether it only goes the way that the piece faces.
    forward: Option<Bool>,
    to: To,
}

impl Leap {
    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        // Java finds no moves from a set of sites.
        let At::Site(start) = &self.from.at else { return vec![] };
        let (kind, site) = (self.from.kind, start.eval(ctx));
        let facing = match &self.forward {
            Some(forward) if forward.eval(ctx) && site >= 0 => {
                let what = ctx.play.state.what(kind, site);
                ctx.game.equipment.component(what).and_then(|component| component.facing)
            }
            _ => None,
        };
        if site == OFF {
            return vec![];
        }
        let before = (ctx.vars.from, ctx.vars.to);
        ctx.vars.from = site;
        // Java forgets to put `from` back when this does not hold.
        if !holds(self.from.test.as_ref(), ctx) {
            return vec![];
        }
        let ends = self.walk.eval(ctx);
        let board = ctx.board();
        let mover = ctx.mover();
        let mut moves = vec![];
        for to in ends.iter() {
            if unwanted(only, to) {
                continue;
            }
            if let Some(facing) = facing {
                let sites = (board.element(kind, site), board.element(kind, to));
                let (Some(here), Some(there)) = sites else { continue };
                if !is_ahead(facing, here, there) {
                    continue;
                }
            }
            ctx.vars.to = to;
            if !ctx.budget.spend(1) || !holds(self.to.test.as_ref(), ctx) {
                continue;
            }
            let shift = Shift::new(Place::new(kind, site), Place::new(kind, to));
            let mut m = Move::new(Action { effect: Effect::Shift(shift), decision: chosen });
            if let Some(apply) = &self.to.apply {
                m = apply.lead(m, ctx);
            }
            moves.push(Move { from: site, to, mover, ..m });
        }
        (ctx.vars.from, ctx.vars.to) = before;
        moves
    }
}

/// Whether one site lies ahead of another, by their rows and columns. Java knows no way ahead
/// between the eight main directions of the compass.
fn is_ahead(facing: Facing, from: &Element, to: &Element) -> bool {
    let (up, down) = (from.row < to.row, from.row > to.row);
    let (right, left) = (from.column < to.column, from.column > to.column);
    match facing.direction() {
        Direction::N => up,
        Direction::NE => up && right,
        Direction::E => right,
        Direction::SE => down && right,
        Direction::S => down,
        Direction::SW => down && left,
        Direction::W => left,
        Direction::NW => up && left,
        _ => false,
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Leap> {
    let args = b.args(call);
    let from = or_usual(call, "from", b, From::usual)?;
    let at = match &from.at {
        At::Site(site) => site.clone(),
        At::Sites(_) => return Err(b.invalid(call, "A leap starts at one site, not at a region")),
    };
    // The walk goes over the usual kind of site, whatever `from` says.
    let board = &b.equipment.board.topology;
    let walk = Walk::new(b.default_site, at, args.get("walk")?, args.get("rotations")?, board);
    Ok(Leap { from, walk, forward: args.unprepared("forward")?, to: args.get("to")? })
}
