//! Directions that rules look in.

use std::borrow::Cow;

use super::{Bool, Build, Builder, Context, Int, Result};
use crate::board::Relation;
use crate::direction::{Direction, Facing, Relative};
use crate::language::Arg;
use crate::site::{OFF, SiteType};

/// A choice of directions, which can depend on who looks and from where.
#[derive(Clone, Debug)]
pub enum Directions {
    /// Always the same ones.
    Listed(Vec<Direction>),
    /// As seen by the piece.
    Relative {
        /// In this order.
        words: Vec<Relative>,
        /// The directions that count.
        of: Relation,
        /// Whether they have to lead somewhere from the site itself, and not only from some site.
        by_site: bool,
    },
    /// Those that lead from one site to another in a straight line.
    Between(SiteType, Int, Int),
    /// Some of these, chosen by chance.
    Random(Box<Self>, Int),
    /// Both of these.
    Union(Box<Self>, Box<Self>),
    /// The first of these without the second.
    Difference(Box<Self>, Box<Self>),
    /// The first of these if a condition holds, and the second otherwise.
    If(Bool, Box<Self>, Box<Self>),
}

/// Where someone looks from, and how.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The kind of site.
    pub kind: SiteType,
    /// The site.
    pub site: i32,
    /// The component that looks. Usually the one on the site.
    pub piece: Option<i32>,
    /// Which way it faces, unless it is the way that the component faces.
    pub facing: Option<Facing>,
    /// How often it is turned, unless it is as often as the piece on the site.
    pub rotation: Option<i32>,
}

impl View {
    /// The view of whatever is on a site.
    pub fn from(kind: SiteType, site: i32) -> Self {
        Self { kind, site, piece: None, facing: None, rotation: None }
    }
}

impl Directions {
    /// Always this one.
    pub fn only(direction: Direction) -> Self {
        Self::Listed(vec![direction])
    }

    /// The directions in order, which can contain the same one twice.
    pub fn eval(&self, view: View, ctx: &mut Context<'_>) -> Cow<'_, [Direction]> {
        match self {
            Self::Listed(directions) => directions.into(),
            Self::Relative { words, of, by_site } => {
                relative(words, *of, *by_site, view, ctx).into()
            }
            Self::Between(kind, from, to) => {
                let (from, to) = (from.eval(ctx), to.eval(ctx));
                let ways = ctx.board().directions(*kind, Relation::All).iter();
                let ways = ways.map(|facing| facing.direction());
                ways.flat_map(|way| leads(ctx, *kind, from, way, to)).collect()
            }
            Self::Random(among, count) => {
                let count = count.eval(ctx);
                let among = among.eval(view, ctx);
                some_of(&among, count, view, ctx).into()
            }
            Self::Union(first, second) => {
                let (first, second) = (first.eval(view, ctx), second.eval(view, ctx));
                let mut all = particular(&first, view, ctx);
                for direction in particular(&second, view, ctx) {
                    if !all.contains(&direction) {
                        all.push(direction);
                    }
                }
                all.into()
            }
            Self::Difference(first, second) => {
                let (first, second) = (first.eval(view, ctx), second.eval(view, ctx));
                let mut all = particular(&first, view, ctx);
                let without = particular(&second, view, ctx);
                all.retain(|direction| !without.contains(direction));
                all.into()
            }
            Self::If(test, yes, no) => {
                if test.eval(ctx) {
                    yes.eval(view, ctx)
                } else {
                    no.eval(view, ctx)
                }
            }
        }
    }
}

/// One `way` for every straight line that leads that way from one site to another.
fn leads(
    ctx: &Context<'_>,
    kind: SiteType,
    from: i32,
    way: Direction,
    to: i32,
) -> impl Iterator<Item = Direction> {
    let radials = ctx.board().radials(kind, from, way);
    let lines = radials.filter(|radial| radial.leads_to(to)).count();
    std::iter::repeat_n(way, lines)
}

/// Replaces families such as `Orthogonal` by the directions that a site has.
fn particular(directions: &[Direction], view: View, ctx: &Context<'_>) -> Vec<Direction> {
    let mut all = vec![];
    for &direction in directions {
        let Some(relation) = Relation::of(direction) else {
            all.push(direction);
            continue;
        };
        for facing in ctx.board().directions_at(view.kind, view.site, relation) {
            if !all.contains(&facing.direction()) {
                all.push(facing.direction());
            }
        }
    }
    all
}

/// Draws up to `count` different directions.
fn some_of(among: &[Direction], count: i32, view: View, ctx: &mut Context<'_>) -> Vec<Direction> {
    let mut all = vec![];
    for &direction in among.iter().rev() {
        let Some(relation) = Relation::of(direction) else {
            all.push(direction);
            continue;
        };
        let here = ctx.board().directions_at(view.kind, view.site, relation).iter();
        all.extend(here.map(|facing| facing.direction()).filter(|found| !among.contains(found)));
    }
    let count = usize::try_from(count).unwrap_or(0).min(all.len());
    let mut chosen = vec![];
    while chosen.len() < count && ctx.budget.spend(1) {
        // Java draws again when it gets the same direction twice.
        if all.iter().all(|direction| chosen.contains(direction)) {
            ctx.budget.fail("A rule asks for more random directions than there are");
            break;
        }
        let drawn = all[ctx.chance.below(all.len() as u32) as usize];
        if !chosen.contains(&drawn) {
            chosen.push(drawn);
        }
    }
    chosen
}

/// The directions that a piece sees when it faces its own way.
fn relative(
    words: &[Relative],
    of: Relation,
    by_site: bool,
    view: View,
    ctx: &Context<'_>,
) -> Vec<Direction> {
    let board = ctx.board();
    if board.element(view.kind, view.site).is_none() {
        return vec![];
    }
    let known = if by_site {
        board.directions_at(view.kind, view.site, of)
    } else {
        board.directions(view.kind, of)
    };
    let piece = view.piece.or_else(|| Some(ctx.play.state.what(view.kind, view.site)));
    let component = piece.and_then(|piece| ctx.game.equipment.component(piece));
    let ahead = view.facing.or_else(|| component?.facing).unwrap_or(Facing::NORTH);
    let turns = view.rotation.unwrap_or_else(|| ctx.play.state.rotation(view.kind, view.site));
    let Some(ahead) = turned(ahead, turns, known) else {
        ctx.budget.fail("A piece turns, but the board has no directions to turn to");
        return vec![];
    };
    let mut all = Vec::with_capacity(words.len());
    for &word in words {
        match word {
            Relative::SameDirection => all.extend(last_way(view.kind, known, false, ctx)),
            Relative::OppositeDirection => all.extend(last_way(view.kind, known, true, ctx)),
            word => match word.from(ahead, known) {
                Some(found) => all.extend(found.iter().map(|facing| facing.direction())),
                None => ctx.budget.fail("A piece looks for a direction that the board lacks"),
            },
        }
    }
    all
}

/// Which way a piece faces after some turns, each to the next direction clockwise.
fn turned(ahead: Facing, turns: i32, known: &[Facing]) -> Option<Facing> {
    (0..turns).try_fold(ahead, |ahead, _| Relative::FR.from(ahead, known)?.first().copied())
}

/// The way that the last move went, or the way back.
fn last_way(kind: SiteType, known: &[Facing], back: bool, ctx: &Context<'_>) -> Vec<Direction> {
    let last = ctx.play.moves.last();
    let (from, to) = last.map_or((OFF, OFF), |m| (m.from, m.to));
    let (from, to) = if back { (to, from) } else { (from, to) };
    let ways = known.iter().map(|facing| leads(ctx, kind, from, facing.direction(), to));
    ways.map(Iterator::collect::<Vec<_>>).find(|ways| !ways.is_empty()).unwrap_or_default()
}

impl Build for Directions {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let call = match arg {
            Arg::Call(call) => call,
            Arg::Word(word) => {
                return Ok(match Relative::from_name(word.name) {
                    Some(word) => Self::seen(vec![word]),
                    None => Self::only(Direction::build(arg, b)?),
                });
            }
            arg => return Err(b.unexpected(arg, "a direction")),
        };
        let args = b.args(call);
        match call.path() {
            "functions.directions.Union" => {
                Ok(Self::Union(args.get("directions")?, args.get("directionsToRemove")?))
            }
            "functions.directions.Difference" => {
                Ok(Self::Difference(args.get("directions")?, args.get("directionsToRemove")?))
            }
            "functions.directions.If" => Ok(Self::If(
                args.get("condition")?,
                args.get("directionsOk")?,
                args.get("directionsNotOk")?,
            )),
            _ if call.has_parameter("absoluteDirection") => {
                let one: Option<Direction> = args.get("absoluteDirection")?;
                Ok(Self::Listed(match one {
                    Some(direction) => vec![direction],
                    None => args.get("absoluteDirections")?,
                }))
            }
            _ if call.has_parameter("relativeDirection") => {
                let one: Option<Relative> = args.get("relativeDirection")?;
                let words = one.map_or_else(|| args.get("relativeDirections"), |w| Ok(vec![w]))?;
                Ok(Self::Relative {
                    words: if words.is_empty() { vec![Relative::Forward] } else { words },
                    of: args.or("of", Relation::Adjacent)?,
                    by_site: args.or("bySite", false)?,
                })
            }
            _ if call.has_parameter("from") => {
                Ok(Self::Between(args.get("type")?, args.get("from")?, args.get("to")?))
            }
            _ => {
                args.pass_over(&["type"]);
                Ok(Self::Random(args.get("directions")?, args.get("num")?))
            }
        }
    }
}

impl Directions {
    /// As the piece sees them, to any neighbour.
    fn seen(words: Vec<Relative>) -> Self {
        Self::Relative { words, of: Relation::Adjacent, by_site: false }
    }
}
