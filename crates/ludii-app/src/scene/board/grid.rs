//! Boards of spaces side by side: the plain board and the chess board.

use ludii_core::site::SiteType;

use super::pen::{Surface, visible};
use crate::scene::look::BoardPart;
use crate::scene::palette;
use crate::scene::shape::{Colour, Shape};

/// The board that games get without asking for anything else.
pub(super) fn plain(surface: &Surface<'_>) -> Vec<Shape> {
    let chequered = surface.look.board.chequered();
    let mut shapes = spaces(surface, chequered, Some(lines(surface)));
    if !chequered {
        shapes.extend(shade(surface));
    }
    shapes
}

/// Our colour for lines on the spaces.
pub(super) fn lines(surface: &Surface<'_>) -> Colour {
    let under = fill(surface, 0, surface.look.board.chequered());
    under.map_or_else(|| surface.lines(), |under| visible(palette::LINES, under))
}

/// Lines in a shade of the spaces, where the author's lines could not be told from them. Java
/// shades every space, so its boards never lose their spaces.
fn shade(surface: &Surface<'_>) -> Option<Shape> {
    let fill = fill(surface, 0, false)?;
    let line = surface.colour(BoardPart::InnerEdges, lines(surface));
    let lost = line.is_none_or(|line| (line.brightness() - fill.brightness()).abs() < 0.06);
    let other = if fill.brightness() > 0.4 { palette::EDGE } else { palette::PAPER };
    let path = surface.edges(|_| true);
    (lost && !path.0.is_empty())
        .then(|| Shape::lined(path, fill.mixed(other, 0.22), surface.thin()))
}

/// A chess board: always chequered, without lines between the spaces unless the author colours them.
pub(super) fn chess(surface: &Surface<'_>) -> Vec<Shape> {
    let given = surface.look.board.colour(BoardPart::InnerEdges);
    spaces(surface, true, given)
}

/// The spaces, the lines between them and the line around them all.
pub(super) fn spaces(surface: &Surface<'_>, chequered: bool, inner: Option<Colour>) -> Vec<Shape> {
    let cells = &surface.board.topology.cells;
    let mut shapes = vec![];
    if chequered {
        shapes.extend((0..6).filter_map(|phase| {
            let path = surface.cells(|cell| cells[cell].phase as usize % 6 == phase);
            let fill = fill(surface, phase, true).filter(|_| !path.0.is_empty())?;
            Some(Shape::filled(path, fill))
        }));
    } else if !cells.is_empty() {
        shapes.extend(fill(surface, 0, false).map(|fill| Shape::filled(surface.area(), fill)));
    }
    // Lines without a cell on either side are only there for pieces that stand on lines.
    let on_lines = surface.board.default_site != SiteType::Cell;
    let edges = &surface.board.topology.edges;
    let rim = |edge: usize| surface.outer(edge) || cells.is_empty();
    let between = |edge: usize| !rim(edge) && (on_lines || !edges[edge].cells.is_empty());
    if let Some(ours) = inner {
        let path = surface.edges(between);
        shapes.extend(surface.stroke(path, BoardPart::InnerEdges, ours, surface.thin()));
    }
    let width = surface.thin() * 1.8;
    let path = surface.edges(rim);
    shapes.extend(surface.stroke(path, BoardPart::OuterEdges, lines(surface), width));
    shapes
}

/// The colour of the spaces of one phase.
pub(super) fn fill(surface: &Surface<'_>, phase: usize, chequered: bool) -> Option<Colour> {
    let ours = if chequered { palette::CHEQUERS[phase % 6] } else { palette::CELLS[0] };
    let given = surface.look.board.colour(BoardPart::Phase(phase));
    let first = surface.look.board.colour(BoardPart::Phase(0));
    let colour = given.or_else(|| first.map(|first| partner(first, phase))).unwrap_or(ours);
    Some(colour).filter(|colour| colour.alpha > 0)
}

/// A colour to go with the author's first one, for the phases that have none.
fn partner(first: Colour, phase: usize) -> Colour {
    let other =
        if first.brightness() > 0.8 { Colour::hex(0x6B705F) } else { Colour::hex(0xFFFFFF) };
    let part = [0.0, 0.55, 0.28, 0.7, 0.4, 0.62];
    first.mixed(other, part[phase % 6])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_spaces_differ_whatever_colour_the_author_starts_with() {
        for first in [0xFFFFFF, 0x000000, 0xDFB26E] {
            let first = Colour::hex(first);
            assert_eq!(partner(first, 0), first);
            assert!((partner(first, 1).brightness() - first.brightness()).abs() > 0.15);
        }
    }
}
