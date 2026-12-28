//! `(sites Around ...)`.

use super::Origins;
use crate::direction::Direction;
use crate::language::{Arg, Call};
use crate::region::Region;
use crate::rules::words::DynamicRegion;
use crate::rules::{Bool, Builder, Context, Int, Result};
use crate::site::SiteType;

/// The sites at some distance from others, in a straight line.
#[derive(Clone, Debug)]
pub struct Around {
    kind: SiteType,
    origins: Origins,
    /// Keeps only sites with these pieces.
    holding: Option<DynamicRegion>,
    distance: Int,
    direction: Direction,
    test: Option<Bool>,
    /// Whether the test draws random numbers.
    test_draws: bool,
    with_origins: Bool,
}

impl Around {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let distance = self.distance.eval(ctx);
        let before = (ctx.vars.from, ctx.vars.to);
        let origins = self.origins.eval(ctx);
        if origins.is_empty() {
            return Region::new();
        }
        let board = ctx.board();
        let mut found = Region::new();
        // Java crashes on a negative distance, which finds nothing here.
        let distance = usize::try_from(distance).unwrap_or(usize::MAX);
        for origin in origins.iter() {
            if board.element(self.kind, origin).is_none() {
                continue;
            }
            ctx.vars.from = origin;
            for radial in board.radials(self.kind, origin, self.direction) {
                let line = radial.sites();
                if !ctx.budget.spend(1) {
                    return found;
                }
                let Some(&to) = line.get(distance) else { continue };
                ctx.vars.to = to;
                // Java puts the same question once for every site of the line, and one yes is enough.
                let times = if self.test_draws { line.len() } else { 1 };
                let mut passes = self.test.is_none();
                for test in self.test.iter().cycle().take(times) {
                    passes |= test.eval(ctx);
                }
                let holds = |wanted| is_one_of(wanted, ctx.play.state.what(self.kind, to), ctx);
                if passes && self.holding.is_none_or(holds) {
                    found.insert(to);
                }
            }
        }
        (ctx.vars.from, ctx.vars.to) = before;
        if self.with_origins.eval(ctx) {
            found.add_all(&origins);
        } else {
            found.remove_all(&origins);
        }
        found
    }
}

/// Whether a component is one that a kind of region looks for. 0 stands for an empty site.
fn is_one_of(region: DynamicRegion, what: i32, ctx: &Context<'_>) -> bool {
    if region == DynamicRegion::Empty {
        return what == 0;
    }
    let component = usize::try_from(what).ok().filter(|&what| what > 0);
    let component = component.and_then(|what| ctx.game.equipment.components.get(what));
    let Some(owner) = component.map(|component| component.owner) else { return false };
    let mover = ctx.mover();
    let shared = ctx.players() + 1;
    let teams = &ctx.play.state.players;
    let team = teams.team(mover as usize);
    let enemy = || match team {
        Some(team) => {
            (1..shared).contains(&owner)
                && owner != mover
                && teams.team(owner as usize) != Some(team)
        }
        None => owner != mover && owner > 0 && owner < shared,
    };
    match region {
        DynamicRegion::Empty => false,
        DynamicRegion::NotEmpty => true,
        DynamicRegion::Own => owner == mover || owner == shared,
        DynamicRegion::NotOwn => owner != mover && owner != shared,
        DynamicRegion::Enemy => enemy(),
        // With teams, Java counts the enemies here too.
        DynamicRegion::NotEnemy if team.is_some() => enemy() || owner == shared,
        DynamicRegion::NotEnemy => owner == mover || owner == shared,
    }
}

/// Whether a rule inside draws random numbers.
fn draws(rule: &Arg) -> bool {
    let mut draws = false;
    rule.visit(&mut |call| draws |= call.word() == "Random");
    draws
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Around> {
    let args = b.args(call);
    let origins = if args.has("where") {
        Origins::Site(args.get("where")?)
    } else {
        Origins::Sites(args.get("regionWhere")?)
    };
    Ok(Around {
        kind: args.kind("typeLoc")?,
        origins,
        holding: args.get("type")?,
        distance: args.or("distance", Int::Const(1))?,
        direction: args.or("directions", Direction::Adjacent)?,
        test: args.get("if")?,
        test_draws: draws(call.peek("if")),
        with_origins: args.or("includeSelf", Bool::Const(false))?,
    })
}
