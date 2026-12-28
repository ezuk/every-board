//! Numbers about what is near a site.

use crate::board::Relation;
use crate::direction::{Direction, Relative};
use crate::language::Call;
use crate::rules::range::INFINITY;
use crate::rules::steps::StepMove;
use crate::rules::{Builder, Context, Directions, Int, Result, Role, Sites, View, Who};
use crate::site::{OFF, SiteType};

/// A site or a number of steps, seen from another site.
#[derive(Clone, Debug)]
pub enum Near {
    /// The site some steps ahead in a direction.
    Ahead { kind: SiteType, site: Int, steps: Int, directions: Directions },
    /// The number of steps to the nearest of some sites.
    Steps { kind: SiteType, from: Int, to: Targets, step: Option<StepMove> },
    /// The number of neighbours across a side.
    Orthogonal { kind: SiteType, at: Targets },
    /// How many of the pieces that hold up a site are of some kind.
    Below { kind: SiteType, site: Int, holders: Holders },
    /// The edge between two vertices.
    Edge(Int, Int),
}

/// One site or a set of sites.
#[derive(Clone, Debug)]
pub enum Targets {
    /// One site.
    Site(Int),
    /// Each of a set.
    Sites(Sites),
}

impl Targets {
    /// The sites. A negative number stands for none.
    fn eval(&self, ctx: &mut Context<'_>) -> Vec<i32> {
        match self {
            Self::Site(site) => {
                Some(site.eval(ctx)).filter(|&site| site >= 0).into_iter().collect()
            }
            Self::Sites(sites) => sites.eval(ctx).iter().collect(),
        }
    }
}

/// Which pieces below a site count.
#[derive(Clone, Debug)]
pub enum Holders {
    /// Those of a player.
    Of(Who),
    /// These components.
    Components(Vec<Int>),
}

impl Near {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Ahead { kind, site, steps, directions } => {
                ahead(*kind, site, steps, directions, ctx)
            }
            Self::Steps { kind, from, to, step } => {
                let from = from.eval(ctx);
                let to = to.eval(ctx);
                count_steps(*kind, from, to, step.as_ref(), ctx)
            }
            Self::Orthogonal { kind, at } => {
                let board = ctx.board();
                let at = at.eval(ctx).first().copied().unwrap_or(OFF);
                let Some(element) = board.element(*kind, at) else { return OFF };
                let count = match kind {
                    // Java counts the edges at both ends, this edge included.
                    SiteType::Edge => {
                        let ends = element.vertices.iter().map(|&v| &board.vertices[v]);
                        ends.map(|end| end.edges.len()).sum()
                    }
                    kind => board.neighbours(*kind, at, Relation::Orthogonal).len(),
                };
                count as i32
            }
            Self::Below { kind, site, holders } => below(*kind, site, holders, ctx),
            Self::Edge(a, b) => {
                let (a, b) = (a.eval(ctx), b.eval(ctx));
                let board = ctx.board();
                let (Some(first), Ok(b)) = (board.element(SiteType::Vertex, a), usize::try_from(b))
                else {
                    return OFF;
                };
                let joins = |&&edge: &&usize| {
                    let ends = &board.edges[edge].vertices;
                    a >= 0 && ends.contains(&b) && (a as usize != b || ends.iter().all(|&v| v == b))
                };
                first.edges.iter().find(joins).map_or(OFF, |&edge| edge as i32)
            }
        }
    }
}

fn ahead(
    kind: SiteType,
    site: &Int,
    steps: &Int,
    directions: &Directions,
    ctx: &mut Context<'_>,
) -> i32 {
    let site = site.eval(ctx);
    let steps = steps.eval(ctx);
    let board = ctx.board();
    // Java crashes on a site beyond the board.
    if board.element(kind, site).is_none() {
        return OFF;
    }
    let last = match directions {
        Directions::Relative { words, .. } => words.first().copied(),
        _ => None,
    };
    let way = match last {
        Some(word @ (Relative::SameDirection | Relative::OppositeDirection)) => {
            last_way(kind, word == Relative::OppositeDirection, ctx)
        }
        _ => directions.eval(View::from(kind, site), ctx).first().copied(),
    };
    let Some(way) = way else { return site };
    let Ok(steps) = usize::try_from(steps) else { return site };
    let mut lines = board.radials(kind, site, way);
    let found = lines.find_map(|line| line.sites().get(steps).copied().filter(|_| steps > 0));
    found.unwrap_or(site)
}

/// The way from the start of the move being looked at to its end, or back. Without a move to look
/// at, the last move counts. Java takes the last direction that fits.
fn last_way(kind: SiteType, back: bool, ctx: &Context<'_>) -> Option<Direction> {
    let last = ctx.play.moves.last();
    let or_last = |seen: i32, last: i32| if seen == OFF { last } else { seen };
    let from = or_last(ctx.vars.from, last.map_or(OFF, |m| m.from));
    let to = or_last(ctx.vars.to, last.map_or(OFF, |m| m.to));
    let (from, to) = if back { (to, from) } else { (from, to) };
    let board = ctx.board();
    let leads = |way: &Direction| {
        let mut lines = board.radials(kind, from, *way);
        lines.any(|line| line.sites().iter().skip(1).any(|&site| site == to))
    };
    let known = board.directions(kind, Relation::All).iter();
    known.map(|facing| facing.direction()).filter(leads).last()
}

fn count_steps(
    kind: SiteType,
    from: i32,
    mut to: Vec<i32>,
    step: Option<&StepMove>,
    ctx: &mut Context<'_>,
) -> i32 {
    if from < 0 || to.is_empty() {
        return 0;
    }
    let board = ctx.board();
    let sites = board.elements(kind).len() as i32;
    let Some(step) = step else {
        // Java crashes if no rule that it asks for its flags counts steps.
        let Some(relation) = ctx.game.step_relation else { return 0 };
        let distances = board.distances(kind, from, relation, ctx.budget);
        // A site out of reach counts as no steps away.
        let away = to.iter().filter_map(|&site| distances.get(usize::try_from(site).ok()?));
        return away.copied().min().unwrap_or(0);
    };
    if from >= sites {
        return INFINITY;
    }
    to.retain(|&site| site < sites);
    if to.is_empty() {
        return INFINITY;
    }
    if to.contains(&from) {
        return 0;
    }
    let mut reach = step.start(kind, from, ctx);
    let mut steps = 1;
    while !reach.layer().is_empty() {
        if reach.layer().iter().any(|site| to.contains(site)) {
            return steps;
        }
        reach.advance(ctx);
        steps += 1;
    }
    INFINITY
}

fn below(kind: SiteType, site: &Int, holders: &Holders, ctx: &mut Context<'_>) -> i32 {
    let site = site.eval(ctx);
    let components: Vec<i32> = match holders {
        Holders::Components(components) => components.iter().map(|c| c.eval(ctx)).collect(),
        Holders::Of(_) => vec![],
    };
    let board = ctx.board();
    let Some(vertex) = board.element(SiteType::Vertex, site) else { return OFF };
    if vertex.layer == 0 {
        return 0;
    }
    let mut count = 0;
    for below in board.step(kind, site, kind, Direction::Downward) {
        let counts = match holders {
            Holders::Of(player) => {
                let player = player.number(ctx);
                ctx.play.state.who(SiteType::Vertex, below) == player
            }
            Holders::Components(_) => {
                components.contains(&ctx.play.state.what(SiteType::Vertex, below))
            }
        };
        count += i32::from(counts);
    }
    count
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Near>> {
    let args = b.args(call);
    let kind = || args.kind("type");
    Ok(Some(match (call.path(), call.word()) {
        ("functions.ints.board.Ahead", _) => Near::Ahead {
            kind: kind()?,
            site: args.get("site")?,
            steps: args.or("steps", Int::Const(1))?,
            directions: args.or(
                "directions",
                Directions::Relative {
                    words: vec![Relative::Forward],
                    of: Relation::Adjacent,
                    by_site: false,
                },
            )?,
        },
        ("functions.ints.iterator.Edge", _) => Near::Edge(args.get("vA")?, args.get("vB")?),
        ("functions.ints.count.Count", "Steps") => {
            let step = if args.has("stepMove") { Some(StepMove::build(call, b)?) } else { None };
            // The flags of the game say how all its rules count steps.
            args.pass_over(&["relation"]);
            let to = if args.has("site2") {
                Targets::Site(args.get("site2")?)
            } else {
                Targets::Sites(args.get("region2")?)
            };
            Near::Steps { kind: kind()?, from: args.get("site1")?, to, step }
        }
        ("functions.ints.count.Count", "Orthogonal") => {
            args.pass_over(&["name", "who", "what", "whats"]);
            let at = if args.has("in") {
                Targets::Sites(args.get("in")?)
            } else {
                Targets::Site(args.or("at", Int::last_to())?)
            };
            Near::Orthogonal { kind: kind()?, at }
        }
        ("functions.ints.count.Count", "SitesPlatformBelow") => {
            args.pass_over(&["name", "in"]);
            let holders = if args.has("whats") {
                Holders::Components(args.get("whats")?)
            } else if args.has("what") {
                Holders::Components(vec![args.get("what")?])
            } else {
                Holders::Of(args.or("who", Who::Role(Role::Mover))?)
            };
            Near::Below { kind: kind()?, site: args.or("at", Int::to())?, holders }
        }
        _ => return Ok(None),
    }))
}
