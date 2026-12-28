//! What the pieces on edges form, seen as a graph: trees, their centres and regular graphs.

use crate::language::Call;
use crate::region::Region;
use crate::rules::{Bool, Builder, Context, Int, Result, Who};
use crate::site::{OFF, SiteType};

/// Which shape the graph should have.
#[derive(Clone, Debug)]
enum Form {
    /// No cycle.
    Tree,
    /// A tree that reaches every vertex.
    SpanningTree,
    /// A spanning tree whose inner edges form one path.
    Caterpillar,
    /// Whether the last move went to the middle of its tree.
    TreeCentre,
    /// Every vertex has as many neighbours as every other.
    Regular {
        /// How many, or whatever the first vertex with any has.
        degree: Option<Int>,
        odd: Option<Bool>,
        even: Option<Bool>,
    },
}

/// A condition about the graph of a player's edges.
#[derive(Clone, Debug)]
pub struct Graph {
    form: Form,
    who: Who,
}

/// The two ends of every edge of the board.
pub(super) struct Edges {
    pub(super) ends: Vec<[usize; 2]>,
    pub(super) vertices: usize,
}

impl Edges {
    /// The edges of the board, or none if there is no work left for going through them all.
    pub(super) fn of(ctx: &Context<'_>) -> Self {
        let board = ctx.board();
        let work_left = ctx.budget.spend(board.edges.len() as u32);
        let vertices = board.vertices.len();
        let end = |edge: &[usize], at: usize| {
            edge.get(at).copied().filter(|&v| v < vertices).unwrap_or(0)
        };
        let ends = board.edges.iter().map(|e| [end(&e.vertices, 0), end(&e.vertices, 1)]);
        let ends = if vertices == 0 || !work_left { vec![] } else { ends.collect() };
        Self { ends, vertices }
    }

    /// The neighbours of every vertex along some edges, in the order of the edges.
    pub(super) fn neighbours(&self, edges: &[usize]) -> Vec<Vec<usize>> {
        let mut all = vec![vec![]; self.vertices];
        for &edge in edges {
            let [a, b] = self.ends[edge];
            all[a].push(b);
            all[b].push(a);
        }
        all
    }

    /// How many edges the longest way from a vertex takes, without going back along the edge that
    /// led to it. Marks every edge on the ways. Gives nothing if two ways meet.
    pub(super) fn longest_way(
        &self,
        among: &[usize],
        (vertex, edge): (usize, usize),
        taken: &mut Region,
        ctx: &Context<'_>,
    ) -> Option<i32> {
        let mut beside = vec![vec![]; self.vertices];
        for &edge in among {
            let [a, b] = self.ends[edge];
            beside[a].push((b, edge));
            beside[b].push((a, edge));
        }
        let mut seen = vec![false; self.vertices];
        seen[vertex] = true;
        let mut longest = 0;
        let mut waiting = vec![(vertex, edge, 0)];
        while let Some((vertex, previous, length)) = waiting.pop() {
            if !ctx.budget.spend(1) {
                return None;
            }
            longest = longest.max(length);
            for &(to, edge) in beside[vertex].iter().filter(|&&(_, edge)| edge != previous) {
                if std::mem::replace(&mut seen[to], true) {
                    return None;
                }
                taken.insert(edge as i32);
                waiting.push((to, edge, length + 1));
            }
        }
        Some(longest)
    }
}

/// The vertices that stay joined to `first` whichever single link is taken away, if `second` is
/// one of them. `next` has the vertices that each vertex leads to.
pub(super) fn component(
    next: &[Vec<usize>],
    first: usize,
    second: usize,
    ctx: &Context<'_>,
) -> Region {
    // Tarjan's search: a vertex that nothing below leads above closes its component.
    let mut found = vec![0; next.len()];
    let mut low = vec![0; next.len()];
    let mut is_open = vec![false; next.len()];
    let mut open = vec![first];
    let mut path = vec![(first, first, 0)];
    (found[first], low[first], is_open[first]) = (1, 1, true);
    let mut count = 1;
    while let Some(&(vertex, parent, at)) = path.last() {
        if !ctx.budget.spend(1) {
            return Region::new();
        }
        let top = path.len() - 1;
        if let Some(&to) = next[vertex].get(at) {
            path[top].2 += 1;
            if found[to] == 0 {
                count += 1;
                (found[to], low[to], is_open[to]) = (count, count, true);
                open.push(to);
                path.push((to, vertex, 0));
            } else if to != parent && is_open[to] {
                low[vertex] = low[vertex].min(found[to]);
            }
            continue;
        }
        path.pop();
        if low[vertex] == found[vertex] {
            let start = open.iter().rposition(|&v| v == vertex).unwrap_or(0);
            let component: Region = open.drain(start..).map(|v| v as i32).collect();
            component.iter().for_each(|v| is_open[v as usize] = false);
            if component.contains(first as i32) && component.contains(second as i32) {
                return component;
            }
        }
        if vertex != first {
            low[parent] = low[parent].min(low[vertex]);
        }
    }
    Region::new()
}

/// Trees that grow as edges are joined.
struct Forest {
    parent: Vec<Option<usize>>,
    joined: usize,
}

impl Forest {
    /// Joins edges in order, or gives nothing if they close a cycle.
    fn of(edges: &Edges, among: impl IntoIterator<Item = usize>) -> Option<Self> {
        let mut forest = Self { parent: vec![None; edges.vertices], joined: 0 };
        for edge in among {
            let [a, b] = edges.ends[edge];
            let (a, b) = (forest.root(a), forest.root(b));
            if a == b {
                return None;
            }
            forest.parent[b].get_or_insert(b);
            forest.parent[a] = Some(b);
            forest.joined += 1;
        }
        Some(forest)
    }

    fn root(&self, mut vertex: usize) -> usize {
        while let Some(&Some(parent)) = self.parent.get(vertex) {
            if parent == vertex {
                break;
            }
            vertex = parent;
        }
        vertex
    }
}

impl Graph {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        let last = ctx.play.moves.last().map_or(OFF, |m| m.final_to());
        let centre = matches!(self.form, Form::TreeCentre);
        if last == OFF && !centre {
            return false;
        }
        let mut who = self.who.number(ctx);
        // Nobody stands for whatever the last edge holds.
        if who == 0 && !centre {
            who = ctx.play.state.what(SiteType::Edge, last).max(1);
        }
        let edges = Edges::of(ctx);
        let everyone = centre && who == ctx.players() + 1;
        let state = &ctx.play.state;
        let among: Vec<usize> = (0..edges.ends.len())
            .filter(|&edge| {
                let site = edge as i32;
                match () {
                    () if everyone => state.what(SiteType::Edge, site) != 0,
                    () if centre => who <= ctx.players() && state.who(SiteType::Edge, site) == who,
                    () => state.what(SiteType::Edge, site) == who,
                }
            })
            .collect();
        match &self.form {
            Form::Tree => Forest::of(&edges, among).is_some(),
            Form::SpanningTree => spans(&edges, &among),
            Form::Caterpillar => spans(&edges, &among) && is_caterpillar(&edges, &among, ctx),
            Form::TreeCentre => {
                usize::try_from(last).is_ok_and(|site| is_centre(&edges, &among, site, ctx))
            }
            Form::Regular { degree, odd, even } => {
                let odd = odd.as_ref().is_some_and(|odd| odd.eval(ctx));
                let even = even.as_ref().is_some_and(|even| even.eval(ctx));
                let asked = degree.as_ref().map_or(0, |degree| degree.eval(ctx));
                let next = edges.neighbours(&among);
                let degrees: Vec<i32> = next
                    .iter()
                    .map(|to| to.iter().map(|&v| v as i32).collect::<Region>().len() as i32)
                    .collect();
                let degree = match asked {
                    0 => degrees.iter().copied().find(|&degree| degree != 0).unwrap_or(0),
                    asked => asked,
                };
                degrees.iter().all(|&other| other == degree)
                    && if odd { degree % 2 == 1 } else { !even || degree % 2 == 0 }
            }
        }
    }
}

fn spans(edges: &Edges, among: &[usize]) -> bool {
    let forest = Forest::of(edges, among.iter().copied());
    forest.is_some_and(|forest| forest.joined + 1 == edges.vertices)
}

/// Whether the edges of a tree that do not end in a leaf form one path.
fn is_caterpillar(edges: &Edges, among: &[usize], ctx: &Context<'_>) -> bool {
    let next = edges.neighbours(among);
    let inner: Vec<usize> = among
        .iter()
        .copied()
        .filter(|&edge| edges.ends[edge].iter().all(|&v| next[v].len() > 1))
        .collect();
    // A star has no inner edge. Java crashes on it.
    let Some(&first) = inner.first() else { return true };
    let mut taken = Region::new();
    let mut longest = |end| edges.longest_way(&inner, (end, first), &mut taken, ctx);
    let [a, b] = edges.ends[first];
    let (Some(one), Some(other)) = (longest(a), longest(b)) else { return false };
    one + other + 1 == inner.len() as i32
}

/// Java takes the number of the last edge for the number of a vertex, and asks whether that vertex
/// is in the middle of a tree.
fn is_centre(edges: &Edges, among: &[usize], site: usize, ctx: &Context<'_>) -> bool {
    let Some(forest) = Forest::of(edges, among.iter().copied()) else { return false };
    let next: Vec<Region> =
        edges.neighbours(among).iter().map(|to| to.iter().map(|&v| v as i32).collect()).collect();
    // Only vertices with an edge are in a tree.
    let tree: Region = if forest.parent.get(site).is_some_and(Option::is_some) {
        let root = forest.root(site);
        let members = (0..edges.vertices).filter(|&v| forest.parent[v].is_some());
        members.filter(|&v| forest.root(v) == root).map(|v| v as i32).collect()
    } else {
        Region::new()
    };
    let centre = tree.iter().next().map_or(0, |first| middle(&next, first as usize, ctx));
    if site == centre {
        return true;
    }
    let (Some(here), Some(there)) = (next.get(site), next.get(centre)) else { return false };
    if here.len() == 1 && there.len() == 1 {
        return true;
    }
    here.contains(centre as i32) && depth(&next, site, &tree) == depth(&next, centre, &tree)
}

/// Goes down from the root of a tree into any branch with more than half of its vertices.
fn middle(next: &[Region], root: usize, ctx: &Context<'_>) -> usize {
    // Every vertex after its parent, then the sizes of the branches from the leaves up.
    let mut order = vec![(root, root)];
    let mut seen = 0;
    while let Some(&(vertex, parent)) = order.get(seen) {
        seen += 1;
        if !ctx.budget.spend(1) {
            return root;
        }
        let children = next[vertex].iter().map(|v| v as usize).filter(|&v| v != parent);
        order.extend(children.map(|child| (child, vertex)));
    }
    let mut size = vec![1; next.len()];
    for &(vertex, parent) in order.iter().skip(1).rev() {
        size[parent] += size[vertex];
    }
    let half = order.len() / 2;
    let (mut vertex, mut parent) = (root, root);
    while let Some(heavy) =
        next[vertex].iter().map(|v| v as usize).find(|&v| v != parent && size[v] > half)
    {
        (vertex, parent) = (heavy, vertex);
    }
    vertex
}

/// How many vertices a walk sees that always takes the first one it has not seen.
fn depth(next: &[Region], from: usize, tree: &Region) -> i32 {
    let mut left = tree.clone();
    let mut vertex = from as i32;
    let mut count = 0;
    loop {
        left.remove(vertex);
        count += 1;
        let beside = next.get(vertex as usize);
        match beside.and_then(|beside| beside.iter().find(|&v| left.contains(v))) {
            Some(to) => vertex = to,
            None => return count,
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Graph> {
    let args = b.args(call);
    let form = match call.word() {
        "Tree" => Form::Tree,
        "SpanningTree" => Form::SpanningTree,
        "CaterpillarTree" => Form::Caterpillar,
        "TreeCentre" => Form::TreeCentre,
        _ => {
            Form::Regular { degree: args.get("k")?, odd: args.get("odd")?, even: args.get("even")? }
        }
    };
    Ok(Graph { form, who: args.one_of(&["role", "who"])? })
}
