//! Sites so many steps away: `(sites Distance ...)` and `(expand ...)`.

use std::sync::Arc;

use super::Origins;
use crate::board::Relation;
use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::steps::StepMove;
use crate::rules::{Builder, Context, Int, Range, Result};
use crate::site::SiteType;

/// The sites at a distance from one site.
#[derive(Clone, Debug)]
pub struct Distance {
    kind: SiteType,
    from: Int,
    distance: Range,
    /// The step that is counted. Without one, any neighbour will do.
    step: Option<StepMove>,
}

impl Distance {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let from = self.from.eval(ctx);
        let (min, max) = self.distance.eval(ctx);
        let board = ctx.board();
        if board.element(self.kind, from).is_none() || min < 0 {
            return Region::new();
        }
        let Some(step) = &self.step else {
            let Some(relation) = ctx.game.step_relation else { return Region::new() };
            let distances = board.distances(self.kind, from, relation, ctx.budget);
            let furthest = board.furthest(self.kind, from, relation, ctx.budget);
            let wanted = min..=max.min(furthest);
            let itself = |site: i32, away: i32| (away == 0) == (site == from);
            let found = (0..)
                .zip(distances)
                .filter(|&(site, away)| wanted.contains(away) && itself(site, *away));
            return found.map(|(site, _)| site).collect();
        };
        let mut reach = step.start(self.kind, from, ctx);
        let mut found = Region::new();
        let mut steps = 1;
        loop {
            if steps >= min {
                found.extend(reach.layer().iter().copied());
            }
            if reach.layer().is_empty() || steps >= max {
                return found;
            }
            reach.advance(ctx);
            steps += 1;
        }
    }
}

/// A set of sites together with those next to it.
#[derive(Clone, Debug)]
pub struct Expand {
    kind: SiteType,
    origins: Origins,
    steps: Int,
    /// Grows only this way.
    direction: Option<Direction>,
}

impl Expand {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        let mut sites = self.origins.eval(ctx);
        let steps = self.steps.eval(ctx);
        let board = ctx.board();
        let mut edge: Vec<i32> = sites.iter().collect();
        for _ in 0..steps.max(0) {
            let mut next = vec![];
            for &site in &edge {
                if !ctx.budget.spend(1) {
                    return sites;
                }
                // Java grows edges to all their neighbours, whatever the direction.
                let found: Vec<i32> = match self.direction {
                    Some(way) if self.kind != SiteType::Edge => {
                        board.step(self.kind, site, self.kind, way).collect()
                    }
                    _ => {
                        let relation = Relation::Adjacent;
                        board.neighbours(self.kind, site, relation).to_vec()
                    }
                };
                for to in found {
                    if !sites.contains(to) {
                        sites.insert(to);
                        next.push(to);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            edge = next;
        }
        sites
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Distance> {
    let args = b.args(call);
    let step = if args.has("stepMove") { Some(StepMove::build(call, b)?) } else { None };
    // The flags of the game say how all its rules count steps.
    args.pass_over(&["relation"]);
    Ok(Distance {
        kind: args.kind("elementType")?,
        from: args.get("from")?,
        distance: args.get("distance")?,
        step,
    })
}

pub(super) fn expand(call: &Call, b: &Builder<'_>) -> Result<Expand> {
    let args = b.args(call);
    let named = args.get::<Option<Arc<str>>>("containerName")?;
    let named = named.map(|name| b.container(&name, call)).transpose()?;
    if named.is_some_and(|(index, _)| index > 0)
        || !matches!(args.get("containerIdFn")?, None | Some(Int::Const(0)))
    {
        return Err(b.invalid(call, "Only sites of the board can be expanded"));
    }
    let origins = if args.has("origin") {
        Origins::Site(args.get("origin")?)
    } else {
        Origins::Sites(args.get("region")?)
    };
    Ok(Expand {
        kind: args.kind("type")?,
        origins,
        steps: args.or("steps", Int::Const(1))?,
        direction: args.get("dirn")?,
    })
}
