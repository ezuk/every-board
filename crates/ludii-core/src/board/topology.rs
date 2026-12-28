//! The sites of a finished board, what each one touches, and what rules can ask about them.
//!
//! Rules pass sites as numbers that may be off the board. Asking about such a site gives nothing.

mod build;

pub(in crate::board) use build::Numbering;

use std::collections::BTreeSet;

use super::areas::{Area, Line};
use super::distances::{Goal, Table};
use super::geometry::Point;
use super::lists::Lists;
use super::radials::{Radial, Radials};
use super::relations::{Relation, Relations};
use super::steps::{Step, Steps};
use crate::budget::Budget;
use crate::direction::{Direction, Facing};
use crate::site::SiteType;

/// How close coordinates must be to share a row or column.
const TOLERANCE: f64 = 0.001;

/// One cell, edge or vertex of a board.
#[derive(Clone, Debug, Default)]
pub struct Element {
    /// Its middle.
    pub centre: Point,
    /// Its coordinate, such as `C3`.
    pub label: String,
    /// Its row, counted from the bottom.
    pub row: i32,
    /// Its column, counted from the left.
    pub column: i32,
    /// Its height, counted from the ground.
    pub layer: i32,
    /// Flags from [`super::property`].
    pub properties: u64,
    /// Its colour in a colouring where neighbours differ.
    pub phase: u32,
    /// The cells it is or touches.
    pub cells: Vec<usize>,
    /// The edges it is or touches.
    pub edges: Vec<usize>,
    /// The vertices it is or touches.
    pub vertices: Vec<usize>,
    /// For an edge, the other edges that pass through it.
    pub crosses: Vec<usize>,
}

impl Element {
    /// The number of the row, column, layer or phase that it is in.
    pub fn line(&self, line: Line) -> i32 {
        match line {
            Line::Rows => self.row,
            Line::Columns => self.column,
            Line::Layers => self.layer,
            Line::Phases => self.phase as i32,
        }
    }
}

/// Every site of a board, numbered as in the graph.
#[derive(Clone, Debug, Default)]
pub struct Topology {
    /// The cells.
    pub cells: Vec<Element>,
    /// The edges.
    pub edges: Vec<Element>,
    /// The vertices.
    pub vertices: Vec<Element>,
    steps: Steps,
    radials: [Radials; 3],
    relations: [Relations; 3],
    /// The sites of each [`Area`], by kind.
    areas: [Lists<i32>; 3],
    /// The sites of each [`Line`], by kind.
    lines: [[Lists<i32>; 4]; 3],
    /// Distances to each [`Goal`], by kind.
    goals: [[Vec<i32>; 3]; 3],
    tables: [Table; 3],
    /// Every direction that some step is listed under, as bits.
    used: u64,
    /// The sites whose coordinate a site before them has as well, by kind.
    doubled: [BTreeSet<i32>; 3],
}

fn number(site: i32) -> usize {
    usize::try_from(site).unwrap_or(usize::MAX)
}

impl Topology {
    /// The elements of one kind.
    pub fn elements(&self, kind: SiteType) -> &[Element] {
        match kind {
            SiteType::Vertex => &self.vertices,
            SiteType::Edge => &self.edges,
            SiteType::Cell => &self.cells,
        }
    }

    /// One element.
    pub fn element(&self, kind: SiteType, site: i32) -> Option<&Element> {
        self.elements(kind).get(number(site))
    }

    /// The first site with this coordinate, such as `C3`. Edges have numbers for coordinates, which
    /// this does not find.
    pub fn site_called(&self, kind: SiteType, label: &str) -> Option<i32> {
        let sites = if kind == SiteType::Edge { &[] } else { self.elements(kind) };
        sites.iter().position(|site| site.label == label).map(|site| site as i32)
    }

    /// Whether a site before this one has the same coordinate, as when a large cell lies on small
    /// ones.
    pub fn is_doubled(&self, kind: SiteType, site: i32) -> bool {
        self.doubled[kind.index()].contains(&site)
    }

    /// The sites of the same kind that are next to `site`, clockwise from north.
    pub fn neighbours(&self, kind: SiteType, site: i32, relation: Relation) -> &[i32] {
        self.relations[kind.index()].neighbours(site, relation)
    }

    /// The directions that lead somewhere on this board, ordered as Java orders them.
    pub fn directions(&self, kind: SiteType, relation: Relation) -> &[Facing] {
        self.relations[kind.index()].anywhere(relation)
    }

    /// The directions that lead somewhere from `site`.
    pub fn directions_at(&self, kind: SiteType, site: i32, relation: Relation) -> &[Facing] {
        self.relations[kind.index()].at_site(site, relation)
    }

    /// Whether any step on the board goes in `direction`.
    pub fn uses(&self, direction: Direction) -> bool {
        self.used & direction.bit() != 0
    }

    /// Every step from `site`, to sites of all kinds, clockwise from north.
    pub fn steps(&self, kind: SiteType, site: i32) -> &[Step] {
        self.steps[kind.index()].get(number(site))
    }

    /// The sites of kind `to` one step from `site` in `direction`, clockwise from north.
    pub fn step(
        &self,
        kind: SiteType,
        site: i32,
        to: SiteType,
        direction: Direction,
    ) -> impl Iterator<Item = i32> {
        let found = self.steps(kind, site).iter();
        found.filter(move |s| s.kind() == to && s.goes_to_kind(direction)).map(|s| s.to())
    }

    /// Every radial from `site`, clockwise from north.
    pub fn all_radials(
        &self,
        kind: SiteType,
        site: i32,
    ) -> impl ExactSizeIterator<Item = Radial<'_>> {
        self.radials[kind.index()].all(site)
    }

    /// Whether some radial leads from one site to another, as [`Radials::in_line`] tells it.
    pub(crate) fn in_line(&self, kind: SiteType, from: i32, to: i32) -> bool {
        self.radials[kind.index()].in_line(from, to)
    }

    /// The radials from `site` in `direction`, clockwise from north.
    pub fn radials(
        &self,
        kind: SiteType,
        site: i32,
        direction: Direction,
    ) -> impl ExactSizeIterator<Item = Radial<'_>> {
        self.radials[kind.index()].under(site, direction, false)
    }

    /// Those of [`radials`](Self::radials) that do not retrace, from the far side, a line already
    /// given.
    pub fn distinct_radials(
        &self,
        kind: SiteType,
        site: i32,
        direction: Direction,
    ) -> impl ExactSizeIterator<Item = Radial<'_>> {
        self.radials[kind.index()].under(site, direction, true)
    }

    /// The sites in an area, lowest first.
    pub fn area(&self, kind: SiteType, area: Area) -> &[i32] {
        self.areas[kind.index()].get(area as usize)
    }

    /// The rows, columns, layers or phases. Each list is lowest first and some may be empty.
    pub fn lines(&self, kind: SiteType, line: Line) -> &Lists<i32> {
        &self.lines[kind.index()][line as usize]
    }

    /// The distance from every site to the nearest goal. Empty on a board with no edge.
    pub fn distances_to(&self, kind: SiteType, goal: Goal) -> &[i32] {
        &self.goals[kind.index()][goal as usize]
    }

    /// The number of steps from `site` to every site, with 0 for those out of reach.
    ///
    /// Empty if there is no such site or the budget has run out.
    pub fn distances(
        &self,
        kind: SiteType,
        site: i32,
        relation: Relation,
        budget: &Budget,
    ) -> &[i32] {
        let relations = &self.relations[kind.index()];
        let sites = self.elements(kind).len();
        self.tables[kind.index()].from(relations, sites, site, relation, budget)
    }

    /// The greatest number of steps at which a search for sites far from `site` looks.
    pub fn furthest(&self, kind: SiteType, site: i32, relation: Relation, budget: &Budget) -> i32 {
        let distances = self.distances(kind, site, relation, budget);
        // Java raises its furthest distance by one at a time, so it can stop short.
        distances.iter().fold(0, |most, &d| most + i32::from(most < d))
    }
}
