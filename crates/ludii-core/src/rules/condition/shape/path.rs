//! Whether pieces on edges or vertices form a path, or a cycle, of some length.

use std::collections::BTreeSet;

use super::graph::{Edges, component};
use crate::board::Relation;
use crate::language::Call;
use crate::region::Region;
use crate::rules::{Bool, Builder, Context, Int, Range, Result, Who};
use crate::site::SiteType;

/// `(is Path ...)`. No game asks about paths of cells, or about cycles of vertices.
#[derive(Clone, Debug)]
pub struct Path {
    /// Edges or vertices.
    kind: SiteType,
    /// An edge or vertex of the path.
    at: Int,
    who: Who,
    length: Range,
    /// Whether it has to be a cycle.
    closed: Option<Bool>,
}

impl Path {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let start = self.at.eval(ctx);
        let who = self.who.number(ctx);
        let length = self.length.eval(ctx);
        let closed = self.closed.as_ref().is_some_and(|closed| closed.eval(ctx));
        let Ok(start) = usize::try_from(start) else { return false };
        match self.kind {
            SiteType::Vertex => is_vertex_path(start, who, length, ctx),
            _ if closed => is_cycle(start, who, length, ctx),
            _ => is_edge_path(start, who, length, ctx),
        }
    }
}

/// The edges of a player.
fn owned_edges(edges: &Edges, who: i32, ctx: &Context<'_>) -> Vec<usize> {
    let state = &ctx.play.state;
    (0..edges.ends.len()).filter(|&edge| state.who(SiteType::Edge, edge as i32) == who).collect()
}

/// Whether a cycle of the right length goes through an edge.
fn is_cycle(start: usize, who: i32, (min, max): (i32, i32), ctx: &Context<'_>) -> bool {
    let edges = Edges::of(ctx);
    let Some(&[first, second]) = edges.ends.get(start) else { return false };
    let owned = owned_edges(&edges, who, ctx);
    let around = component(&edges.neighbours(&owned), first, second, ctx);
    let inside = |edge: &&usize| edges.ends[**edge].iter().all(|&v| around.contains(v as i32));
    let (size, count) = (around.len() as i32, owned.iter().filter(inside).count() as i32);
    let fits = if min == max { size == min } else { max > 2 && size <= max && size > 2 };
    if size == count && fits {
        return true;
    }
    if count <= size {
        return false;
    }
    let steps = shortest(&edges, &owned, [first, second], ctx);
    min == max && steps == min || max > 2 && steps <= max
}

/// Whether the edges that hang together with an edge are one path of the right length.
fn is_edge_path(start: usize, who: i32, (min, max): (i32, i32), ctx: &Context<'_>) -> bool {
    let edges = Edges::of(ctx);
    let Some(&[first, second]) = edges.ends.get(start) else { return false };
    let owned = owned_edges(&edges, who, ctx);
    if max < min || !component(&edges.neighbours(&owned), first, second, ctx).is_empty() {
        return false;
    }
    let mut taken = Region::new();
    let mut longest = |end| edges.longest_way(&owned, (end, start), &mut taken, ctx);
    let (Some(one), Some(other)) = (longest(first), longest(second)) else { return false };
    let length = one + other + 1;
    // An edge that is not on the longest way is a branch.
    taken.len() as i32 + 1 == length && (length == min || max > min && length <= max)
}

/// Java's test for a path of vertices that is not a cycle. The start can belong to anyone.
fn is_vertex_path(start: usize, who: i32, (min, max): (i32, i32), ctx: &Context<'_>) -> bool {
    let board = ctx.board();
    if start >= board.vertices.len() {
        return false;
    }
    let owned_beside = |vertex: usize| {
        let beside = board.neighbours(SiteType::Vertex, vertex as i32, Relation::Adjacent).iter();
        let owned = beside.filter(|&&to| ctx.play.state.who(SiteType::Vertex, to) == who);
        owned.map(|&to| to as usize).filter(|&to| to != vertex).collect()
    };
    let next: Vec<Vec<usize>> = (0..board.vertices.len()).map(owned_beside).collect();
    let beside = &next[start];
    if beside.is_empty() && (min == 1 || max == 1) {
        return true;
    }
    // Java looks for a cycle through the first vertex of the board if there is none beside.
    let second = beside.first().copied().unwrap_or(0);
    if !component(&next, start, second, ctx).is_empty() {
        return false;
    }
    // Java does not measure a path that may have several lengths.
    if min != max {
        return max > min;
    }
    let size = match beside[..] {
        [_] => way_on(&next, start, (start, None), ctx),
        [a, b] => {
            let one = way_on(&next, start, (a, None), ctx);
            let other = way_on(&next, start, (b, Some(a)), ctx);
            one.zip(other).map(|(one, other)| one + other + 1)
        }
        _ => None,
    };
    size == Some(min)
}

/// How many vertices are on the way from a vertex, itself included, until there is no way on.
/// Gives nothing at a fork, or if the way never ends.
fn way_on(
    next: &[Vec<usize>],
    start: usize,
    (mut vertex, mut parent): (usize, Option<usize>),
    ctx: &Context<'_>,
) -> Option<i32> {
    for count in 1..=next.len() {
        if next[vertex].len() > 2 || !ctx.budget.spend(1) {
            return None;
        }
        let on = next[vertex].iter().find(|&&to| Some(to) != parent && to != start);
        let Some(&on) = on else { return i32::try_from(count).ok() };
        (vertex, parent) = (on, Some(vertex));
    }
    None
}

/// How many vertices are on the way from one end of an edge to the other without taking it. Java
/// visits the waiting vertex with the lowest number first, which need not find the shortest way.
fn shortest(edges: &Edges, owned: &[usize], [from, to]: [usize; 2], ctx: &Context<'_>) -> i32 {
    let next = edges.neighbours(owned);
    let mut distance = vec![i32::MAX; next.len()];
    let mut back = vec![0; next.len()];
    let mut visited = Region::new();
    let mut waiting = BTreeSet::from([from]);
    distance[from] = 0;
    back[from] = from;
    while let Some(vertex) = waiting.pop_first() {
        if vertex == to || !ctx.budget.spend(1) {
            break;
        }
        if visited.contains(vertex as i32) {
            continue;
        }
        visited.insert(vertex as i32);
        for &neighbour in &next[vertex] {
            let direct = [vertex, neighbour] == [from, to] || [vertex, neighbour] == [to, from];
            if !direct && distance[neighbour] > distance[vertex] + 1 {
                distance[neighbour] = distance[vertex] + 1;
                back[neighbour] = vertex;
                waiting.insert(neighbour);
            }
        }
    }
    let mut at = to;
    let mut count = 1;
    while back[at] != at && count <= next.len() as i32 {
        count += 1;
        at = back[at];
    }
    count
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Path> {
    let args = b.args(call);
    let kind = args.get::<SiteType>("type")?;
    let closed: Option<Bool> = args.get("closed")?;
    if kind == SiteType::Cell || kind == SiteType::Vertex && closed.is_some() {
        return Err(b.unsupported(call));
    }
    Ok(Path {
        kind,
        at: args.or("from", Int::last_to())?,
        who: args.one_of(&["role", "who"])?,
        length: args.get("length")?,
        closed,
    })
}
