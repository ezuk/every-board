//! Conditions about pieces stacked in pyramids.

use crate::direction::Direction;
use crate::language::Call;
use crate::rules::{Builder, Context, Int, Result, Sites};
use crate::site::SiteType;

/// `(is Freedom ...)`.
#[derive(Clone, Debug)]
pub struct Freedom {
    kind: SiteType,
    sites: Sites,
    /// A site that does not count, as a piece is about to go there.
    placed: Option<Int>,
}

/// `(is PyramidCorners ...)`.
#[derive(Clone, Debug)]
pub struct Corners {
    kind: SiteType,
    from: Sites,
}

impl Freedom {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let placed = self.placed.as_ref().map_or(-1, |placed| placed.eval(ctx));
        let (kind, board) = (self.kind, ctx.board());
        let ground =
            |site: i32| board.element(SiteType::Vertex, site).is_some_and(|v| v.layer == 0);
        self.sites.eval(ctx).iter().any(|site| {
            let ways = [Direction::N, Direction::S, Direction::W, Direction::E];
            let mut beside = ways.iter().flat_map(|&way| board.step(kind, site, kind, way));
            ctx.budget.spend(1)
                && beside.any(|to| to != placed && ctx.play.state.what(kind, to) == 0 && ground(to))
        })
    }
}

impl Corners {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        use Direction::{DNE, DNW, DSE, DSW, UNE, UNW, USE, USW};
        for from in self.from.eval(ctx).iter() {
            if ctx.board().element(SiteType::Vertex, from).is_none() {
                return false;
            }
            let found = [[DNW, DNE, DSW, DSE], [UNW, UNE, USW, USE]];
            if found.into_iter().any(|ways| self.matches(from, ways, ctx)) {
                return true;
            }
        }
        false
    }

    /// Follows the four edges of a pyramid from one of its sites, a layer at a time.
    fn matches(&self, from: i32, ways: [Direction; 4], ctx: &Context<'_>) -> bool {
        let (kind, board) = (self.kind, ctx.board());
        let tip = ctx.play.state.what(kind, from);
        let mut at = [from; 4];
        while ctx.budget.spend(1) {
            for (site, way) in at.iter_mut().zip(ways) {
                let mut steps = board.step(kind, *site, kind, way);
                match (steps.next(), steps.next()) {
                    (Some(to), None) => *site = to,
                    _ => return false,
                }
            }
            if at.iter().all(|&site| ctx.play.state.what(kind, site) == tip) {
                return true;
            }
        }
        false
    }
}

pub(super) fn freedom(call: &Call, b: &Builder<'_>) -> Result<Freedom> {
    let args = b.args(call);
    Ok(Freedom { kind: args.kind("type")?, sites: args.get("in")?, placed: args.get("toPlace")? })
}

pub(super) fn corners(call: &Call, b: &Builder<'_>) -> Result<Corners> {
    let args = b.args(call);
    args.pass_over(&["walk", "what", "whats"]);
    let from = match args.get("froms")? {
        Some(sites) => sites,
        None => Sites::one(args.or("from", Int::last_to())?),
    };
    Ok(Corners { kind: args.kind("type")?, from })
}
