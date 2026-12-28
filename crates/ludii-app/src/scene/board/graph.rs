//! Boards of lines and dots, where the lines show which places are connected.

use std::collections::HashSet;

use ludii_core::board::{Relation, property};
use ludii_core::site::SiteType;

use super::pen::{Surface, dots, segments};
use crate::scene::look::{BoardPart, LineStyle, Lines, Side};
use crate::scene::shape::{Dash, Path, Shape};

/// The groups of lines, from the bottom up, and the part whose colour they take.
const GROUPS: [(Lines, BoardPart); 6] = [
    (group(Side::Inner, Relation::Orthogonal, false), BoardPart::InnerEdges),
    (group(Side::Outer, Relation::Orthogonal, false), BoardPart::OuterEdges),
    (group(Side::All, Relation::Diagonal, false), BoardPart::InnerEdges),
    (group(Side::Inner, Relation::Orthogonal, true), BoardPart::InnerEdges),
    (group(Side::All, Relation::Diagonal, true), BoardPart::InnerEdges),
    (group(Side::All, Relation::OffDiagonal, true), BoardPart::InnerEdges),
];

const fn group(side: Side, relation: Relation, connection: bool) -> Lines {
    Lines { side, relation, connection }
}

/// Lines and dots. `drawn` says whether the lines of the board and its diagonals are shown unless the
/// author says otherwise, which pen and paper games do not.
pub(super) fn draw(surface: &Surface<'_>, drawn: bool) -> Vec<Shape> {
    let mut shapes: Vec<Shape> = vec![];
    for (lines, part) in GROUPS {
        let rule = surface.look.board.edges(lines);
        let usual = drawn && !lines.connection;
        if rule.is_none() && !usual {
            continue;
        }
        let colour = match rule.and_then(|(_, colour)| colour) {
            Some(colour) => Some(colour).filter(|colour| colour.alpha > 0),
            None => surface.colour(part, surface.lines()),
        };
        let dotted = lines.relation == Relation::Diagonal;
        let style = rule
            .map_or(if dotted { LineStyle::ThinDotted } else { LineStyle::Thin }, |(style, _)| {
                style
            });
        let (width, dash) = pen_of(style, surface.width(part, surface.thin() * 1.5));
        let (Some(colour), true) = (colour, width > 0.0) else { continue };
        let path = paths(surface, lines);
        if !path.0.is_empty() {
            shapes.push(Shape::lined(path, colour, width).broken(dash));
        }
    }
    let lined = !shapes.is_empty();
    shapes.extend(vertices(surface, lined));
    shapes
}

/// How wide a line of a style is and how it is broken up.
fn pen_of(style: LineStyle, width: f32) -> (f32, Dash) {
    match style {
        LineStyle::Thin => (width, Dash::Solid),
        LineStyle::Thick => (width * 2.0, Dash::Solid),
        LineStyle::ThinDotted => (width * 0.8, Dash::Dotted),
        LineStyle::ThickDotted => (width * 1.6, Dash::Dotted),
        LineStyle::ThinDashed => (width * 0.8, Dash::Dashed),
        LineStyle::ThickDashed => (width * 1.6, Dash::Dashed),
        LineStyle::Hidden => (0.0, Dash::Solid),
    }
}

/// The lines of one group.
fn paths(surface: &Surface<'_>, lines: Lines) -> Path {
    let topology = &surface.board.topology;
    let kind = if lines.connection { SiteType::Cell } else { SiteType::Vertex };
    if !lines.connection && lines.relation == Relation::Orthogonal {
        return surface.edges(|edge| surface.outer(edge) == (lines.side == Side::Outer));
    }
    let edges: HashSet<(usize, usize)> = surface
        .board
        .graph
        .edges
        .iter()
        .map(|edge| (edge.ends[0].min(edge.ends[1]), edge.ends[0].max(edge.ends[1])))
        .collect();
    let sites = 0..topology.elements(kind).len();
    let pairs = sites.flat_map(|site| {
        let next = topology.neighbours(kind, site as i32, lines.relation).iter();
        next.filter_map(move |&other| usize::try_from(other).ok())
            .filter(move |&other| other > site)
            .map(move |other| (site, other))
    });
    let pairs = pairs.filter(|pair| lines.connection || !edges.contains(pair));
    segments(pairs.filter_map(|(a, b)| surface.at(kind, a).zip(surface.at(kind, b))))
}

/// A dot on every vertex, large enough to tell a place from lines that only cross.
fn vertices(surface: &Surface<'_>, lined: bool) -> Vec<Shape> {
    let room = surface.frame.radius;
    // Without lines the dots are all there is to see.
    let usual = if lined { surface.thin() * 2.3 } else { (room * 0.3).max(surface.thin() * 2.6) };
    let of = |part: BoardPart, lines: BoardPart| {
        let ours = surface.look.board.colour(lines).filter(|colour| colour.alpha > 0);
        let colour = surface.colour(part, ours.unwrap_or(surface.lines()))?;
        let outer = part == BoardPart::OuterVertices;
        let vertices = surface.board.topology.vertices.iter().enumerate();
        let places = vertices
            .filter(|(_, vertex)| (vertex.properties & property::OUTER != 0) == outer)
            .filter_map(|(site, _)| surface.at(SiteType::Vertex, site));
        dots(places, surface.width(part, usual).min(room * 0.6), colour)
    };
    let inner = of(BoardPart::InnerVertices, BoardPart::InnerEdges);
    let outer = of(BoardPart::OuterVertices, BoardPart::OuterEdges);
    inner.into_iter().chain(outer).collect()
}
