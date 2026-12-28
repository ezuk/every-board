//! Pieces caught between others: `(custodial ...)`, `(intervene ...)` and `(surround ...)`.

use super::{Around, effect_or_removal, holds_between, holds_to, mark};
use crate::board::Relation;
use crate::direction::Direction;
use crate::language::Call;
use crate::play::Move;
use crate::rules::moves::parts::{Apply, Between, Pieces, To, between};
use crate::rules::{Bool, Builder, Context, Int, Range, Result, Var};
use crate::site::OFF;

/// The longest line that Java looks along when no length is given.
const NO_LIMIT: i32 = 1000;

/// Takes lines of pieces that lie between a site and a friend.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Custodial {
    around: Around,
    direction: Direction,
    /// How long the line may be.
    length: Option<Range>,
    target: Bool,
    friend: Bool,
    effect: Apply,
}

/// Takes pieces that lie on both sides of a site.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Intervene {
    around: Around,
    direction: Direction,
    /// How long each side may be.
    length: Option<Range>,
    target: Bool,
    effect: Apply,
}

/// Takes neighbours of a site that have friends all around.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Surround {
    around: Around,
    direction: Direction,
    target: Bool,
    friend: Bool,
    /// How many neighbours may be something else than friends.
    except: Int,
    /// A component of which one has to be among the neighbours.
    with: Option<Int>,
    effect: Apply,
}

impl Custodial {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let (min, max) = self.length.as_ref().map_or((0, NO_LIMIT), |length| length.eval(ctx));
        let board = ctx.board();
        let mut moves = vec![];
        for radial in board.radials(self.around.kind, from, self.direction) {
            let line = radial.sites();
            if max == 1 && min < 2 {
                self.pair(line, &mut moves, ctx);
            } else if max > 1 && min <= max {
                self.row(line, min, max, &mut moves, ctx);
            }
        }
        moves
    }

    /// One piece and the friend behind it.
    fn pair(&self, line: &[i32], moves: &mut Vec<Move>, ctx: &mut Context<'_>) {
        if line.len() < 3
            || !holds_between(&self.target, line[1], ctx)
            || !holds_to(&self.friend, line[2], ctx)
        {
            return;
        }
        ctx.vars.between = line[1];
        moves.extend(self.effect.generate(ctx));
        mark(moves, &line[1..2]);
    }

    /// A row of pieces and the friend behind it.
    fn row(&self, line: &[i32], min: i32, max: i32, moves: &mut Vec<Move>, ctx: &mut Context<'_>) {
        let mut end = 1;
        while end < line.len() && end as i64 <= i64::from(max) {
            if !holds_between(&self.target, line[end], ctx) {
                break;
            }
            end += 1;
        }
        if end == 1 || i64::from(min) >= end as i64 {
            return;
        }
        let behind = line.get(end).copied().unwrap_or(OFF);
        if !holds_to(&self.friend, behind, ctx) {
            return;
        }
        for &site in &line[1..end] {
            ctx.vars.between = site;
            moves.extend(self.effect.generate(ctx));
        }
        mark(moves, &line[1..end]);
    }
}

impl Intervene {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let (min, max) = self.length.as_ref().map_or((1, 1), |length| length.eval(ctx));
        let board = ctx.board();
        let mut moves = vec![];
        for radial in board.distinct_radials(self.around.kind, from, self.direction) {
            let line = radial.sites();
            let other = radial.opposite().map(|other| other.sites());
            if (min, max) == (1, 1) {
                if !holds_to(&self.target, line[1], ctx) {
                    continue;
                }
                let Some(other) = other else { continue };
                if holds_to(&self.target, other[1], ctx) {
                    self.take(&other[1..2], &mut moves, ctx);
                    self.take(&line[1..2], &mut moves, ctx);
                }
                continue;
            }
            let near = self.run(line, max, ctx);
            let fits =
                |run: &[i32]| (i64::from(min)..=i64::from(max)).contains(&(run.len() as i64));
            if !fits(near) {
                continue;
            }
            let Some(other) = other else { continue };
            let far = self.run(other, max, ctx);
            if fits(far) {
                self.take(far, &mut moves, ctx);
                self.take(near, &mut moves, ctx);
            }
        }
        moves
    }

    /// The targets at the start of a line.
    fn run<'a>(&self, line: &'a [i32], max: i32, ctx: &mut Context<'_>) -> &'a [i32] {
        let mut end = 1;
        while end < line.len() && end as i64 <= i64::from(max) {
            if !holds_to(&self.target, line[end], ctx) {
                break;
            }
            end += 1;
        }
        &line[1..end]
    }

    fn take(&self, sites: &[i32], moves: &mut Vec<Move>, ctx: &mut Context<'_>) {
        for &site in sites {
            ctx.vars.to = site;
            moves.extend(self.effect.generate(ctx));
        }
    }
}

impl Surround {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let from = self.around.site(ctx);
        let except = self.except.eval(ctx);
        let with = self.with.as_ref().map_or(OFF, |with| with.eval(ctx));
        let Some(from) = from else { return vec![] };
        let (board, kind) = (ctx.board(), self.around.kind);
        let mut moves = vec![];
        for radial in board.radials(kind, from, self.direction) {
            let target = radial.sites()[1];
            if !holds_between(&self.target, target, ctx) {
                continue;
            }
            let mut others = 0;
            let mut found = false;
            for around in board.radials(kind, target, self.direction) {
                let site = around.sites()[1];
                if site != from && !holds_to(&self.friend, site, ctx) {
                    others += 1;
                }
                found |= with == OFF || with == ctx.play.state.what(kind, site);
                if others > except {
                    break;
                }
            }
            if others <= except && found {
                ctx.vars.between = target;
                moves.extend(self.effect.generate(ctx));
                mark(&mut moves, &[target]);
            }
        }
        moves
    }
}

pub(super) fn custodial(call: &Call, b: &Builder<'_>) -> Result<Custodial> {
    let args = b.args(call);
    let between = between(args)?;
    let to = args.get::<Option<To>>("to")?;
    Ok(Custodial {
        around: Around::build(call, b, Int::last_to())?,
        direction: args.or("dirnChoice", Direction::Adjacent)?,
        length: between.range,
        // Java asks whether the number of the site is that of an enemy.
        target: between.test.unwrap_or_else(|| Bool::is_enemy(Int::Var(Var::Between))),
        friend: to.and_then(|to| to.test).unwrap_or_else(|| Bool::is_friend(Int::to())),
        effect: effect_or_removal(between.apply, Var::Between, b),
    })
}

pub(super) fn intervene(call: &Call, b: &Builder<'_>) -> Result<Intervene> {
    let args = b.args(call);
    let between = args.get::<Option<Between>>("between")?.unwrap_or_default();
    let (target, apply) = match args.get::<Option<To>>("to")? {
        Some(to) => (to.test, to.apply),
        None => (None, None),
    };
    Ok(Intervene {
        around: Around::build(call, b, Int::last_to())?,
        direction: args.or("dirnChoice", Direction::Adjacent)?,
        length: between.range,
        target: target.unwrap_or_else(|| Bool::is_enemy(Int::to())),
        effect: effect_or_removal(apply, Var::To, b),
    })
}

pub(super) fn surround(call: &Call, b: &Builder<'_>) -> Result<Surround> {
    let args = b.args(call);
    let between = args.get::<Option<Between>>("between")?.unwrap_or_default();
    let to = args.get::<Option<To>>("to")?;
    let relation = args.or("relation", Relation::Adjacent)?;
    let with = match args.get::<Option<Pieces>>("with")? {
        // Java asks for no piece if there is a list of them.
        Some(with) if !Pieces::is_list(args.call("with")?) => with.components.into_iter().next(),
        _ => None,
    };
    Ok(Surround {
        around: Around::build(call, b, Int::Var(Var::From))?,
        direction: relation.direction(),
        target: between.test.unwrap_or_else(|| Bool::is_enemy(Int::Var(Var::Between))),
        friend: to.and_then(|to| to.test).unwrap_or_else(|| Bool::is_friend(Int::to())),
        except: args.or("except", Int::Const(0))?,
        with,
        effect: effect_or_removal(between.apply, Var::Between, b),
    })
}
