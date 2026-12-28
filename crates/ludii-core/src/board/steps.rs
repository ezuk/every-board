//! The steps from every site to the sites around it, each filed under the directions it goes in.

use std::f64::consts::PI;

use super::geometry::{Point, ascending, distance, distance_to_line};
use super::graph::Graph;
use super::lists::Lists;
use super::work::{Work, invalid};
use crate::direction::Direction;
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

/// One step from a site to another, of the same kind or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    to: u32,
    kind: SiteType,
    /// The directions the step has.
    bits: u64,
    /// The directions it is listed under. A relation found a second time is only in `bits`.
    listed: u64,
}

impl Step {
    /// The site it leads to.
    pub fn to(self) -> i32 {
        self.to as i32
    }

    /// The kind of site it leads to.
    pub fn kind(self) -> SiteType {
        self.kind
    }

    /// Whether a search for steps in `direction` finds it.
    pub fn goes(self, direction: Direction) -> bool {
        // Java empties the list of rotational steps and keeps the lists by kind of site.
        direction != Direction::Rotational && self.listed & direction.bit() != 0
    }

    /// Whether a search for steps in `direction` to sites of its kind finds it.
    pub(crate) fn goes_to_kind(self, direction: Direction) -> bool {
        self.listed & direction.bit() != 0
    }

    /// The directions that a search to sites of its kind finds it under, one bit for each.
    pub(crate) fn ways(self) -> u64 {
        self.listed
    }

    /// Every direction it has, in order, including those a search does not find it under.
    pub fn directions(self) -> impl Iterator<Item = Direction> {
        Direction::EVERY.iter().copied().filter(move |d| self.bits & d.bit() != 0)
    }
}

/// The steps from every site, by kind and number, clockwise from north.
pub(crate) type Steps = [Lists<Step>; 3];

/// The bearing that steps and radials are ordered by: clockwise from just before north.
pub(crate) fn bearing(from: Point, to: Point) -> f64 {
    let mut score = PI / 2.0 - maths::atan2(to.y - from.y, to.x - from.x) + 0.0001;
    while score < 0.0 {
        score += 2.0 * PI;
    }
    score
}

/// Every step of a graph.
pub(crate) fn steps(graph: &Graph, work: Work) -> Result<Steps, Error> {
    let pivots = pivots(graph)?;
    let unit = average_edge_length(graph);
    let mut all: Steps = Default::default();
    let mut found = Found::default();
    for kind in SiteType::ALL {
        for id in 0..graph.count(kind) {
            found.0.clear();
            match kind {
                SiteType::Vertex => vertex_steps(graph, id, &mut found, work)?,
                SiteType::Edge => edge_steps(graph, id, &mut found),
                SiteType::Cell => face_steps(graph, id, &mut found, work)?,
            }
            let from = graph.position(kind, id);
            work.charge(found.0.len() * 2 + 1)?;
            compass(graph, from, &mut found.0, unit);
            circular(graph, kind, id, &pivots, &mut found.0, work)?;
            for step in &mut found.0 {
                step.bits |= step.listed;
            }
            found.0.sort_by(|a, b| {
                let score = |s: &Step| bearing(from, graph.position(s.kind, s.to as usize));
                ascending(score(a), score(b))
            });
            all[kind.index()].push(found.0.iter().copied());
        }
    }
    Ok(all)
}

/// Which vertices steps lead out from. One that took the number of a removed pivot is among them.
fn pivots(graph: &Graph) -> Result<Vec<bool>, Error> {
    let mut pivots = vec![false; graph.vertices.len()];
    for pivot in graph.vertices.iter().filter_map(|v| v.pivot) {
        let found = pivots.get_mut(pivot.id());
        *found.ok_or_else(|| invalid("The centre of the board has been removed"))? = true;
    }
    Ok(pivots)
}

/// The steps found so far from one site, one for each place reached.
#[derive(Default)]
struct Found(Vec<Step>);

impl Found {
    fn add(&mut self, kind: SiteType, to: usize, directions: &[Direction]) {
        let bits = directions.iter().fold(0, |bits, d| bits | d.bit());
        let to = to as u32;
        match self.0.iter_mut().find(|step| step.kind == kind && step.to == to) {
            Some(step) => step.bits |= bits,
            None => self.0.push(Step { to, kind, bits, listed: bits }),
        }
    }
}

use Direction::{Adjacent, All, Diagonal, OffDiagonal, Orthogonal};

const SIDE: &[Direction] = &[Orthogonal, Adjacent, All];

fn vertex_steps(graph: &Graph, id: usize, found: &mut Found, work: Work) -> Result<(), Error> {
    let vertex = &graph.vertices[id];
    for &edge in &vertex.edges {
        found.add(SiteType::Vertex, graph.edges[edge].other(id), SIDE);
    }
    for &face in &vertex.faces {
        let face = &graph.faces[face];
        if face.vertices.len() < 4 {
            continue;
        }
        work.charge(face.vertices.len())?;
        let (mut best, mut nearest) = (None, 1_000_000.0);
        for &to in face.vertices.iter().filter(|&&to| to != id) {
            let distance = distance_to_line(face.at, vertex.at, graph.vertices[to].at);
            if distance < nearest {
                (best, nearest) = (Some(to), distance);
            }
        }
        if let Some(to) = best {
            found.add(SiteType::Vertex, to, &[Diagonal, All]);
        }
    }
    for &edge in &vertex.edges {
        found.add(SiteType::Edge, edge, SIDE);
    }
    for &face in &vertex.faces {
        found.add(SiteType::Cell, face, SIDE);
    }
    Ok(())
}

fn edge_steps(graph: &Graph, id: usize, found: &mut Found) {
    let edge = &graph.edges[id];
    let ends = edge.ends.map(|end| &graph.vertices[end]);
    for end in ends {
        for &other in end.edges.iter().filter(|&&other| other != id) {
            found.add(SiteType::Edge, other, SIDE);
        }
    }
    for end in edge.ends {
        found.add(SiteType::Vertex, end, SIDE);
    }
    for face in [edge.left, edge.right].into_iter().flatten() {
        found.add(SiteType::Cell, face, SIDE);
    }
    for end in ends {
        for &face in &end.faces {
            found.add(SiteType::Cell, face, SIDE);
        }
    }
}

fn face_steps(graph: &Graph, id: usize, found: &mut Found, work: Work) -> Result<(), Error> {
    let face = &graph.faces[id];
    let mut used = vec![id];
    let vertices = || face.vertices.iter().map(|&v| (v, &graph.vertices[v]));
    for &edge in &face.edges {
        if let Some(other) = graph.edges[edge].other_face(id) {
            used.push(other);
            found.add(SiteType::Cell, other, SIDE);
        }
    }
    // The face opposite each corner.
    for (_, corner) in vertices() {
        work.charge(corner.faces.len() + used.len())?;
        let (mut best, mut nearest) = (None, 1_000_000.0);
        for &other in corner.faces.iter().filter(|other| !used.contains(other)) {
            let distance = distance_to_line(corner.at, face.at, graph.faces[other].at);
            if distance < nearest {
                (best, nearest) = (Some(other), distance);
            }
        }
        if let Some(other) = best {
            used.push(other);
            found.add(SiteType::Cell, other, &[Diagonal, Adjacent, All]);
        }
    }
    for (_, corner) in vertices() {
        work.charge(corner.faces.len() + used.len())?;
        for &other in &corner.faces {
            if !used.contains(&other) {
                used.push(other);
                found.add(SiteType::Cell, other, &[OffDiagonal, Adjacent, All]);
            }
        }
    }
    // Faces straight across a corner of three edges, as on hexagons.
    for (v, corner) in vertices().filter(|(_, corner)| corner.edges.len() == 3) {
        let away = corner.edges.iter().find(|edge| !face.edges.contains(edge));
        let Some(away) = away else { continue };
        let beyond = &graph.vertices[graph.edges[*away].other(v)];
        work.charge(beyond.faces.len() + used.len())?;
        for &other in &beyond.faces {
            if used.contains(&other) {
                continue;
            }
            let at = graph.faces[other].at;
            let off =
                distance_to_line(corner.at, face.at, at) + distance_to_line(beyond.at, face.at, at);
            let error = off / distance(face.at.x, face.at.y, at.x, at.y);
            // Two faces with one centre give a result that is not a number, which Java accepts.
            if error > 0.1 {
                continue;
            }
            used.push(other);
            found.add(SiteType::Cell, other, &[Diagonal, All]);
        }
    }
    for &v in &face.vertices {
        found.add(SiteType::Vertex, v, SIDE);
    }
    for &edge in &face.edges {
        found.add(SiteType::Edge, edge, SIDE);
    }
    Ok(())
}

fn average_edge_length(graph: &Graph) -> f64 {
    if graph.edges.is_empty() {
        return 0.0;
    }
    let length = |ends: [usize; 2]| {
        let [a, b] = ends.map(|end| graph.vertices[end].at);
        a.distance(b)
    };
    graph.edges.iter().fold(0.0, |sum, edge| sum + length(edge.ends)) / graph.edges.len() as f64
}

/// Files each step under a compass direction, using sixteen if eight would repeat one.
fn compass(graph: &Graph, from: Point, steps: &mut [Step], unit: f64) {
    let to = |step: &Step| graph.position(step.kind, step.to as usize);
    let mut used = 0;
    let collision = steps.iter().any(|step| {
        let bit = heading(from, to(step), unit, false).bit();
        let seen = used & bit != 0;
        used |= bit;
        seen
    });
    for step in steps {
        let direction = heading(from, to(step), unit, collision);
        step.listed |= direction.bit();
        if (Direction::N..=Direction::NNE).contains(&direction) {
            step.listed |= Direction::SameLayer.bit();
        }
        if (Direction::U..Direction::D).contains(&direction) {
            step.listed |= Direction::Upward.bit();
        }
        if direction >= Direction::D {
            step.listed |= Direction::Downward.bit();
        }
    }
}

/// The compass direction from `from` to `to`, out of eight or sixteen, leaning up or down.
fn heading(from: Point, to: Point, unit: f64, sixteen: bool) -> Direction {
    use Direction::{
        D, DE, DN, DNE, DNW, DS, DSE, DSW, DW, E, ENE, ESE, N, NE, NNE, NNW, NW, S, SE, SSE, SSW,
        SW, U, UE, UN, UNE, UNW, US, USE, USW, UW, W, WNW, WSW,
    };
    let rise = to.z - from.z;
    let level = if rise < -0.1 * unit {
        0
    } else if rise > 0.1 * unit {
        2
    } else {
        1
    };
    if level != 1 && distance(from.x, from.y, to.x, to.y) < 0.1 * unit {
        return if level == 0 { D } else { U };
    }
    let mut angle = maths::atan2(to.y - from.y, to.x - from.x);
    while angle < 0.0 {
        angle += 2.0 * PI;
    }
    while angle > 2.0 * PI {
        angle -= 2.0 * PI;
    }
    if sixteen {
        let off = 2.0 * PI / 32.0;
        let sector = (0..16).find(|&k| {
            let limit = if k == 0 { off } else { off + f64::from(2 * k) * PI / 16.0 };
            angle < limit
        });
        let ways: [[Direction; 16]; 3] = [
            [DE, DNE, DNE, DNE, DN, DNW, DNW, DNW, DW, DSW, DSW, DSW, DS, DSE, DSE, DSE],
            [E, ENE, NE, NNE, N, NNW, NW, WNW, W, WSW, SW, SSW, S, SSE, SE, ESE],
            [UE, UNE, UNE, UNE, UN, UNW, UNW, UNW, UW, USW, USW, USW, US, USE, USE, USE],
        ];
        ways[level][sector.unwrap_or(0) as usize]
    } else {
        let off = 2.0 * PI / 16.0;
        let sector = (0..8).find(|&k| {
            let limit = if k == 0 { off } else { off + f64::from(2 * k) * PI / 8.0 };
            angle < limit
        });
        let ways: [[Direction; 8]; 3] = [
            [DE, DNE, DN, DNW, DW, DSW, DS, DSE],
            [E, NE, N, NW, W, SW, S, SE],
            [UE, UNE, UN, UNW, UW, USW, US, USE],
        ];
        ways[level][sector.unwrap_or(0) as usize]
    }
}

/// Files steps on boards with a centre under in, out and the two ways round.
fn circular(
    graph: &Graph,
    kind: SiteType,
    id: usize,
    pivots: &[bool],
    steps: &mut [Step],
    work: Work,
) -> Result<(), Error> {
    use Direction::{CCW, CW, In, Out, Rotational};
    if kind == SiteType::Vertex && pivots[id] {
        for step in steps {
            step.listed |= Out.bit() | Rotational.bit();
        }
        return Ok(());
    }
    let pivot_of = |v: usize| graph.vertices[v].pivot;
    let pivot = match kind {
        SiteType::Vertex => pivot_of(id),
        SiteType::Edge => graph.edges[id].ends.into_iter().find_map(pivot_of),
        SiteType::Cell => graph.faces[id].vertices.iter().copied().find_map(pivot_of),
    };
    let Some(pivot) = pivot.map(|pivot| graph.place(pivot)) else { return Ok(()) };
    let from = graph.position(kind, id);
    let unit = |to: Point| {
        let (x, y, z) = (to.x - from.x, to.y - from.y, to.z - from.z);
        let length = (x * x + y * y + z * z).sqrt();
        if length < 0.000_000_1 { (x, y, z) } else { (x / length, y / length, z / length) }
    };
    let inwards = unit(pivot);
    for step in steps.iter_mut().filter(|step| step.bits & Diagonal.bit() == 0) {
        let to = graph.position(step.kind, step.to as usize);
        let along = unit(to);
        let dot = along.0 * inwards.0 + along.1 * inwards.1 + along.2 * inwards.2;
        let way = if dot > 0.9 {
            In
        } else if dot < -0.9 {
            Out
        } else {
            // Java looks the two site numbers up as vertex numbers, whatever kind they are.
            let (a, b) = (id, step.to as usize);
            let ends = graph.vertices.get(a).map_or(&[][..], |v| &v.edges);
            work.charge(ends.len())?;
            let curved = ends.iter().any(|&e| {
                let edge = &graph.edges[e];
                edge.joins(a, b) && edge.tangents.iter().all(Option::is_some)
            });
            if !curved {
                continue;
            }
            let side =
                (to.x - pivot.x) * (from.y - pivot.y) - (to.y - pivot.y) * (from.x - pivot.x);
            if side > 0.000_000_1 { CW } else { CCW }
        };
        step.listed |= way.bit() | Rotational.bit();
    }
    Ok(())
}
