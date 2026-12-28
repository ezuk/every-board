//! Conditions.

mod deciding;
mod line;
mod played;
mod puzzle;
mod shape;
mod threat;
mod tile;

use line::InLine;
use played::{Played, Relation};
use puzzle::Puzzle;
use shape::Shape;
use threat::Threat;
pub(crate) use threat::is_attacked;
pub(super) use threat::{Pattern, build_sites as build_pattern_sites};
use tile::Tiles;

use super::kept::Kept;
#[cfg(feature = "watch")]
use super::watch::{Watch, Watched};
use super::{Args, Build, Builder, Context, Int, Result, Sites};
use crate::game::Flags;
use crate::language::{Arg, Call};

/// A rule that is true or false.
#[derive(Clone, Debug)]
pub enum Bool {
    /// Always the same.
    Const(bool),
    /// True if all are. Stops at the first that is not.
    All(Vec<Bool>),
    /// True if any is. Stops at the first that is.
    Any(Vec<Bool>),
    /// The opposite.
    Not(Box<Bool>),
    /// One condition or another. Without a second one, that case is false.
    If(Box<(Bool, Bool, Bool)>),
    /// Compares two numbers.
    Compare(Comparison, Box<(Int, Int)>),
    /// Whether two sets have the same sites.
    SameSites(Box<(Sites, Sites)>),
    /// Depends on the game in progress.
    Played(Box<Played>),
    /// Whether pieces are in a line.
    InLine(Box<InLine>),
    /// Whether pieces form a certain shape.
    Shape(Box<Shape>),
    /// Whether a site can be reached.
    Threat(Box<Threat>),
    /// A constraint of a deduction puzzle.
    Puzzle(Box<Puzzle>),
    /// Whether tiles fit.
    Tiles(Box<Tiles>),
    /// What it was when the game was compiled.
    Kept(Box<Kept<Bool, bool>>),
    /// One whose answers are counted.
    #[cfg(feature = "watch")]
    Watched(Box<(Watch, Bool)>),
}

/// How two numbers are compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Comparison {
    Equal,
    Different,
    Less,
    AtMost,
    Greater,
    AtLeast,
}

impl Bool {
    /// Whether a player, given by number, plays against the mover.
    pub(super) fn is_enemy(player: Int) -> Self {
        Self::Played(Played::Player(Relation::Enemy, player).into())
    }

    /// Whether a player, given by number, plays with the mover.
    pub(super) fn is_friend(player: Int) -> Self {
        Self::Played(Played::Player(Relation::Friend, player).into())
    }

    /// Works out whether it is true.
    pub fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Const(value) => *value,
            Self::All(items) => items.iter().all(|item| item.eval(ctx)),
            Self::Any(items) => items.iter().any(|item| item.eval(ctx)),
            Self::Not(item) => !item.eval(ctx),
            Self::If(parts) => {
                let (test, yes, no) = &**parts;
                if test.eval(ctx) { yes } else { no }.eval(ctx)
            }
            Self::SameSites(pair) => pair.0.eval(ctx) == pair.1.eval(ctx),
            Self::Played(played) => played.eval(ctx),
            Self::InLine(line) => line.eval(ctx),
            Self::Shape(shape) => shape.eval(ctx),
            Self::Threat(threat) => threat.eval(ctx),
            Self::Puzzle(puzzle) => puzzle.eval(ctx),
            Self::Tiles(tiles) => tiles.eval(ctx),
            Self::Kept(kept) => kept.eval(ctx, Self::eval),
            #[cfg(feature = "watch")]
            Self::Watched(watched) => {
                let answer = watched.1.eval(ctx);
                watched.0.note(answer);
                answer
            }
            Self::Compare(comparison, pair) => {
                let (mut a, mut b) = (pair.0.eval(ctx), pair.1.eval(ctx));
                let ordering = !matches!(comparison, Comparison::Equal | Comparison::Different);
                if ordering && ctx.game.flags.has(Flags::PUZZLE) {
                    let fixed = pair.0.is_fixed() && pair.1.is_fixed();
                    let Some(values) = puzzle::compared(ctx, a, b, fixed) else { return true };
                    (a, b) = values;
                }
                match comparison {
                    Comparison::Equal => a == b,
                    Comparison::Different => a != b,
                    Comparison::Less => a < b,
                    Comparison::AtMost => a <= b,
                    Comparison::Greater => a > b,
                    Comparison::AtLeast => a >= b,
                }
            }
        }
    }
}

impl Bool {
    /// The same condition, with its answers counted if someone wants to know.
    #[cfg(feature = "watch")]
    fn watched(self, call: &Call, b: &Builder<'_>) -> Self {
        Self::Watched(Box::new((b.probes.watch(call.span, Watched::Condition), self)))
    }

    #[cfg(not(feature = "watch"))]
    fn watched(self, _: &Call, _: &Builder<'_>) -> Self {
        self
    }

    /// The condition itself, without a counter around it.
    pub(super) fn inner(&self) -> &Self {
        match self {
            #[cfg(feature = "watch")]
            Self::Watched(watched) => &watched.1,
            condition => condition,
        }
    }

    /// Whether the opposite of the condition is one that Java does not work out now. It then counts
    /// as true.
    pub(super) fn succeeds_anyway(&self, ctx: &Context<'_>) -> bool {
        match self {
            Self::Not(item) => item.fails_anyway(ctx),
            #[cfg(feature = "watch")]
            Self::Watched(watched) => watched.1.succeeds_anyway(ctx),
            _ => false,
        }
    }

    /// Whether Java does not work the condition out now, and just calls it false.
    fn fails_anyway(&self, ctx: &Context<'_>) -> bool {
        match self {
            Self::Not(item) => item.succeeds_anyway(ctx),
            Self::Played(played) => played.fails_anyway(ctx),
            Self::Threat(threat) => threat.fails_anyway(ctx),
            #[cfg(feature = "watch")]
            Self::Watched(watched) => watched.1.fails_anyway(ctx),
            _ => false,
        }
    }
}

impl Build for Bool {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Bool(value) => Ok(Self::Const(*value)),
            Arg::Call(call) => {
                let condition = match Kept::new(build(call, b)?, call, b) {
                    Ok(kept) => Self::Kept(kept.into()),
                    Err(condition) => condition,
                };
                Ok(condition.watched(call, b))
            }
            arg => Err(b.unexpected(arg, "a condition")),
        }
    }
}

fn build(call: &Call, b: &Builder<'_>) -> Result<Bool> {
    if call.package() == "game.functions.booleans.math" {
        math(call, b)
    } else {
        about_position(call, b)
    }
}

fn about_position(call: &Call, b: &Builder<'_>) -> Result<Bool> {
    if let Some(line) = line::build(call, b)? {
        return Ok(Bool::InLine(line.into()));
    }
    if let Some(shape) = shape::build(call, b)? {
        return Ok(Bool::Shape(shape.into()));
    }
    if let Some(threat) = threat::build(call, b)? {
        return Ok(Bool::Threat(threat.into()));
    }
    if let Some(puzzle) = puzzle::build(call, b)? {
        return Ok(Bool::Puzzle(puzzle.into()));
    }
    if let Some(tiles) = tile::build(call, b)? {
        return Ok(Bool::Tiles(tiles.into()));
    }
    let played = played::build(call, b)?.ok_or_else(|| b.unsupported(call))?;
    Ok(Bool::Played(played.into()))
}

fn math(call: &Call, b: &Builder<'_>) -> Result<Bool> {
    let args = b.args(call);
    let several =
        || if args.has("a") { Ok(vec![args.get("a")?, args.get("b")?]) } else { args.get("list") };
    let compare = |comparison| Ok(Bool::Compare(comparison, Box::new(numbers(args)?)));
    match call.name() {
        "And" => several().map(Bool::All),
        "Or" => several().map(Bool::Any),
        "Not" => args.get("a").map(Bool::Not),
        "If" => {
            let no = args.or("notOk", Bool::Const(false))?;
            Ok(Bool::If(Box::new((args.get("cond")?, args.get("ok")?, no))))
        }
        "Equals" | "NotEqual" if args.has("regionA") => {
            let same = Bool::SameSites(Box::new((args.get("regionA")?, args.get("regionB")?)));
            Ok(if call.name() == "Equals" { same } else { Bool::Not(same.into()) })
        }
        "Equals" => compare(Comparison::Equal),
        "NotEqual" => compare(Comparison::Different),
        "Lt" => compare(Comparison::Less),
        "Le" => compare(Comparison::AtMost),
        "Gt" => compare(Comparison::Greater),
        "Ge" => compare(Comparison::AtLeast),
        _ => Err(b.unsupported(call)),
    }
}

/// The two numbers to compare. The second can be a player.
fn numbers(args: Args<'_>) -> Result<(Int, Int)> {
    Ok((args.get("valueA")?, args.one_of(&["valueB", "roleB"])?))
}
