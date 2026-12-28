//! Where the sites of a container are in its panel.

use std::collections::BTreeMap;

use ludii_core::board::{Board, Relation, Topology};
use ludii_core::equipment::{Container, ContainerKind};
use ludii_core::site::SiteType;

use super::look::{BoardLook, Look};
use super::shape::{Path, Pos, Step, pos};

/// The longer side of every board, measured between its outermost vertices.
pub(crate) const SPAN: f32 = 100.0;

/// The smallest and largest radius of a site next to the board.
const HAND_RADIUS: std::ops::RangeInclusive<f32> = 5.0..=9.0;

/// Where along an edge that crosses others its spot can be, the best places first.
const ALONG: [f32; 7] = [0.5, 1.0 / 3.0, 2.0 / 3.0, 0.4, 0.6, 0.25, 0.75];
/// How far from its middle towards a corner a cell can be touched, if something else is there. The
/// best places come first.
const INSIDE: [f32; 4] = [0.5, 2.0 / 3.0, 1.0 / 3.0, 5.0 / 6.0];
/// How many times each of these spots looks for a better place.
const ROUNDS: usize = 3;

/// The positions of the sites of one container.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    /// The number of the container's first site.
    first_site: usize,
    /// The kind of site that pieces go on unless a rule names another.
    own: SiteType,
    /// Where the vertices, edges and cells are.
    centres: [Vec<Pos>; 3],
    /// The lines of the edges.
    edges: Vec<Path>,
    /// Where cells are touched that have another site in their middle.
    aside: BTreeMap<usize, Pos>,
    /// Whether some edges cross, so that their middles are close together.
    pub(crate) tangled: bool,
    /// The outlines of the cells.
    outlines: Vec<Path>,
    /// The radius of a piece that fills a site.
    pub(crate) radius: f32,
    /// The top left and bottom right corners of the area that the sites take up.
    pub(crate) bounds: (Pos, Pos),
    /// The areas, besides their middles, where a touch means a site of the board's own kind.
    pub(crate) zones: Vec<Path>,
    /// How high each vertex lies. Empty for a flat board.
    pub(crate) heights: Vec<i32>,
}

impl Frame {
    /// The frame of a board, as large as its longer side allows.
    pub(crate) fn board(board: &Board, look: &Look) -> Self {
        let topology = &board.topology;
        let xs = || topology.vertices.iter().map(|v| v.centre.x);
        let ys = || topology.vertices.iter().map(|v| v.centre.y);
        let low = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
        let high = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::NEG_INFINITY, f64::max);
        let (left, right) = (low(&mut xs()), high(&mut xs()));
        let (bottom, top) = (low(&mut ys()), high(&mut ys()));
        let span = (right - left).max(top - bottom);
        let scale = if span > 0.0 && span.is_finite() { f64::from(SPAN) / span } else { 1.0 };
        let place = |x: f64, y: f64| pos(((x - left) * scale) as f32, ((top - y) * scale) as f32);
        let centres = SiteType::ALL.map(|kind| {
            let sites = topology.elements(kind).iter();
            sites.map(|site| place(site.centre.x, site.centre.y)).collect::<Vec<_>>()
        });
        let bounds = if topology.vertices.is_empty() {
            (pos(0.0, 0.0), pos(SPAN, SPAN))
        } else {
            (pos(0.0, 0.0), place(right, bottom))
        };
        let vertices = &centres[SiteType::Vertex.index()];
        let (edges, outlines) = lines(board, vertices, &look.board);
        let radius = SPAN / 2.0;
        let (zones, heights) = (vec![], vec![]);
        let mut frame = Self {
            first_site: 0,
            own: board.default_site,
            centres,
            edges,
            aside: BTreeMap::new(),
            tangled: false,
            outlines,
            radius,
            bounds,
            zones,
            heights,
        };
        frame.radius = frame.room(topology, board.default_site);
        frame.centre_curved_sites(board);
        frame.tangled = frame.crowded(SiteType::Edge, frame.radius * 0.8);
        frame.part_crossing_edges(board);
        frame
    }

    /// Moves the middle of every curved edge onto its line, and that of every cell with curved sides
    /// from between its corners to between those sides.
    fn centre_curved_sites(&mut self, board: &Board) {
        let bulges: Vec<Option<Pos>> = self.edges.iter().map(bulge).collect();
        let [_, edges, cells] = &mut self.centres;
        for (middle, bulge) in edges.iter_mut().zip(&bulges) {
            *middle = bulge.map_or(*middle, |bulge| middle.moved(bulge.x, bulge.y));
        }
        for (middle, face) in cells.iter_mut().zip(&board.graph.faces) {
            let sides = face.edges.iter().filter_map(|&edge| bulges.get(edge).copied().flatten());
            let bulges: Vec<Pos> = sides.collect();
            // One curved side counts half, like the straight one that it lies across from.
            let share = 1.0 / bulges.len().max(2) as f32;
            for bulge in bulges {
                *middle = middle.moved(bulge.x * share, bulge.y * share);
            }
        }
    }

    /// Whether two sites of a kind are closer together than this.
    fn crowded(&self, kind: SiteType, distance: f32) -> bool {
        Nearby::closest(self.centres[kind.index()].iter().copied(), distance) < distance
    }

    /// How wide the room is that a finger has on each spot of these kinds: a whole place, or less
    /// if two spots are closer together than that.
    pub(crate) fn room_for_finger(&self, kinds: &[SiteType]) -> f32 {
        Nearby::closest(self.spots(kinds), self.radius * 2.0)
    }

    /// Where the sites of these kinds are touched.
    pub(crate) fn spots(&self, kinds: &[SiteType]) -> impl Iterator<Item = Pos> {
        let spots =
            move |&kind| self.sites(kind).filter_map(move |(site, _)| self.spot(kind, site));
        kinds.iter().flat_map(spots)
    }

    /// Edges that cross in their middles are shown and touched a third of the way along instead, so
    /// that each has a spot of its own.
    fn part_crossing_edges(&mut self, board: &Board) {
        let [vertices, edges, _] = &mut self.centres;
        let near = |at: Pos| ((at.x * 10.0).round() as i32, (at.y * 10.0).round() as i32);
        let mut there = BTreeMap::<_, usize>::new();
        edges.iter().for_each(|&middle| *there.entry(near(middle)).or_default() += 1);
        for (middle, edge) in edges.iter_mut().zip(&board.graph.edges) {
            if there[&near(*middle)] > 1 {
                let [start, end] = edge.ends.map(|end| vertices[end]);
                *middle = start.towards(end, 1.0 / 3.0);
            }
        }
        // Where so many edges cross that some spots still meet, no regular pattern is left to keep.
        if self.crowded(SiteType::Edge, self.radius * 0.4) {
            self.spread_edges(board);
        }
    }

    /// Moves the spots of edges along their lines, away from each other.
    fn spread_edges(&mut self, board: &Board) {
        let room = self.radius * 0.8;
        let [vertices, edges, _] = &mut self.centres;
        let mut taken = Nearby::new(room, edges);
        for _ in 0..ROUNDS {
            for (at, edge) in edges.iter_mut().zip(&board.graph.edges) {
                taken.remove(*at);
                if taken.nearest(*at) < room {
                    let [start, end] = edge.ends.map(|end| vertices[end]);
                    let places = ALONG.map(|part| start.towards(end, part));
                    *at = taken.freest(places).unwrap_or(*at);
                }
                taken.add(*at);
            }
        }
    }

    /// A cell with another site of one of these kinds in its middle is touched somewhere else inside
    /// it, where it has enough room, or the most there is. Of two cells with the same middle, the
    /// larger one makes way.
    pub(crate) fn part_nested_cells(&mut self, kinds: &[SiteType]) {
        let close = self.radius * 0.25;
        let mut taken = Nearby::new(self.radius * 2.0, &[]);
        kinds.iter().flat_map(|kind| &self.centres[kind.index()]).for_each(|&at| taken.add(at));
        let cells = self.centres[SiteType::Cell.index()].iter().zip(&self.outlines);
        let mut cells: Vec<(usize, (&Pos, &Path))> = cells.enumerate().collect();
        cells.sort_by(|(_, (_, one)), (_, (_, other))| one.area().total_cmp(&other.area()));
        // Each cell with the largest of the smaller ones that have the same middle.
        let mut smaller = BTreeMap::new();
        let nested = cells.into_iter().map(|(cell, (&middle, outline))| {
            let about = |at: f32| (at / close).round() as i32;
            let inner = smaller.insert((about(middle.x), about(middle.y)), outline);
            (cell, middle, outline, inner)
        });
        for (cell, middle, outline, inner) in nested.collect::<Vec<_>>().into_iter().rev() {
            taken.remove(middle);
            let mut spot = middle;
            if taken.nearest(middle) < close {
                let places = off_middle(middle, outline, inner);
                let free = places.iter().find(|&&at| taken.nearest(at) >= self.radius).copied();
                spot = free.or_else(|| taken.freest(places)).unwrap_or(middle);
                self.aside.insert(cell, spot);
            }
            taken.add(spot);
        }
    }

    /// How large pieces can be without touching: the smallest cell, or half the shortest step.
    fn room(&self, topology: &Topology, default_site: SiteType) -> f32 {
        let shortest = |lengths: &mut dyn Iterator<Item = f32>| {
            lengths.filter(|&length| length > 0.01).fold(f32::INFINITY, f32::min)
        };
        let room = if default_site == SiteType::Cell {
            let mut cells = (0..topology.cells.len()).map(|cell| {
                let edges = &topology.cells[cell].edges;
                let centre = self.centres[SiteType::Cell.index()][cell];
                let away = |&edge: &usize| centre.distance(self.centres[1][edge]);
                edges.iter().map(away).sum::<f32>() / edges.len().max(1) as f32
            });
            shortest(&mut cells)
        } else {
            let vertices = &self.centres[SiteType::Vertex.index()];
            let mut steps = (0..vertices.len()).flat_map(|vertex| {
                let next =
                    topology.neighbours(SiteType::Vertex, vertex as i32, Relation::Adjacent).iter();
                next.map(move |&other| vertices[vertex].distance(vertices[other as usize]) / 2.0)
            });
            shortest(&mut steps)
        };
        if room.is_finite() { room.min(SPAN / 2.0) } else { SPAN / 2.0 }
    }

    /// The frame of a hand, deck or set of dice. Its sites are in rows about as wide as the board.
    pub(crate) fn beside(container: &Container, board: &Self, dominoes: bool) -> Self {
        let dice = matches!(container.kind, ContainerKind::Dice { .. });
        // Dominoes are long and have many dots, so they get the most room.
        let least = if dominoes {
            *HAND_RADIUS.end()
        } else if dice {
            6.0
        } else {
            0.0
        };
        let radius = board.radius.max(least).clamp(*HAND_RADIUS.start(), *HAND_RADIUS.end());
        let side = radius * 2.0;
        let in_row = ((SPAN / side) as usize).clamp(1, container.sites.max(1));
        let place = |site: usize| {
            pos((site % in_row) as f32 * side + radius, (site / in_row) as f32 * side + radius)
        };
        let cells: Vec<Pos> = (0..container.sites).map(place).collect();
        let square = |&at: &Pos| Path::rectangle(at.moved(-radius, -radius), side, side);
        let rows = container.sites.div_ceil(in_row).max(1);
        Self {
            first_site: container.first_site,
            own: SiteType::Cell,
            edges: vec![],
            aside: BTreeMap::new(),
            tangled: false,
            outlines: cells.iter().map(square).collect(),
            centres: [vec![], vec![], cells],
            radius,
            bounds: (pos(0.0, 0.0), pos(in_row as f32 * side, rows as f32 * side)),
            zones: vec![],
            heights: vec![],
        }
    }

    /// Puts the sites of one kind somewhere else.
    pub(crate) fn rearrange(&mut self, kind: SiteType, centres: Vec<Pos>, bounds: (Pos, Pos)) {
        self.centres[kind.index()] = centres;
        self.bounds = bounds;
    }

    /// The area around a site, where a touch means it.
    pub(crate) fn zone(&self, kind: SiteType, site: i32) -> Option<&Path> {
        if kind != self.own {
            return None;
        }
        self.zones.get(usize::try_from(site).ok()?.checked_sub(self.first_site)?)
    }

    /// How high a site lies.
    pub(crate) fn height(&self, kind: SiteType, site: i32) -> i32 {
        let vertex = usize::try_from(site).ok().filter(|_| kind == SiteType::Vertex);
        vertex.and_then(|vertex| self.heights.get(vertex)).copied().unwrap_or(0)
    }

    /// The middle of a site.
    pub(crate) fn centre(&self, kind: SiteType, site: i32) -> Option<Pos> {
        let site = usize::try_from(site).ok()?.checked_sub(self.first_site)?;
        self.centres[kind.index()].get(site).copied()
    }

    /// Where a site is touched and read out: its middle, unless another site is there.
    pub(crate) fn spot(&self, kind: SiteType, site: i32) -> Option<Pos> {
        let cell = usize::try_from(site).ok().filter(|_| kind == SiteType::Cell);
        let aside = cell.and_then(|cell| self.aside.get(&cell.checked_sub(self.first_site)?));
        aside.copied().or_else(|| self.centre(kind, site))
    }

    /// How far a position in a cell is from the nearest side of that cell.
    pub(crate) fn clearance(&self, cell: i32, at: Pos) -> Option<f32> {
        let outline = self.outline(cell).filter(|outline| outline.contains(at))?;
        let sides = outline.lines().into_iter().map(|(from, to)| at.distance_to_line(from, to));
        sides.reduce(f32::min)
    }

    /// The outline of a cell.
    pub(crate) fn outline(&self, cell: i32) -> Option<&Path> {
        self.outlines.get(usize::try_from(cell).ok()?.checked_sub(self.first_site)?)
    }

    /// Half the radius of a circle that is as large as a cell. It is more than `radius` only for a
    /// large cell among small ones.
    pub(crate) fn half_as_wide(&self, kind: SiteType, site: i32) -> f32 {
        let outline = self.outline(site).filter(|_| kind == SiteType::Cell);
        outline.map_or(0.0, |outline| (outline.area() / std::f32::consts::PI).sqrt() / 2.0)
    }

    /// Every site of a kind, with its middle.
    pub(crate) fn sites(&self, kind: SiteType) -> impl Iterator<Item = (i32, Pos)> {
        let first = self.first_site;
        let centres = self.centres[kind.index()].iter().enumerate();
        centres.map(move |(site, &centre)| ((site + first) as i32, centre))
    }

    /// The line of an edge of the board.
    pub(crate) fn edge(&self, edge: usize) -> Option<&Path> {
        self.edges.get(edge)
    }
}

/// Places inside a cell but not in its middle, the best ones first. If they can be, they are outside
/// a smaller cell that has the same middle.
fn off_middle(middle: Pos, outline: &Path, inner: Option<&Path>) -> Vec<Pos> {
    let places = outline.positions();
    let places = places.flat_map(|corner| INSIDE.map(|part| middle.towards(corner, part)));
    let only_there = |&at: &Pos| {
        // A place on the edge of the smaller cell is not inside it.
        let is_inner = inner.is_some_and(|inner| inner.contains(middle.towards(at, 1.01)));
        outline.contains(at) && !is_inner
    };
    let (good, others): (Vec<Pos>, Vec<Pos>) = places.partition(only_there);
    if good.is_empty() { others } else { good }
}

/// Some positions, sorted into squares so that those close to a point are found quickly.
struct Nearby {
    /// The side of a square, which is the largest distance that can be found.
    side: f32,
    squares: BTreeMap<(i32, i32), Vec<Pos>>,
}

impl Nearby {
    fn new(side: f32, positions: &[Pos]) -> Self {
        let mut nearby = Self { side: side.max(0.01), squares: BTreeMap::new() };
        positions.iter().for_each(|&at| nearby.add(at));
        nearby
    }

    /// How far apart the two closest of some positions are, or `most` if none are closer than that.
    fn closest(positions: impl IntoIterator<Item = Pos>, most: f32) -> f32 {
        let mut found = Self::new(most, &[]);
        let apart = positions.into_iter().map(|at| {
            let away = found.nearest(at);
            found.add(at);
            away
        });
        apart.fold(most, f32::min)
    }

    fn square(&self, at: Pos) -> (i32, i32) {
        ((at.x / self.side).floor() as i32, (at.y / self.side).floor() as i32)
    }

    fn add(&mut self, at: Pos) {
        self.squares.entry(self.square(at)).or_default().push(at);
    }

    /// Takes one position away that was added.
    fn remove(&mut self, at: Pos) {
        let square = self.squares.entry(self.square(at)).or_default();
        if let Some(index) = square.iter().position(|&other| other == at) {
            square.swap_remove(index);
        }
    }

    /// How far away the closest position is, or the side of a square if none is closer than that.
    fn nearest(&self, at: Pos) -> f32 {
        let (x, y) = self.square(at);
        let around = (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| (x, y)));
        let close = around.filter_map(|square| self.squares.get(&square)).flatten();
        close.map(|other| other.distance(at)).fold(self.side, f32::min)
    }

    /// The first of those places that are furthest from every position.
    fn freest(&self, places: impl IntoIterator<Item = Pos>) -> Option<Pos> {
        let free = places.into_iter().map(|place| (self.nearest(place), place));
        free.reduce(|best, next| if next.0 > best.0 { next } else { best }).map(|(_, place)| place)
    }
}

/// Where a curve from `start` to `end` is pulled to: the direction `(x, y)` that it leaves in, for a
/// part of the distance. Unless the author sets that part, it is the one that makes the curve an arc
/// of a circle.
fn pulled(start: Pos, end: Pos, (x, y): (f32, f32), part: Option<f32>) -> Pos {
    let distance = start.distance(end);
    let length = (x * x + y * y).sqrt();
    let ahead = (x * (end.x - start.x) + y * (end.y - start.y)) / (length * distance).max(1e-6);
    let reach = distance * part.unwrap_or(2.0 / (3.0 * (1.0 + ahead).max(0.5)));
    start.moved(x * reach, y * reach)
}

/// How far the middle of a curved line is from the middle between its ends, or `None` if it is
/// straight.
fn bulge(line: &Path) -> Option<Pos> {
    let [Step::Move(start), step @ Step::Cubic(_, _, end)] = line.0[..] else { return None };
    let (middle, straight) = (step.along(start, 0.5), start.towards(end, 0.5));
    Some(pos(middle.x - straight.x, middle.y - straight.y))
}

/// The line of every edge and the outline of every cell. Edges are curved if their generator says
/// which way they leave their ends and curves are wanted.
fn lines(board: &Board, vertices: &[Pos], look: &BoardLook) -> (Vec<Path>, Vec<Path>) {
    let graph = &board.graph;
    // The step along an edge, from the end it names first or the other way.
    let step = |edge: usize, forwards: bool| {
        let edge = &graph.edges[edge];
        let [from, to] = if forwards { [0, 1] } else { [1, 0] };
        let (start, end) = (vertices[edge.ends[from]], vertices[edge.ends[to]]);
        match (edge.tangents[from], edge.tangents[to]) {
            (Some(leaves), Some(arrives)) if !look.straight() => {
                let part = look.curvature();
                // Up is positive for the generators and negative here.
                let first = pulled(start, end, (leaves.x as f32, -leaves.y as f32), part);
                let second = pulled(end, start, (arrives.x as f32, -arrives.y as f32), part);
                Step::Cubic(first, second, end)
            }
            _ => Step::Line(end),
        }
    };
    let edges = graph.edges.iter().enumerate();
    let edges =
        edges.map(|(at, edge)| Path(vec![Step::Move(vertices[edge.ends[0]]), step(at, true)]));
    let cells = graph.faces.iter().map(|face| {
        let start = face.vertices.first().map(|&corner| Step::Move(vertices[corner]));
        let sides = face.edges.iter().zip(&face.vertices);
        let sides = sides.map(|(&edge, &corner)| step(edge, graph.edges[edge].ends[0] == corner));
        Path(start.into_iter().chain(sides).chain([Step::Close]).collect())
    });
    (edges.collect(), cells.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curved_line_is_part_of_a_circle() {
        // From the right of a circle around the origin to a quarter turn further.
        let (start, end) = (pos(1.0, 0.0), pos(0.0, 1.0));
        let first = pulled(start, end, (0.0, 1.0), None);
        let second = pulled(end, start, (1.0, 0.0), None);
        let half = start.towards(end, 0.5).towards(first.towards(second, 0.5), 0.75);
        assert!((half.distance(pos(0.0, 0.0)) - 1.0).abs() < 1e-3, "{half:?}");
    }

    #[test]
    fn a_curved_line_bulges_as_far_as_its_circle() {
        let (start, end) = (pos(1.0, 0.0), pos(0.0, 1.0));
        let first = pulled(start, end, (0.0, 1.0), None);
        let second = pulled(end, start, (1.0, 0.0), None);
        let curved = Path(vec![Step::Move(start), Step::Cubic(first, second, end)]);
        let out = bulge(&curved).expect("a curve");
        assert!((out.x - out.y).abs() < 1e-4 && (out.x - 0.2071).abs() < 1e-3, "{out:?}");
        assert_eq!(bulge(&Path::line([start, end])), None);
    }

    #[test]
    fn a_curve_without_length_stays_where_it_is() {
        let at = pos(3.0, 4.0);
        assert_eq!(pulled(at, at, (1.0, 0.0), None), at);
    }
}
