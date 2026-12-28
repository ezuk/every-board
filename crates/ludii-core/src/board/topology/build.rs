//! Finds everything that a [`Topology`] knows about the graph of a board.

use std::collections::{BTreeSet, HashSet};

use super::{Element, TOLERANCE, Topology, number};
use crate::board::areas::Area;
use crate::board::distances::to_nearest;
use crate::board::geometry::{Point, ascending, segments_intersect};
use crate::board::graph::Graph;
use crate::board::lists::Lists;
use crate::board::measure::{Measures, Situation, property};
use crate::board::radials::radials;
use crate::board::relations::Relations;
use crate::board::steps::{Steps, steps};
use crate::board::work::{Work, invalid};
use crate::direction::Direction;
use crate::error::Error;
use crate::site::SiteType;

/// What about a board changes how its rows, columns and layers are numbered.
#[derive(Clone, Copy)]
pub(in crate::board) struct Numbering {
    pub(in crate::board) boardless: bool,
    pub(in crate::board) three_dimensions: bool,
}

impl Topology {
    /// Finds what the sites of a graph touch, which lines and areas they are in, and what leads
    /// from one to another.
    pub(in crate::board) fn build(
        graph: &Graph,
        mut measures: Measures,
        numbering: Numbering,
        work: Work,
    ) -> Result<Self, Error> {
        work.charge(graph.size())?;
        let [vertices, edges, cells] =
            SiteType::ALL.map(|kind| elements(graph, &mut measures, kind));
        let mut topology = Self { cells, edges, vertices, ..Self::default() };
        connect(graph, &mut topology);
        topology.steps = steps(graph, work)?;
        topology.used = directions_used(&topology.steps);
        for kind in SiteType::ALL {
            let k = kind.index();
            topology.radials[k] = radials(graph, &topology.steps, kind, topology.used, work)?;
            topology.relations[k] = Relations::new(&topology.steps, kind, work)?;
            topology.areas[k] = areas(topology.elements(kind), work)?;

            let duplicate = measures.duplicate_coordinates[k];
            let elements = topology.elements_mut(kind);
            let lines = lines(elements, duplicate, numbering, work)?;
            if duplicate && !numbering.boardless {
                relabel(elements);
                let doubled = doubled(elements);
                topology.doubled[k] = doubled;
            }
            topology.lines[k] = lines;
            if !numbering.boardless && !topology.elements(kind).is_empty() {
                topology.goals[k] = goals(&topology, kind, work)?;
            }
        }
        // Java shows the number of an edge in place of a coordinate.
        for (id, edge) in topology.edges.iter_mut().enumerate() {
            edge.label = id.to_string();
        }
        crossings(graph, &mut topology.edges, work)?;
        Ok(topology)
    }

    fn elements_mut(&mut self, kind: SiteType) -> &mut [Element] {
        match kind {
            SiteType::Vertex => &mut self.vertices,
            SiteType::Edge => &mut self.edges,
            SiteType::Cell => &mut self.cells,
        }
    }
}

/// The elements of one kind with what was measured of them. They do not touch anything yet.
fn elements(graph: &Graph, measures: &mut Measures, kind: SiteType) -> Vec<Element> {
    let properties = std::mem::take(&mut measures.properties[kind.index()]);
    let situations = std::mem::take(&mut measures.situations[kind.index()]);
    let measured = properties.into_iter().zip(situations).enumerate();
    measured
        .map(|(id, (bits, situation))| element(graph.position(kind, id), bits, situation))
        .collect()
}

/// Every direction that some step is listed under, as bits.
fn directions_used(steps: &Steps) -> u64 {
    let listed = || steps.iter().flat_map(Lists::iter).flatten();
    let used = Direction::EVERY.iter().filter(|&&d| listed().any(|step| step.goes_to_kind(d)));
    used.fold(0, |all, direction| all | direction.bit())
}

/// The sites of each [`Area`].
fn areas(elements: &[Element], work: Work) -> Result<Lists<i32>, Error> {
    work.charge(elements.len() * Area::ALL.len() + 1)?;
    let mut areas = Lists::default();
    for area in Area::ALL {
        areas.push(with_property(elements, area.property()));
    }
    Ok(areas)
}

fn with_property(elements: &[Element], property: u64) -> impl Iterator<Item = i32> {
    let sites = (0..).zip(elements);
    sites.filter(move |(_, e)| e.properties & property != 0).map(|(site, _)| site)
}

/// The sites of each [`Line`](super::Line): the rows, columns, layers and phases, in that order.
fn lines(
    elements: &mut [Element],
    duplicate: bool,
    Numbering { boardless, three_dimensions }: Numbering,
    work: Work,
) -> Result<[Lists<i32>; 4], Error> {
    let recount_by_place = duplicate || three_dimensions;
    let rows = if recount_by_place {
        recount(elements, |e| e.centre.y, |e, row| e.row = row, work)?
    } else {
        gather(elements, |e| e.row, work)?
    };
    let columns = if recount_by_place {
        recount(elements, |e| e.centre.x, |e, column| e.column = column, work)?
    } else {
        gather(elements, |e| e.column, work)?
    };
    let layers = match (boardless, duplicate) {
        (true, _) => Lists::default(),
        (false, true) => restack(elements, work)?,
        (false, false) => gather(elements, |e| e.layer, work)?,
    };
    let mut phases = Lists::default();
    for phase in 0..6 {
        work.charge(elements.len() + 1)?;
        phases.push(with_property(elements, property::PHASE_0 << phase));
    }
    Ok([rows, columns, layers, phases])
}

/// How far every site of one kind is from each [`Goal`](super::Goal).
fn goals(topology: &Topology, kind: SiteType, work: Work) -> Result<[Vec<i32>; 3], Error> {
    let mut goals: [Vec<i32>; 3] = Default::default();
    let seeds = [Area::Corners, Area::Perimeter, Area::Centre];
    for (goal, area) in goals.iter_mut().zip(seeds) {
        let seeds = topology.areas[kind.index()].get(area as usize);
        let relations = &topology.relations[kind.index()];
        *goal = to_nearest(relations, topology.elements(kind).len(), seeds, &mut |units| {
            work.charge(units).is_ok()
        });
        work.charge(1)?;
    }
    Ok(goals)
}

fn element(centre: Point, properties: u64, situation: Situation) -> Element {
    let phase = (0..6).rev().find(|p| properties & (property::PHASE_0 << p) != 0);
    Element {
        centre,
        label: situation.label,
        row: situation.row,
        column: situation.column,
        layer: situation.layer,
        properties,
        phase: phase.unwrap_or(0),
        ..Element::default()
    }
}

/// Fills in what each element touches.
fn connect(graph: &Graph, topology: &mut Topology) {
    let Topology { cells, edges, vertices, .. } = topology;
    for (id, vertex) in vertices.iter_mut().enumerate() {
        vertex.vertices.push(id);
    }
    for (id, (edge, out)) in graph.edges.iter().zip(edges.iter_mut()).enumerate() {
        out.edges.push(id);
        out.vertices.extend(edge.ends);
        for end in edge.ends {
            vertices[end].edges.push(id);
        }
    }
    for (id, (face, out)) in graph.faces.iter().zip(cells).enumerate() {
        out.cells.push(id);
        for &v in &face.vertices {
            out.vertices.push(v);
            vertices[v].cells.push(id);
        }
        for &e in &face.edges {
            out.edges.push(e);
            edges[e].cells.push(id);
        }
    }
}

/// Numbers rows or columns by the distinct positions found on the ground, and lists them.
fn recount(
    elements: &mut [Element],
    of: impl Fn(&Element) -> f64,
    set: impl Fn(&mut Element, i32),
    work: Work,
) -> Result<Lists<i32>, Error> {
    let mut places: Vec<f64> = vec![];
    for element in elements.iter().filter(|e| e.centre.z == 0.0) {
        work.charge(places.len() + 1)?;
        let at = of(element);
        if !places.iter().any(|place| (at - place).abs() < TOLERANCE) {
            places.push(at);
        }
    }
    places.sort_by(|a, b| ascending(*a, *b));
    let mut lines = Lists::default();
    for (n, place) in (0..).zip(places) {
        work.charge(elements.len())?;
        let mut line = vec![];
        for (site, element) in (0..).zip(elements.iter_mut()) {
            if (of(element) - place).abs() < TOLERANCE {
                set(element, n);
                line.push(site);
            }
        }
        lines.push(line);
    }
    Ok(lines)
}

/// Lists the rows, columns or layers that the elements already number.
fn gather(
    elements: &[Element],
    of: impl Fn(&Element) -> i32,
    work: Work,
) -> Result<Lists<i32>, Error> {
    let mut numbered: Vec<(usize, i32)> =
        (0..).zip(elements).map(|(site, e)| (number(of(e)), site)).collect();
    numbered.sort_unstable();
    let count = numbered.last().map_or(0, |last| last.0.saturating_add(1));
    work.charge(elements.len().saturating_add(count))?;
    let mut lines = Lists::default();
    let mut rest = &numbered[..];
    for n in 0..count {
        let here = rest.iter().take_while(|entry| entry.0 == n).count();
        lines.push(rest[..here].iter().map(|entry| entry.1));
        rest = &rest[here..];
    }
    Ok(lines)
}

/// Numbers layers by the distinct heights, for kinds whose coordinates are recounted.
fn restack(elements: &mut [Element], work: Work) -> Result<Lists<i32>, Error> {
    let mut heights: Vec<f64> = vec![];
    for element in elements.iter() {
        work.charge(heights.len() + 1)?;
        let z = element.centre.z;
        if heights.is_empty() {
            heights.push(z);
            continue;
        }
        // Java inserts one place after where the height belongs, and fails past the end.
        if let Some(place) = missing(&heights, z) {
            if place >= heights.len() {
                return Err(invalid("The layers of this board cannot be counted"));
            }
            heights.insert(place + 1, z);
        }
    }
    let mut layers = Lists::default();
    for (n, height) in (0..).zip(heights) {
        work.charge(elements.len())?;
        let mut layer = vec![];
        for (site, element) in (0..).zip(elements.iter_mut()) {
            if element.centre.z == height {
                element.layer = n;
                layer.push(site);
            }
        }
        layers.push(layer);
    }
    Ok(layers)
}

/// Where Java's binary search says that `z` belongs, or `None` if it finds it.
///
/// The heights can be out of order, so every middle has to be the one that Java looks at.
fn missing(heights: &[f64], z: f64) -> Option<usize> {
    let (mut low, mut end) = (0, heights.len());
    while low < end {
        let middle = (low + end - 1) / 2;
        if heights[middle] < z {
            low = middle + 1;
        } else if heights[middle] > z {
            end = middle;
        } else {
            return None;
        }
    }
    Some(low)
}

/// Labels a kind of element whose graph labels were not all different.
fn relabel(elements: &mut [Element]) {
    for element in elements {
        // A column past Z gets two letters. After ZZ the first one leaves the alphabet.
        let letter = |n: i32| char::from_u32(u32::from('A') + n as u32).unwrap_or('?');
        let first = (element.column >= 26).then(|| letter(element.column / 26 - 1));
        let label: String = first.into_iter().chain([letter(element.column % 26)]).collect();
        element.label = format!("{label}{}", element.row + 1);
    }
}

/// The elements whose label one before them has as well.
fn doubled(elements: &[Element]) -> BTreeSet<i32> {
    let mut known = HashSet::new();
    let labels = (0..).zip(elements).map(|(site, element)| (site, element.label.as_str()));
    labels.filter_map(|(site, label)| (!known.insert(label)).then_some(site)).collect()
}

fn crossings(graph: &Graph, edges: &mut [Element], work: Work) -> Result<(), Error> {
    let ends: Vec<(Point, Point)> = graph
        .edges
        .iter()
        .map(|e| (graph.vertices[e.ends[0]].at, graph.vertices[e.ends[1]].at))
        .collect();
    for (a, &first) in ends.iter().enumerate() {
        work.charge(ends.len() - a)?;
        for (b, &second) in ends.iter().enumerate().skip(a + 1) {
            let shared = [first.0, first.1].iter().any(|p| {
                p.distance_flat(second.0) < TOLERANCE || p.distance_flat(second.1) < TOLERANCE
            });
            if !shared && segments_intersect(first, second) {
                edges[a].crosses.push(b);
                edges[b].crosses.push(a);
            }
        }
    }
    Ok(())
}
