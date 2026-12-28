//! The arguments that many move rules share: where from, where to, over what, and with what.

use std::sync::Arc;

use super::Moves;
use crate::direction::Direction;
use crate::language::{Arg, Call};
use crate::play::{Action, Effect, Move, Place, Shift};
use crate::rules::{
    Args, Bool, Build, Builder, Context, Directions, Int, Numbers, Range, Result, Sites, Var,
};
use crate::site::{OFF, SiteType};

/// Where a move starts: `(from ...)`.
#[derive(Clone, Debug)]
pub(super) struct From {
    pub(super) kind: SiteType,
    pub(super) at: At,
    pub(super) level: Option<Int>,
    pub(super) test: Option<Bool>,
}

/// Where a move ends: `(to ...)`.
#[derive(Clone, Debug)]
pub(super) struct To {
    pub(super) kind: SiteType,
    pub(super) at: At,
    pub(super) level: Option<Int>,
    pub(super) rotations: Option<Numbers>,
    pub(super) test: Option<Bool>,
    pub(super) apply: Option<Apply>,
}

/// What a move passes over: `(between ...)`.
#[derive(Clone, Debug, Default)]
pub(super) struct Between {
    /// How many sites come before the piece that is jumped over.
    pub(super) before: Option<Int>,
    /// How many sites are passed over.
    pub(super) range: Option<Range>,
    /// How many sites come after the piece that is jumped over.
    pub(super) after: Option<Int>,
    pub(super) test: Option<Bool>,
    /// The component left behind on the way.
    pub(super) trail: Option<Int>,
    pub(super) apply: Option<Apply>,
}

/// One site or a set of sites.
#[derive(Clone, Debug)]
pub(super) enum At {
    Site(Int),
    Sites(Sites),
}

/// What else happens in a move: `(apply ...)`.
#[derive(Clone, Debug)]
pub(super) struct Apply {
    pub(super) test: Option<Bool>,
    pub(super) effect: Option<Moves>,
}

/// Which components a rule puts down: `(piece ...)`.
#[derive(Clone, Debug)]
pub(super) struct Pieces {
    pub(super) components: Vec<Int>,
    pub(super) state: Option<Int>,
}

/// Whether a condition holds. No condition always does.
pub(super) fn holds(test: Option<&Bool>, ctx: &mut Context<'_>) -> bool {
    test.is_none_or(|test| test.eval(ctx))
}

impl Apply {
    /// The moves of the effect, if the condition holds.
    pub(super) fn generate(&self, ctx: &mut Context<'_>) -> Vec<Move> {
        match &self.effect {
            Some(effect) if holds(self.test.as_ref(), ctx) => effect.generate(ctx),
            _ => vec![],
        }
    }

    /// Makes the effect part of a move, if the condition holds. It happens before what the move
    /// did already.
    pub(super) fn lead(&self, m: Move, ctx: &mut Context<'_>) -> Move {
        let first = self.generate(ctx);
        put_first(first, m)
    }

    /// [`Apply::lead`] without looking at the condition.
    pub(super) fn lead_regardless(&self, m: Move, ctx: &mut Context<'_>) -> Move {
        let first = self.effect.as_ref().map_or(vec![], |effect| effect.generate(ctx));
        put_first(first, m)
    }
}

/// A move that does what the effects do and then what `m` does.
fn put_first(mut first: Vec<Move>, m: Move) -> Move {
    if first.is_empty() {
        return m;
    }
    Move::set_decisions(&mut first, |_| false);
    let between = if first.len() > 1 { first[0].between.clone() } else { vec![] };
    let mut whole = Move { between, from: OFF, to: OFF, led: true, ..Move::default() };
    first.into_iter().chain([m]).for_each(|part| whole.absorb(part));
    whole
}

impl Move {
    /// Adds everything that another move does. That stays one unit if it has consequences.
    pub(super) fn absorb(&mut self, other: Move) {
        if other.then.is_empty() {
            self.actions.extend(other.actions);
        } else {
            self.actions.push(other.inside());
        }
    }
}

impl From {
    /// The kind of site, if it starts at the site in `(from)`.
    pub(super) fn lines(&self) -> Option<SiteType> {
        matches!(self.at, At::Site(Int::Var(Var::From))).then_some(self.kind)
    }

    /// Starts at the site that an enclosing rule is looking at.
    pub(super) fn usual(b: &Builder<'_>) -> Self {
        Self { kind: b.default_site, at: At::Site(Int::from()), level: None, test: None }
    }
}

impl Build for From {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(arg.call().ok_or_else(|| b.unexpected(arg, "(from ...)"))?);
        Ok(Self {
            kind: args.kind("type")?,
            at: at(args, Int::from())?,
            level: args.get("level")?,
            test: args.get("if")?,
        })
    }
}

impl To {
    /// Whether it ends at the site in `(to)`.
    pub(super) fn is_at_to(&self) -> bool {
        matches!(self.at, At::Site(Int::Var(Var::To)))
    }

    /// Ends at the site that an enclosing rule is looking at.
    pub(super) fn usual(b: &Builder<'_>) -> Self {
        Self {
            kind: b.default_site,
            at: At::Site(Int::to()),
            level: None,
            rotations: None,
            test: None,
            apply: None,
        }
    }
}

impl Build for To {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(arg.call().ok_or_else(|| b.unexpected(arg, "(to ...)"))?);
        Ok(Self {
            kind: args.kind("type")?,
            at: at(args, Int::to())?,
            level: args.get("level")?,
            rotations: args.get("rotations")?,
            test: args.get("if")?,
            apply: args.get("effect")?,
        })
    }
}

/// The place in `(from ...)` or `(to ...)`.
fn at(args: Args<'_>, usual: Int) -> Result<At> {
    match args.get("region")? {
        Some(sites) => Ok(At::Sites(sites)),
        None => args.or("loc", usual).map(At::Site),
    }
}

impl Build for Between {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(arg.call().ok_or_else(|| b.unexpected(arg, "(between ...)"))?);
        Ok(Self {
            before: args.get("before")?,
            range: args.get("range")?,
            after: args.get("after")?,
            test: args.get("if")?,
            trail: args.get("trail")?,
            apply: args.get("effect")?,
        })
    }
}

impl Build for Apply {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(arg.call().ok_or_else(|| b.unexpected(arg, "(apply ...)"))?);
        Ok(Self { test: args.get("if")?, effect: args.get("effect")? })
    }
}

impl Pieces {
    /// The mover's first component, which has the mover's number.
    pub(super) fn usual() -> Self {
        Self { components: vec![Int::mover()], state: None }
    }

    /// Whether the components are in braces.
    pub(super) fn is_list(piece: Args<'_>) -> bool {
        piece.has("nameComponents") || piece.has("components")
    }
}

impl Build for Pieces {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(arg.call().ok_or_else(|| b.unexpected(arg, "(piece ...)"))?);
        let names: Vec<Arc<str>> = args.list("nameComponent", "nameComponents")?;
        let named = |name: &Arc<str>| Int::Const(b.equipment.index_of(name).unwrap_or(OFF));
        let mut components: Vec<Int> = names.iter().map(named).collect();
        components.extend(args.list("component", "components")?);
        Ok(Self { components, state: args.get("state")? })
    }
}

impl At {
    /// The site, unless it is negative, or all sites of the set.
    pub(super) fn sites(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::Site(site) => {
                Some(site.eval(ctx)).filter(|&site| site >= 0).into_iter().collect()
            }
            Self::Sites(sites) => sites.eval(ctx).iter().collect(),
        }
    }

    /// Whether a site is one of [`Self::sites`].
    pub(super) fn has(&self, wanted: i32, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Site(site) => site.eval(ctx) == wanted && wanted >= 0,
            Self::Sites(sites) => sites.lists(wanted, ctx),
        }
    }
}

/// Whether part of a rule may ask where a move goes, by name or by leaving a site out.
pub(super) fn asks_where_to(part: &Arg) -> bool {
    let call = match part {
        Arg::Call(call) => call,
        Arg::List(items) => return items.iter().any(asks_where_to),
        _ => return false,
    };
    let lacks = |name| *call.peek(name) == Arg::Missing;
    match (call.name(), call.word()) {
        (_, "In") if lacks("site") && lacks("sites") => true,
        (_, "Flat" | "SitesPlatformBelow") | ("Ahead", _) => true,
        // `(to)`, also inside a rule for moves, and rules that change the piece there.
        ("To", _) if lacks("loc") && lacks("region") => true,
        ("Flip", _) | (_, "Flip") if lacks("loc") => true,
        ("Promote", _) | (_, "Promote") if lacks("locationFn") => true,
        // What a piece sees depends on the way that the move goes.
        ("ForEach", "Direction") => true,
        // Rules that are written elsewhere may ask.
        ("ForEach", "Piece") if lacks("specificMoves") => true,
        // What stops the line asks about each of its own sites in turn.
        ("Sites", "Direction") => {
            let mut parts = call.constructor.parameters.iter().zip(&call.args);
            parts.any(|(part, arg)| !part.name.starts_with("stop") && asks_where_to(arg))
        }
        _ => call.args.iter().any(asks_where_to),
    }
}

/// The move of a piece from one place to another, or of the whole stack that it is in. Without a
/// level, it is the top piece that goes.
pub(super) fn carry(from: Place, to: Place, stack: bool, chosen: bool, ctx: &Context<'_>) -> Move {
    let state = &ctx.play.state;
    let top = state.stack_size(from.kind, from.site) as i32 - 1;
    let level = match from.level {
        _ if stack => OFF,
        OFF if state.layout().is_stacking() => top,
        level => level,
    };
    let levels = match from.level {
        _ if stack => (0, top),
        OFF => (0, 0),
        level => (level, level),
    };
    let shift = Shift { stack, ..Shift::new(Place { level, ..from }, to) };
    let m = Move::new(Action { effect: Effect::Shift(shift), decision: chosen });
    Move { level_min: levels.0, level_max: levels.1, ..m }
}

/// The directions of a rule that Java does not prepare them for. All neighbours if nothing says.
pub(super) fn directions(args: Args<'_>) -> Result<Directions> {
    args.unprepared_or("directions", Directions::only(Direction::Adjacent))
}

/// Reads `(between ...)` for a rule that Java does not prepare the least number of sites for.
pub(super) fn between(args: Args<'_>) -> Result<Between> {
    let mut between = args.or("between", Between::default())?;
    if let Some(range) = &mut between.range {
        let limits = args.call("between")?.call("range")?;
        if limits.takes("min") && limits.has("min") {
            range.min = limits.unprepared("min")?;
        }
    }
    Ok(between)
}

/// Reads an optional argument, or uses what the rule means without it.
pub(super) fn or_usual<T: Build>(
    call: &Call,
    name: &str,
    b: &Builder<'_>,
    usual: impl FnOnce(&Builder<'_>) -> T,
) -> Result<T> {
    Ok(b.args(call).get::<Option<T>>(name)?.unwrap_or_else(|| usual(b)))
}
