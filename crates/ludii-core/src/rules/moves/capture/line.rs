//! What happens along lines from a site: `(directional ...)`, `(push ...)` and `(attract ...)`.

use super::{Around, effect_or_removal, holds_to};
use crate::direction::Direction;
use crate::language::Call;
use crate::play::{Effect, Move, Place};
use crate::rules::moves::parts::{Apply, To};
use crate::rules::{Bool, Builder, Context, Directions, Int, Result, Var, View};
use crate::site::{OFF, SiteType};

/// Takes the lines of targets that start next to a site.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Directional {
    around: Around,
    directions: Directions,
    target: Bool,
    effect: Apply,
}

/// Moves the piece on a site along a line, pushing the others on.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Push {
    around: Around,
    directions: Directions,
}

/// Moves the pieces on each line from a site up to it.
#[derive(Clone, Debug)]
pub(in crate::rules::moves) struct Attract {
    around: Around,
    direction: Direction,
}

impl Directional {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let (board, kind) = (ctx.board(), self.around.kind);
        let mut moves = vec![];
        let ways = self.directions.eval(View::from(kind, from), ctx);
        for &way in ways.iter() {
            for radial in board.radials(kind, from, way) {
                for &site in &radial.sites()[1..] {
                    if !holds_to(&self.target, site, ctx) {
                        break;
                    }
                    let before = ctx.vars.from;
                    ctx.vars.from = OFF;
                    moves.extend(self.effect.generate(ctx));
                    ctx.vars.from = before;
                }
            }
        }
        moves
    }
}

impl Push {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let (board, kind) = (ctx.board(), self.around.kind);
        let ways = self.directions.eval(View::from(kind, from), ctx);
        let Some(&way) = ways.first() else { return vec![] };
        let mut moves = vec![];
        for radial in board.radials(kind, from, way) {
            let mut carried = ctx.play.state.what(kind, from);
            moves.push(removal(kind, from));
            for &to in &radial.sites()[1..] {
                if !ctx.budget.spend(1) {
                    break;
                }
                let there = ctx.play.state.what(kind, to);
                if there != 0 {
                    moves.push(removal(kind, to));
                }
                moves.push(addition(kind, to, carried));
                if there == 0 {
                    break;
                }
                carried = there;
            }
        }
        moves
    }
}

impl Attract {
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        let Some(from) = self.around.site(ctx) else { return vec![] };
        let (board, kind) = (ctx.board(), self.around.kind);
        let mut moves = vec![];
        for radial in board.radials(kind, from, self.direction) {
            let line = &radial.sites()[1..];
            let mut pieces = vec![];
            for &site in line {
                if !ctx.budget.spend(1) {
                    break;
                }
                let what = ctx.play.state.what(kind, site);
                if what != 0 {
                    pieces.push(what);
                    moves.push(removal(ctx.game.default_site, site));
                }
            }
            let added = line.iter().zip(pieces);
            moves.extend(added.map(|(&site, what)| addition(kind, site, what)));
        }
        moves
    }
}

/// The move that takes away the piece on a site.
fn removal(kind: SiteType, site: i32) -> Move {
    Move::new(Effect::Remove(Place::new(kind, site)).follows())
}

/// The move that puts one component on a site.
fn addition(kind: SiteType, site: i32, what: i32) -> Move {
    let add = Effect::Add {
        at: Place::new(kind, site),
        what,
        count: 1,
        state: OFF,
        rotation: OFF,
        value: OFF,
        stack: false,
    };
    Move::new(add.follows())
}

pub(super) fn directional(call: &Call, b: &Builder<'_>) -> Result<Directional> {
    let args = b.args(call);
    let (target, apply) = match args.get::<Option<To>>("to")? {
        Some(to) => (to.test, to.apply),
        None => (None, None),
    };
    let around = Around::build(call, b, Int::last_to())?;
    let last_move = Directions::Between(around.kind, Int::last_from(), Int::last_to());
    Ok(Directional {
        directions: args.unprepared_or("directions", last_move)?,
        around,
        target: target.unwrap_or_else(|| Bool::is_enemy(Int::to())),
        // Java's usual effect removes the piece on `from`, which it has just set to nowhere.
        effect: effect_or_removal(apply, Var::From, b),
    })
}

pub(super) fn push(call: &Call, b: &Builder<'_>) -> Result<Push> {
    let around = Around::build(call, b, Int::last_to())?;
    Ok(Push { around, directions: b.args(call).unprepared("directions")? })
}

pub(super) fn attract(call: &Call, b: &Builder<'_>) -> Result<Attract> {
    let around = Around::build(call, b, Int::last_to())?;
    let direction = b.args(call).or("dirn", Direction::Adjacent)?;
    Ok(Attract { around, direction })
}
