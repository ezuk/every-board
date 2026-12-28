//! How far a piece gets step by step, for rules that count how far away sites are.

use std::collections::BTreeMap;

use super::traces::{leaves_traces_inside, names_owned_region};
use super::{Bool, Builder, Context, Directions, Int, Result, View};
use crate::direction::Direction;
use crate::language::{Arg, Call};
use crate::region::Region;
use crate::site::SiteType;

/// The `(step ...)` that says how to get from one site to the next.
#[derive(Clone, Debug)]
pub struct StepMove {
    directions: Directions,
    test: Option<Bool>,
    /// How the piece is turned before it goes on from a site.
    rotation: Option<Int>,
    /// Whether the steps from a site are the same whoever asks, as long as the position is.
    steady: bool,
}

/// Steps worked out before, by rule, kind, site, piece and rotation.
pub(crate) type KnownSteps = BTreeMap<(usize, SiteType, i32, Option<i32>, i32), Vec<i32>>;

/// Whether a rule asks for nothing but the position, `(from)` and `(to)`: neither for chance nor for
/// anything else that the rules around it set. The rules of a region might.
fn is_steady(arg: &Arg) -> bool {
    match arg {
        Arg::Call(call) => {
            let name = call.class.name;
            let is_set = name.contains("iterat") || name.contains("iterar");
            let is_end = name.ends_with(".iterator.From") || name.ends_with(".iterator.To");
            // `(sites)` without anything else stands for a set that a rule around it goes through.
            let is_bare = name.ends_with(".Sites") && call.args.iter().all(|a| *a == Arg::Missing);
            (is_end || !is_set && !is_bare && !names_owned_region(call))
                && call.args.iter().all(is_steady)
        }
        Arg::List(list) => list.iter().all(is_steady),
        Arg::Word(word) => !matches!(word.name, "Player" | "Track" | "Random"),
        _ => true,
    }
}

impl StepMove {
    /// Reads the `stepMove` and `newRotation` of a rule. Only the directions of the step and the
    /// condition on where it leads matter, as in Java.
    pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(call);
        let step = args.call("stepMove")?;
        let how = call.peek("stepMove");
        let steady = is_steady(how)
            && !args.has("newRotation")
            && !how.call().is_some_and(|step| leaves_traces_inside(step, b.traces));
        step.pass_over(&["from", "stack", "then"]);
        let to = step.call("to")?;
        to.pass_over(&["type", "region", "loc", "level", "rotations", "effect"]);
        Ok(Self {
            directions: step.or("directions", Directions::only(Direction::Adjacent))?,
            test: to.get("if")?,
            rotation: args.get("newRotation")?,
            steady,
        })
    }

    /// Takes the first step from a site, as the piece that stands there.
    pub(super) fn start(&self, kind: SiteType, from: i32, ctx: &mut Context<'_>) -> Reach<'_> {
        let piece = Some(ctx.play.state.what(kind, from)).filter(|&piece| piece != 0);
        let rotation = ctx.play.state.rotation(kind, from);
        let mut reach =
            Reach { step: self, kind, piece, rotation, layer: vec![], seen: Region::new() };
        reach.layer = reach.steps_from(from, ctx);
        let mut listed = Region::new();
        reach.layer.retain(|&site| is_new(site, &mut listed));
        reach.seen.insert(from);
        reach.seen.extend(reach.layer.iter().copied());
        reach
    }
}

/// Whether a site is not in a set yet. Afterwards it is.
fn is_new(site: i32, listed: &mut Region) -> bool {
    let new = !listed.contains(site);
    listed.insert(site);
    new
}

/// The sites reached so far, one number of steps at a time.
pub(super) struct Reach<'a> {
    step: &'a StepMove,
    kind: SiteType,
    piece: Option<i32>,
    rotation: i32,
    layer: Vec<i32>,
    seen: Region,
}

impl Reach<'_> {
    /// The sites reached by the last step.
    pub(super) fn layer(&self) -> &[i32] {
        &self.layer
    }

    /// Takes one more step. Java only puts a layer among the sites seen once the next one is there, so
    /// from the third step on a layer also has the sites of the one before that are a step apart.
    pub(super) fn advance(&mut self, ctx: &mut Context<'_>) {
        let (mut next, mut listed) = (vec![], Region::new());
        let layer = std::mem::take(&mut self.layer);
        for &site in &layer {
            if let Some(rotation) = &self.step.rotation {
                let before = ctx.vars.value;
                ctx.vars.value = self.rotation;
                self.rotation = rotation.eval(ctx);
                ctx.vars.value = before;
            }
            let reached = self.steps_from(site, ctx);
            next.extend(
                reached
                    .into_iter()
                    .filter(|&to| !self.seen.contains(to) && is_new(to, &mut listed)),
            );
        }
        self.seen.extend(layer);
        self.layer = next;
    }

    /// The sites one step from a site that pass the test.
    fn steps_from(&self, from: i32, ctx: &mut Context<'_>) -> Vec<i32> {
        if !self.step.steady || ctx.vars.steps.is_none() {
            return self.work_out(from, ctx);
        }
        let rule = std::ptr::from_ref(self.step).addr();
        let key = (rule, self.kind, from, self.piece, self.rotation);
        if let Some(found) = ctx.vars.steps.as_ref().and_then(|known| known.get(&key)) {
            let found = found.clone();
            debug_assert!(found == self.work_out(from, ctx) || ctx.budget.is_spent());
            return found;
        }
        let found = self.work_out(from, ctx);
        if let Some(known) = &mut ctx.vars.steps {
            known.insert(key, found.clone());
        }
        found
    }

    fn work_out(&self, from: i32, ctx: &mut Context<'_>) -> Vec<i32> {
        let board = ctx.board();
        let before = (ctx.vars.from, ctx.vars.to);
        ctx.vars.from = from;
        let view = View {
            piece: self.piece,
            rotation: Some(self.rotation),
            ..View::from(self.kind, from)
        };
        let ways = self.step.directions.eval(view, ctx);
        let mut found = vec![];
        for &way in ways.iter() {
            for to in board.step(self.kind, from, self.kind, way) {
                if !ctx.budget.spend(1) {
                    break;
                }
                ctx.vars.to = to;
                if self.step.test.as_ref().is_none_or(|test| test.eval(ctx)) {
                    found.push(to);
                }
            }
        }
        (ctx.vars.from, ctx.vars.to) = before;
        found
    }
}
