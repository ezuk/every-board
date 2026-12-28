//! Jumps over other pieces.

use super::parts::{Apply, At, Between, From, To, asks_where_to, directions, holds, or_usual};
use crate::language::Call;
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::{Bool, Builder, Context, Directions, Int, Result, View};
use crate::site::{OFF, SiteType};

/// Moves a piece over others.
#[derive(Clone, Debug)]
pub(super) struct Hop {
    from: From,
    directions: Directions,
    /// What may be jumped over, how long it is and how far away. Its condition is always given.
    between: Between,
    /// Where the piece may land.
    to: To,
    /// Makes a move that lands where it may not, such as onto a piece to be taken.
    stop: Option<(Bool, Apply)>,
    /// Whether the whole stack goes.
    stack: bool,
    /// Whether no line depends on what the one before it left in the variables.
    apart: bool,
}

/// The numbers of `(between ...)`.
struct Lengths {
    /// How many sites may come before the hurdle.
    before: i32,
    min: i32,
    max: i32,
    /// How many sites may come after the hurdle.
    after: i32,
}

impl Hop {
    pub(super) fn lines(&self) -> Option<SiteType> {
        self.from.lines()
    }

    /// With `only`, moves to other sites may be left out.
    pub(super) fn generate(
        &self,
        chosen: bool,
        only: Option<i32>,
        ctx: &mut Context<'_>,
    ) -> Vec<Move> {
        let from = match &self.from.at {
            At::Site(site) => site.eval(ctx),
            At::Sites(_) => ctx.vars.from,
        };
        let kind = self.from.kind;
        let board = ctx.board();
        if from == OFF || board.element(kind, from).is_none() {
            return vec![];
        }
        let before = (ctx.vars.from, ctx.vars.to, ctx.vars.between);
        let directions = self.directions.eval(View::from(kind, from), ctx);
        let lengths = self.lengths(ctx);
        ctx.vars.from = from;
        let mut moves = vec![];
        // A hurdle of no length makes the move a step.
        if lengths.min == 0 {
            for &way in directions.iter() {
                for to in board.step(kind, from, kind, way) {
                    self.step(from, to, chosen, &mut moves, ctx);
                }
            }
        }
        let only = only.filter(|_| self.apart);
        if lengths.max > 0 {
            for &way in directions.iter() {
                for radial in board.radials(kind, from, way) {
                    if only.is_some_and(|only| !radial.sites().contains(&only)) {
                        continue;
                    }
                    self.leap(radial.sites(), &lengths, chosen, &mut moves, ctx);
                }
            }
        }
        (ctx.vars.from, ctx.vars.to, ctx.vars.between) = before;
        let mover = ctx.mover();
        moves.iter_mut().for_each(|m| m.mover = mover);
        moves
    }

    fn lengths(&self, ctx: &mut Context<'_>) -> Lengths {
        let or = |number: &Option<Int>, usual: i32, ctx: &mut Context<'_>| {
            number.as_ref().map_or(usual, |number| number.eval(ctx))
        };
        let before = or(&self.between.before, 0, ctx);
        let (min, max) = self.between.range.as_ref().map_or((1, 1), |range| range.eval(ctx));
        let after = or(&self.between.after, 0, ctx);
        Lengths { before, min, max, after }
    }

    /// Adds the move to a neighbour, without anything in between.
    fn step(&self, from: i32, to: i32, chosen: bool, moves: &mut Vec<Move>, ctx: &mut Context<'_>) {
        if !ctx.budget.spend(1) || !holds(self.from.test.as_ref(), ctx) {
            return;
        }
        ctx.vars.to = to;
        if !holds(self.to.test.as_ref(), ctx) || moves.iter().any(|m| (m.from, m.to) == (from, to))
        {
            return;
        }
        let mut m = self.with_levels(self.carried(from, to, chosen), from, ctx);
        if let Some(apply) = &self.between.apply {
            m = apply.lead(m, ctx);
        }
        moves.push(Move { from, to, ..m });
    }

    /// Adds the moves over the first hurdle along a line of sites.
    fn leap(
        &self,
        line: &[i32],
        lengths: &Lengths,
        chosen: bool,
        moves: &mut Vec<Move>,
        ctx: &mut Context<'_>,
    ) {
        for start in 1..line.len() {
            if !ctx.budget.spend(1) {
                return;
            }
            if !holds(self.from.test.as_ref(), ctx) {
                continue;
            }
            if self.is_hurdle(line[start], ctx) {
                self.land(line, start, lengths, chosen, moves, ctx);
                return;
            }
            ctx.vars.to = line[start];
            if start as i64 > i64::from(lengths.before) || !holds(self.to.test.as_ref(), ctx) {
                return;
            }
        }
    }

    fn is_hurdle(&self, site: i32, ctx: &mut Context<'_>) -> bool {
        ctx.vars.between = site;
        holds(self.between.test.as_ref(), ctx)
    }

    /// Adds the moves that jump the hurdle that starts at `start`.
    fn land(
        &self,
        line: &[i32],
        start: usize,
        lengths: &Lengths,
        chosen: bool,
        moves: &mut Vec<Move>,
        ctx: &mut Context<'_>,
    ) {
        let mut end = start + 1;
        while end < line.len() && ((end - start) as i64) < i64::from(lengths.max) {
            if !ctx.budget.spend(1) || !self.is_hurdle(line[end], ctx) {
                break;
            }
            end += 1;
        }
        let hurdle = &line[start..end];
        let length = hurdle.len() as i64;
        if length < i64::from(lengths.min) {
            return;
        }
        let from = line[0];
        // A shorter part of the hurdle can be jumped too. `short` sites of it are left over.
        for short in (0..=length - i64::from(lengths.min)).rev() {
            let jumped = usize::try_from(length - short).unwrap_or(0).min(hurdle.len());
            let first = usize::try_from(end as i64 - short).unwrap_or(0);
            for (at, &to) in line.iter().enumerate().skip(first) {
                if !ctx.budget.spend(1) {
                    return;
                }
                ctx.vars.to = to;
                if !holds(self.to.test.as_ref(), ctx) {
                    if let Some((test, apply)) = &self.stop
                        && test.eval(ctx)
                    {
                        let m = apply.lead(self.carried(from, to, chosen), ctx);
                        moves.push(Move { from, to, between: hurdle.to_vec(), ..m });
                    }
                    break;
                }
                if self.stop.is_none() {
                    let mut m = self.carried(from, to, chosen);
                    if let Some(apply) = &self.to.apply {
                        m = apply.lead(m, ctx);
                    }
                    if let Some(apply) = &self.between.apply {
                        for &site in &hurdle[..jumped] {
                            ctx.vars.between = site;
                            m = apply.lead(m, ctx);
                        }
                    }
                    let m = self.with_levels(m, from, ctx);
                    moves.push(Move { from, to, between: hurdle.to_vec(), ..m });
                }
                if (at as i64 - end as i64 + 1) > i64::from(lengths.after) - short {
                    break;
                }
            }
        }
    }

    /// The move of the piece itself. In a stack it names no level, unlike a step.
    fn carried(&self, from: i32, to: i32, chosen: bool) -> Move {
        let kind = self.from.kind;
        let (from, to) = (Place::new(kind, from), Place::new(kind, to));
        let shift = Shift { stack: self.stack, ..Shift::new(from, to) };
        Move::new(Action { effect: Effect::Shift(shift), decision: chosen })
    }

    /// Records which levels of the stack go along, if the whole stack does.
    fn with_levels(&self, m: Move, from: i32, ctx: &Context<'_>) -> Move {
        if !self.stack {
            return m;
        }
        let size = ctx.play.state.stack_size(self.from.kind, from) as i32;
        Move { level_min: 0, level_max: size - 1, ..m }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Hop> {
    let args = b.args(call);
    let from = or_usual(call, "from", b, From::usual)?;
    let to: To = args.get("to")?;
    let mut between = args
        .get::<Option<Between>>("between")?
        .unwrap_or_else(|| Between { test: Some(Bool::Const(true)), ..Between::default() });
    // A `(between ...)` without a condition lets nothing be jumped.
    between.test.get_or_insert(Bool::Const(false));
    let stop = to.apply.as_ref().and_then(|apply| {
        let test = apply.test.clone()?;
        Some((test, Apply { test: None, effect: apply.effect.clone() }))
    });
    Ok(Hop {
        directions: directions(args)?,
        between,
        to,
        stop,
        stack: args.or("stack", false)?,
        apart: from.test.is_none() && !asks_where_to(call.peek("between")),
        from,
    })
}
