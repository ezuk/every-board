//! Games without a board: the picture follows the pieces and what can be done with them.

use ludii_core::site::SiteType;

use super::geometry::all;
use crate::scene::frame::Frame;
use crate::scene::palette;
use crate::scene::shape::{Pos, Shape, pos};
use crate::scene::{Panel, Sight};

/// The smallest number of cells across the picture.
const ACROSS: f32 = 9.0;
/// The room kept around what is in use, in cells.
const ROOM: f32 = 2.0;

/// The part of the whole board that a panel shows, and how much it is enlarged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    corner: Pos,
    scale: f32,
}

impl Window {
    /// The position on the whole board of a position in the panel.
    pub(crate) fn to_frame(self, at: Pos) -> Pos {
        pos(at.x / self.scale + self.corner.x, at.y / self.scale + self.corner.y)
    }

    /// The position in the panel of a position on the whole board.
    pub(crate) fn to_panel(self, at: Pos) -> Pos {
        pos((at.x - self.corner.x) * self.scale, (at.y - self.corner.y) * self.scale)
    }

    /// The window moved so that the nearest of some cells sits in its middle, which leaves the
    /// same part of a cell on every side.
    fn centred_on(self, cells: impl Iterator<Item = Pos>) -> Self {
        let half = 50.0 / self.scale;
        let middle = self.corner.moved(half, half);
        let apart = |p: &Pos| (p.x - middle.x).abs() + (p.y - middle.y).abs();
        let nearest = cells.min_by(|a, b| apart(a).total_cmp(&apart(b))).unwrap_or(middle);
        Self { corner: nearest.moved(-half, -half), ..self }
    }

    /// The square window around some points, for cells of a size. It grows and moves in steps, so
    /// that the picture holds still while pieces are added.
    fn around(points: impl Iterator<Item = Pos>, cell: f32, otherwise: Pos) -> Self {
        let bounds = points.map(|p| (p, p)).reduce(crate::scene::shape::join);
        let (low, high) = bounds.unwrap_or((otherwise, otherwise));
        let step = |value: f32| (value / (cell * 3.0)).round() * cell * 3.0;
        let middle = pos(step(f32::midpoint(low.x, high.x)), step(f32::midpoint(low.y, high.y)));
        let reach = [middle.x - low.x, high.x - middle.x, middle.y - low.y, high.y - middle.y];
        let reach = reach.into_iter().fold(0.0, f32::max) + ROOM * cell;
        let half = ((reach / (cell * 1.5)).ceil() * cell * 1.5).max(ACROSS * cell / 2.0);
        Self { corner: middle.moved(-half, -half), scale: 100.0 / (2.0 * half) }
    }
}

/// Cuts a panel down to the cells around the pieces and legal moves. `corner` is where the panel
/// starts in the frame, and positions on the panel start there. So do those of the window that
/// comes back.
pub(super) fn crop(sight: &Sight<'_>, frame: &Frame, corner: Pos, panel: &mut Panel) -> Window {
    let cell = frame.radius * 2.0;
    let occupied =
        frame.sites(SiteType::Cell).filter(|&(site, _)| sight.height(SiteType::Cell, site) > 0);
    let moves = sight.legal.iter().flat_map(crate::picker::places);
    let targets = moves.filter_map(|place| frame.centre(place.kind, place.site));
    let used = occupied.map(|(_, at)| at).chain(targets);
    let (low, high) = frame.bounds;
    let window = Window::around(used, cell, low.towards(high, 0.5));
    let window = window.centred_on(frame.sites(SiteType::Cell).map(|(_, at)| at));
    let side = 100.0 / window.scale;
    let inside = |at: Pos| {
        let (dx, dy) = (at.x - window.corner.x, at.y - window.corner.y);
        (0.0..=side).contains(&dx) && (0.0..=side).contains(&dy)
    };

    // Only whole cells, so that no line leaves the panel.
    let cells = frame.sites(SiteType::Cell).filter_map(|(site, _)| frame.outline(site));
    let grid = all(cells.filter(|cell| cell.positions().all(inside)).cloned());
    let grid = Shape::lined(grid.map(|p| window.to_panel(p)), palette::LINES.faded(90), 0.35);

    let shift = pos(corner.x - window.corner.x, corner.y - window.corner.y);
    let moved = pos(shift.x * window.scale, shift.y * window.scale);
    let place = |p: Pos| pos(p.x * window.scale + moved.x, p.y * window.scale + moved.y);
    for shape in panel.under.iter_mut().chain(&mut panel.over) {
        *shape = shape.placed(moved, window.scale, 0.0);
    }
    panel.under.insert(0, grid);
    panel.of_board.0 += 1;
    panel.pieces.retain_mut(|piece| {
        let shown = inside(pos(piece.at.x + corner.x, piece.at.y + corner.y));
        piece.at = place(piece.at);
        piece.size *= window.scale;
        shown
    });
    panel.spots.retain_mut(|spot| {
        let shown = inside(pos(spot.at.x + corner.x, spot.at.y + corner.y));
        spot.at = place(spot.at);
        spot.reach *= window.scale;
        shown
    });
    panel.width = 100.0;
    panel.height = 100.0;
    Window { corner: window.corner.moved(-corner.x, -corner.y), ..window }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_holds_still_while_pieces_are_added_nearby() {
        let near = |points: &[Pos]| Window::around(points.iter().copied(), 2.0, pos(0.0, 0.0));
        let one = near(&[pos(48.0, 48.0)]);
        assert_eq!(one, near(&[pos(48.0, 48.0), pos(50.0, 48.0)]));
        assert_eq!(one.to_panel(pos(48.0, 48.0)), pos(50.0, 50.0));
        assert_eq!(one.to_frame(one.to_panel(pos(3.0, 4.0))), pos(3.0, 4.0));
        assert!(near(&[pos(48.0, 48.0), pos(90.0, 48.0)]).scale < one.scale);
    }
}
