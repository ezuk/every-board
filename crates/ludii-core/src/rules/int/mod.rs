//! Whole numbers.

pub(super) mod board;
mod find;
mod group;
mod large;
mod line;
mod math;
mod near;
mod piece;
mod progress;
mod track;

use board::Lookup;
use find::Where;
use group::Groups;
use large::Large;
use line::BiggestLine;
use math::Math;
use near::Near;
use piece::{Height, Levels, OfPiece};
use progress::Progress;
use track::OnTrack;

use super::kept::Kept;
use super::{Build, Builder, Context, Result, Role};
use crate::language::{Arg, Call};
use crate::site::{OFF, SiteType};

/// A rule that gives a whole number.
#[derive(Clone, Debug)]
pub enum Int {
    /// Always the same number.
    Const(i32),
    /// A calculation.
    Math(Box<Math>),
    /// What an enclosing rule is looking at.
    Var(Var),
    /// The number of a player.
    Role(Role),
    /// The hint of a puzzle that starts at a site, or -1.
    Hint(Box<(SiteType, Int)>),
    /// Something that belongs to the piece on a site.
    OfPiece(Box<OfPiece>),
    /// How many pieces there are on some sites.
    Height(Box<Height>),
    /// How many pieces of some stacks pass a test.
    Levels(Box<Levels>),
    /// Something about how the game is going.
    Progress(Box<Progress>),
    /// Something about the board or the other equipment.
    Lookup(Box<Lookup>),
    /// Where a piece is.
    Where(Box<Where>),
    /// Something about a track.
    OnTrack(Box<OnTrack>),
    /// How long the longest line of pieces is.
    BiggestLine(Box<BiggestLine>),
    /// Something about groups of pieces.
    Groups(Box<Groups>),
    /// Something about what is near a site.
    Near(Box<Near>),
    /// Something about a piece that covers several sites.
    Large(Box<Large>),
    /// What it was when the game was compiled, unless that was -1.
    Kept(Box<Kept<Int, i32>>),
}

/// A variable of [`Vars`](super::Vars).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(missing_docs, reason = "the names are those of the language")]
pub enum Var {
    From,
    To,
    Between,
    Level,
    Site,
    Value,
    Player,
    Track,
    Edge,
    Hint,
    Pips,
}

impl Int {
    /// The number, if it is always the same.
    pub(crate) fn constant(&self) -> Option<i32> {
        match self {
            Self::Const(value) => Some(*value),
            _ => None,
        }
    }

    /// Whether it is worked out from nothing but fixed numbers and the board.
    pub(crate) fn is_fixed(&self) -> bool {
        match self {
            Self::Const(_) => true,
            Self::Math(math) => math.is_fixed(),
            Self::Lookup(lookup) => lookup.is_fixed(),
            _ => false,
        }
    }

    /// The site that an enclosing rule sees as the start of a move.
    pub(super) fn from() -> Self {
        Self::Var(Var::From)
    }

    /// The site that an enclosing rule sees as the end of a move.
    pub(super) fn to() -> Self {
        Self::Var(Var::To)
    }

    /// The first site that has a component, or [`OFF`](crate::site::OFF).
    pub(super) fn where_is(what: Int, kind: SiteType) -> Self {
        Self::Where(find::Where::component(what, kind).into())
    }

    /// How many pieces a site has.
    pub(super) fn count_at(kind: SiteType, site: Int) -> Self {
        Self::Height(piece::Height::count(kind, site).into())
    }

    /// The player whose turn it is.
    pub(super) fn mover() -> Self {
        Self::Role(Role::Mover)
    }

    /// The site that the last move went to.
    pub(super) fn last_to() -> Self {
        Self::Progress(Progress::last(progress::End::To).into())
    }

    /// The site that the last move came from.
    pub(super) fn last_from() -> Self {
        Self::Progress(Progress::last(progress::End::From).into())
    }

    /// Works out the number.
    pub fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Const(value) => *value,
            Self::Math(math) => math.eval(ctx),
            Self::Hint(at) => {
                let site = at.1.eval(ctx);
                ctx.game.hints.at(at.0, site)
            }
            Self::Var(var) => var.eval(ctx),
            Self::Role(role) => role.number(ctx),
            Self::OfPiece(piece) => piece.eval(ctx),
            Self::Height(height) => height.eval(ctx),
            Self::Levels(levels) => levels.eval(ctx),
            Self::Progress(progress) => progress.eval(ctx),
            Self::Lookup(lookup) => lookup.eval(ctx),
            Self::Where(find) => find.eval(ctx),
            Self::OnTrack(track) => track.eval(ctx),
            Self::BiggestLine(line) => line.eval(ctx),
            Self::Groups(groups) => groups.eval(ctx),
            Self::Near(near) => near.eval(ctx),
            Self::Large(large) => large.eval(ctx),
            Self::Kept(kept) => match kept.eval(ctx, Self::eval) {
                OFF => kept.rule.eval(ctx),
                value => value,
            },
        }
    }
}

impl Var {
    fn eval(self, ctx: &Context<'_>) -> i32 {
        let vars = &ctx.vars;
        match self {
            Self::From => vars.from,
            Self::To => vars.to,
            Self::Between => vars.between,
            Self::Level => vars.level,
            Self::Site => vars.site,
            Self::Value => vars.value,
            Self::Player => vars.player,
            Self::Track => vars.track,
            Self::Edge => vars.edge,
            Self::Hint => vars.hint,
            Self::Pips => vars.pips,
        }
    }
}

impl Int {
    /// This rule for a call, giving what it was at the start if Java keeps that.
    pub(super) fn kept(self, call: &Call, b: &Builder<'_>) -> Self {
        match Kept::new(self, call, b) {
            Ok(kept) => Self::Kept(kept.into()),
            Err(number) => number,
        }
    }
}

impl Build for Int {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Int(value) => Ok(Self::Const(*value)),
            Arg::Word(_) => Role::build(arg, b).map(Self::Role),
            // A player given by number.
            Arg::Call(call) if call.path() == "util.moves.Player" => b.args(call).get("index"),
            Arg::Call(call) => Ok(build(call, b)?.kept(call, b)),
            arg => Err(b.unexpected(arg, "a whole number")),
        }
    }
}

fn build(call: &Call, b: &Builder<'_>) -> Result<Int> {
    let var = |name: &str| (!b.args(call).has(name)).then_some(());
    let simple = match call.path() {
        "functions.ints.iterator.To" => Some(Int::Var(Var::To)),
        "functions.ints.iterator.Between" => Some(Int::Var(Var::Between)),
        "functions.ints.iterator.Level" => Some(Int::Var(Var::Level)),
        "functions.ints.iterator.Site" => Some(Int::Var(Var::Site)),
        "functions.ints.iterator.Player" => Some(Int::Var(Var::Player)),
        "functions.ints.iterator.Track" => Some(Int::Var(Var::Track)),
        "functions.ints.iterator.Pips" => Some(Int::Var(Var::Pips)),
        "functions.ints.iterator.Edge" => var("vA").map(|()| Int::Var(Var::Edge)),
        "functions.ints.value.Value" if call.args.is_empty() => Some(Int::Var(Var::Value)),
        "functions.ints.state.Mover" => Some(Int::Role(Role::Mover)),
        "functions.ints.state.Next" => Some(Int::Role(Role::Next)),
        _ => None,
    };
    if let Some(int) = simple {
        return Ok(int);
    }
    if call.path() == "functions.ints.iterator.Hint" {
        let args = b.args(call);
        let Some(at) = args.get("at")? else {
            args.pass_over(&["type"]);
            return Ok(Int::Var(Var::Hint));
        };
        return Ok(Int::Hint(Box::new((args.kind("type")?, at))));
    }
    if call.package() == "game.functions.ints.math" {
        return math::build(call, b).map(|math| Int::Math(math.into()));
    }
    for family in [progress::build, piece::build, board::build, find::build] {
        if let Some(int) = family(call, b)? {
            return Ok(int);
        }
    }
    if let Some(track) = track::build(call, b)? {
        return Ok(Int::OnTrack(track.into()));
    }
    if let Some(line) = line::build(call, b)? {
        return Ok(Int::BiggestLine(line.into()));
    }
    if let Some(groups) = group::build(call, b)? {
        return Ok(Int::Groups(groups.into()));
    }
    if let Some(near) = near::build(call, b)? {
        return Ok(Int::Near(near.into()));
    }
    if let Some(large) = large::build(call, b)? {
        return Ok(Int::Large(large.into()));
    }
    Err(b.unsupported(call))
}
