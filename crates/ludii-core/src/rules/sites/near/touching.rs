//! Sites that touch something: `(sites Incident ...)`, `(sites Crossing ...)`,
//! `(sites Support ...)`, `(sites Playable)`, `(sites LineOfPlay)` and `(sites Start ...)`.

use std::sync::Arc;

use crate::board::{Area, Point};
use crate::direction::Direction;
use crate::language::Call;
use crate::region::Region;
use crate::rules::{Builder, Context, Int, Result, Role, Who};
use crate::site::{OFF, SiteType};

/// Sites that touch something.
#[derive(Clone, Debug)]
pub enum Touching {
    /// The elements of one kind that touch an element of another.
    Incident { result: SiteType, of: SiteType, at: Int, owner: Option<Who> },
    /// The edges with a player's pieces that cross an edge.
    Crossing { at: Int, who: Who },
    /// Sites with something diagonally above or below them.
    Support { kind: SiteType, what: Option<Int> },
    /// Where a tile or domino can go.
    Playable,
    /// The sites where a component stood after the setup.
    Start(Int),
}

impl Touching {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> Region {
        match self {
            Self::Incident { result, of, at, owner } => {
                let at = at.eval(ctx);
                let found = incident(*result, *of, at, ctx);
                let Some(owner) = owner else { return found };
                if ctx.board().element(*of, at).is_none() {
                    return found;
                }
                let owner = owner.number(ctx);
                let everyone = owner == ctx.players() + 1;
                let owned = |&site: &i32| {
                    let who = ctx.play.state.who(*result, site);
                    who == owner || everyone && who != 0
                };
                found.iter().filter(owned).collect()
            }
            Self::Crossing { at, who } => {
                let at = at.eval(ctx);
                if at == OFF {
                    return Region::new();
                }
                crossing(at, who.number(ctx), ctx)
            }
            Self::Support { kind, what } => {
                let what = what.as_ref().map_or(OFF, |what| what.eval(ctx));
                let board = ctx.board();
                let state = &ctx.play.state;
                let holds = |site: i32| {
                    let found = state.what(*kind, site);
                    if what == OFF { found != 0 } else { found == what }
                };
                let slanted = [Direction::UNW, Direction::USW, Direction::UNE, Direction::USE];
                let supported = |&site: &i32| {
                    let mut ways = slanted.iter();
                    ways.any(|&way| board.step(*kind, site, *kind, way).next().is_some_and(holds))
                };
                let sites = board.elements(*kind).len() as i32;
                if !ctx.budget.spend(sites as u32) {
                    return Region::new();
                }
                (0..sites).filter(supported).collect()
            }
            Self::Playable => playable(ctx),
            Self::Start(component) => {
                let component = usize::try_from(component.eval(ctx)).unwrap_or(0);
                let sites = ctx.play.start_sites.get(component).filter(|_| component > 0);
                sites.cloned().unwrap_or_default()
            }
        }
    }
}

fn incident(result: SiteType, of: SiteType, at: i32, ctx: &Context<'_>) -> Region {
    let board = ctx.board();
    let Some(element) = board.element(of, at) else { return Region::new() };
    let sites = |sites: &[usize]| sites.iter().map(|&site| site as i32).collect::<Region>();
    let edges = |edge: usize| &board.edges[edge];
    let mut found = match (of, result) {
        (SiteType::Cell, SiteType::Cell) => {
            element.edges.iter().flat_map(|&e| &edges(e).cells).map(|&c| c as i32).collect()
        }
        (SiteType::Edge, SiteType::Edge) => {
            let ends = element.vertices.iter().map(|&v| &board.vertices[v]);
            ends.flat_map(|v| &v.edges).map(|&e| e as i32).collect()
        }
        // Java lists the cells beside the edges of a vertex as if they were vertices.
        (SiteType::Vertex, SiteType::Vertex) => {
            element.edges.iter().flat_map(|&e| &edges(e).cells).map(|&c| c as i32).collect()
        }
        (_, SiteType::Cell) => sites(&element.cells),
        (_, SiteType::Edge) => sites(&element.edges),
        (_, SiteType::Vertex) => sites(&element.vertices),
    };
    if of == result || (of, result) == (SiteType::Vertex, SiteType::Vertex) {
        found.remove(at);
    }
    found
}

fn crossing(at: i32, who: i32, ctx: &mut Context<'_>) -> Region {
    let board = ctx.board();
    let ends = |edge: &crate::board::Element| {
        let &[a, b] = edge.vertices.as_slice() else { return None };
        Some((board.vertices.get(a)?.centre, board.vertices.get(b)?.centre))
    };
    let Some(line) = board.element(SiteType::Edge, at).and_then(ends) else { return Region::new() };
    let shared = ctx.players() + 1;
    let state = &ctx.play.state;
    if !ctx.budget.spend(board.edges.len() as u32) {
        return Region::new();
    }
    let theirs = |site: i32| {
        if who == shared {
            state.what(SiteType::Edge, site) != 0
        } else {
            who < shared && state.who(SiteType::Edge, site) == who
        }
    };
    let others = (0..).zip(&board.edges).filter(|&(site, _)| site != at && theirs(site));
    let crossing = others.filter(|(_, edge)| ends(edge).is_some_and(|other| cross(line, other)));
    crossing.map(|(site, _)| site).collect()
}

/// Whether two lines cross well away from their ends, as Java works it out.
fn cross(a: (Point, Point), b: (Point, Point)) -> bool {
    let (xlk, ylk) = (a.1.x - a.0.x, a.1.y - a.0.y);
    let (xnm, ynm) = (b.1.x - b.0.x, b.1.y - b.0.y);
    let (xmk, ymk) = (b.0.x - a.0.x, b.0.y - a.0.y);
    let det = xnm * ylk - ynm * xlk;
    if det.abs() < 0.000_000_1 {
        return false;
    }
    let inverse = 1.0 / det;
    let s = (xnm * ymk - ynm * xmk) * inverse;
    let t = (xlk * ymk - ylk * xmk) * inverse;
    [s, t].iter().all(|&part| part > 0.01 && part < 1.0 - 0.01)
}

/// The playable cells of a board without edges. On any other board, the centre before the first
/// move, and after it the empty sites next to an occupied cell.
fn playable(ctx: &mut Context<'_>) -> Region {
    let features = ctx.play.state.layout().features();
    let boardless = features.flags.boardless;
    let cells = features.containers.first().map_or(0, |board| board.sites) as i32;
    let kind = ctx.game.default_site;
    if boardless {
        let Some(board) = ctx.play.state.container(0) else { return Region::new() };
        return (0..cells).filter(|&site| board.is_playable(site)).collect();
    }
    let board = ctx.board();
    if ctx.play.moves.len() == ctx.play.setup_moves {
        return board.area(kind, Area::Centre).iter().copied().collect();
    }
    let state = &ctx.play.state;
    let mut found = Region::new();
    let occupied: Vec<i32> =
        (0..cells).filter(|&site| !state.is_empty(SiteType::Cell, site)).collect();
    for &site in &occupied {
        if !ctx.budget.spend(1) {
            break;
        }
        for radial in board.radials(kind, site, Direction::Adjacent) {
            let beside = radial.sites().get(1).copied();
            found.extend(beside.filter(|&to| state.is_empty(kind, to)));
        }
    }
    occupied.into_iter().for_each(|site| found.remove(site));
    found
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Touching>> {
    let args = b.args(call);
    Ok(Some(match call.word() {
        "Incident" => Touching::Incident {
            result: args.get("resultType")?,
            of: args.get("of")?,
            at: args.get("at")?,
            owner: args.any(&["owner", "roleOwner"])?,
        },
        "Crossing" => Touching::Crossing {
            at: args.get("at")?,
            who: args.any(&["who", "role"])?.unwrap_or(Who::Role(Role::Mover)),
        },
        "Support" => {
            Touching::Support { kind: args.kind("elementType")?, what: args.get("index")? }
        }
        "Playable" | "LineOfPlay" => Touching::Playable,
        "Start" => {
            let piece = args.call("pid")?;
            // Java finds no sites for a list of pieces.
            piece.pass_over(&["components", "nameComponents", "state"]);
            let component = match piece.get::<Option<Arc<str>>>("nameComponent")? {
                Some(name) => Int::Const(b.equipment.index_of(&name).unwrap_or(OFF)),
                None => piece.unprepared_or("component", Int::Const(OFF))?,
            };
            Touching::Start(component)
        }
        _ => return Ok(None),
    }))
}
